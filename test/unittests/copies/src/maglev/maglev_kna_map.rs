// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::new::launder;
use crate::lib::utility::{PairI32, pair};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::{SmallVector, SmallVectorLeafNode, SmallVectorLeafNode_2};
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::copies::maglev::maglev_kna_map;
use crate::src::copies::maglev::maglev_kna_map::MAX_DEPTH;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, EraseClosure, InternalNode, InternalNodeI32, KnaMapConstIteratorI32KnaMap,
    KnaMapConstIteratorI32_4, KnaMapConstIteratorI32_8, KnaMapConstIteratorMockAvailableExpression,
    KnaMapConstIteratorMockNodeInfo, KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc,
    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2, KnaMapDestructivelyMergeWithClosureI32KnaMap,
    KnaMapDestructivelyMergeWithClosureI32KnaMap_2,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5,
    KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6,
    KnaMapDestructivelyMergeWithClosureMockNodeInfo, KnaMapDestructivelyMergeWithClosureMockNodeInfo_2,
    KnaMapDestructivelyMergeWithClosureMockNodeInfo_3, KnaMapDestructivelyMergeWithClosureMockNodeInfo_4,
    KnaMapEraseIfClosure, KnaMapEraseIfClosureI32_4, KnaMapEraseIfClosureI32_8, KnaMapI32, KnaMapPoolI32_4, KnaMap_2,
    LeafNodeI32, LeafNode_2, NeverKeepLhsOnly, PathEntry, PathEntryI32, TreeNodeBase, TreeNodeBaseI32,
};
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5, MockAvailableExpression, MockNodeInfo,
};

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_i32(self, p1: *const i32, lhs: i32, rhs: i32) -> bool { lhs == rhs }
}

pub const MIN_KEYS: usize = 4 / 2;

pub const MAX_CHILDREN: usize = 4 + 1;

impl KnaMap_2<i32, i32, 4, 5> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        (*other).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
        (*other).size = 0;
        this
    }

    /// Visits all entries in ascending key order, allowing `fn(const Key&,
    /// Value&)` to mutate `Value&` in place without changing keys or erasing
    /// entries. Unshares only leaves where `fn` actually modifies `val`.
    #[inline]
    pub unsafe fn mutate_values_i32(this: *mut Self, fn_: impl Fn(*const i32, *mut i32) + Copy) {
        if (*this).root.is_null() {
            return;
        }
        rt::local!(path, [PathEntry<i32, i32, 4, 5>; MAX_DEPTH]);
        Self::mutate_values_rec_i32(
            this,
            (*this).root,
            path as *mut PathEntry<i32, i32, 4, 5>,
            0,
            /* path_unshared= */ true,
            fn_,
        );
    }

    /// Visits entries in ascending key order, erasing those for which
    /// `pred(const Key&, Value&)` returns true. `pred` may mutate `Value&` in
    /// place for surviving entries. Preserves shared leaves when no entry in a
    /// leaf is erased or modified.
    #[inline]
    pub unsafe fn erase_if_erase_closure(this: *mut Self, pred: *mut EraseClosure<i32, i32, 4>) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosureI32_4 { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosureI32_4::call_2(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosureI32_4::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn erase_if_run_randomized_differential_against_std_map_closure(
        this: *mut Self,
        pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4> {
                pred,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4>::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        *l = Self::unshare_leaf(this, *l);
                        (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
                    },
                );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<
                    i32,
                    i32,
                    4,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4,
                >::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn erase_if_test_body_closure(
        this: *mut Self,
        pred: *mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<i32, i32, 4, KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure> {
                pred,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<
                i32,
                i32,
                4,
                KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
            >::call_2(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<
                    i32,
                    i32,
                    4,
                    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure,
                >::call_2(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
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
                KnaMapConstIteratorI32_4,
                *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4::call(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                *l = Self::unshare_leaf(this, *l);
                (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
            });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::<i32, i32, 4>::key(leaf, 0);
                while KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_4::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_4::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_4::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, i32, 4>
                    && Self::can_skip_shared_range::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_3,
                        false,
                    >(
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf),
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorI32_4::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_4::call(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    ensure_detached();
                    if (**l).base.ref_count > 1 {
                        *l = Self::unshare_leaf(this, *l);
                    }
                });
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn destructively_merge_with_run_randomized_differential_against_std_map_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
        keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_5,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if::<KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure>(this, &mut KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure { keep_lhs_only, _of: std::marker::PhantomData });
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorI32_4,
                *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_3 { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6::call(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                *l = Self::unshare_leaf(this, *l);
                (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
            });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::<i32, i32, 4>::key(leaf, 0);
                while KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_4::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_4::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_4::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, i32, 4>
                    && Self::can_skip_shared_range::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure4_4,
                        false,
                    >(
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf),
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorI32_4::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_6::call(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    ensure_detached();
                    if (**l).base.ref_count > 1 {
                        *l = Self::unshare_leaf(this, *l);
                    }
                });
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
            && Self::can_skip_shared_range::<KnaMapConstIteratorI32_4, DefaultMergeFunc, true>(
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
            KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32, 4>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode, old_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode, out_leaves = SmallVectorLeafNode::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode::begin_mut(old_leaves), SmallVectorLeafNode::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32, 4>>();
                SmallVectorLeafNode::reserve(out_leaves, SmallVectorLeafNode::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode::push_back(out_leaves, *SmallVectorLeafNode::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::<i32, i32, 4>::key(leaf, 0);
                while KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_4::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_4::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_4::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, i32, 4>
                    && Self::can_skip_shared_range::<*mut pair<i32, i32>, DefaultMergeFunc, true>(
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf),
                        LeafNode_2::<i32, i32, 4>::entries_mut(leaf).add(old_count),
                        *merge,
                    )
                {
                    KnaMapConstIteratorI32_4::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn mutate_values_rec_i32(
        this: *mut Self,
        curr: *mut TreeNodeBase<i32, i32, 4>,
        path: *mut PathEntry<i32, i32, 4, 5>,
        depth: usize,
        mut path_unshared: bool,
        fn_: impl Fn(*const i32, *mut i32) + Copy,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut LeafNode_2<i32, i32, 4>;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let temp_val = *LeafNode_2::<i32, i32, 4>::value(leaf, i);
                        if Self::value_equals(temp_val, *LeafNode_2::<i32, i32, 4>::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *LeafNode_2::<i32, i32, 4>::value(leaf, i) = temp_val;
                    }
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut InternalNode<i32, i32, 4, 5>;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                PathEntry::<i32, i32, 4, 5> { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
            Self::mutate_values_rec_i32(
                this,
                *(&raw mut (*internal).children as *mut *mut TreeNodeBase<i32, i32, 4>).add(i),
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

impl KnaMapI32 {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::find_entry(this, k).is_null() }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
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
            && Self::can_skip_shared_range_const_iterator_const_iterator::<
                KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureI32KnaMap { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32KnaMap_2 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNodeI32;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32KnaMap_2::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNodeI32| {
                    *l = Self::unshare_leaf_2(this, *l);
                    (*this).root = *l as *mut TreeNodeBaseI32;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBaseI32>();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                PairI32::destroy::<(), 0>(LeafNodeI32::entries_mut(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNodeI32, 64>,
            old_leaves = <SmallVector<*mut LeafNodeI32, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNodeI32, 64>,
            out_leaves = <SmallVector<*mut LeafNodeI32, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNodeI32, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNodeI32, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBaseI32);
                }
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBaseI32>();
                <SmallVector<*mut LeafNodeI32, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNodeI32, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNodeI32, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNodeI32, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNodeI32, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNodeI32, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNodeI32::key(leaf, 0);
                while KnaMapConstIteratorI32KnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32KnaMap::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32KnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32KnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32KnaMap::current_leaf(&raw const rhs_it) == leaf as *const LeafNodeI32
                    && Self::can_skip_shared_range_pair_ptr::<
                        KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
                    >(
                        LeafNodeI32::entries_mut(leaf), LeafNodeI32::entries_mut(leaf).add(old_count), merge
                    )
                {
                    KnaMapConstIteratorI32KnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_3::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32KnaMap_2::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNodeI32| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf_2(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release_2(this, leaf as *mut TreeNodeBaseI32);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        PairI32::destroy::<(), 0>(LeafNodeI32::entries_mut(leaf).add(i));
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
    pub unsafe fn find_child_index(node: *const InternalNodeI32, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNodeI32::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNodeI32, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNodeI32::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const i32) -> KnaMapConstIteratorI32KnaMap {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorI32KnaMap::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBaseI32;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNodeI32;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBaseI32)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNodeI32;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *LeafNodeI32::key(leaf, pos) == *k {
            return {
                rt::local!(v = KnaMapConstIteratorI32KnaMap::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorI32KnaMap::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn find_entry(this: *const Self, k: *const i32) -> *const PairI32 {
        let it = Self::find_const_iterator(this, k);
        if KnaMapConstIteratorI32KnaMap::ne(&raw const it, &Self::end(this)) {
            KnaMapConstIteratorI32KnaMap::deref(&raw const it)
        } else {
            std::ptr::null::<PairI32>()
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const i32) -> *mut PairI32 {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<PairI32>();
        }
        rt::local!(path, [PathEntryI32; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodeI32;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntryI32).add(depth) =
                PathEntryI32 { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBaseI32).add(idx);
        }
        let mut leaf = curr as *mut LeafNodeI32;
        let pos = Self::lower_bound(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *LeafNodeI32::key(leaf, pos) != *k {
            return std::ptr::null_mut::<PairI32>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryI32, depth, leaf);
        LeafNodeI32::entries_mut(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl(
        this: *mut Self,
        k: *const i32,
        args: *mut *mut KnaMapPoolI32_4,
    ) -> pair<*mut PairI32, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_kna_map_pool::<i32, LeafNode_2<i32, i32, 4>>(leaf, 0, k, args);
            (*this).root = leaf as *mut TreeNodeBaseI32;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntryI32; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNodeI32;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntryI32).add(depth) =
                PathEntryI32 { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBaseI32).add(idx);
        }
        let mut leaf = curr as *mut LeafNodeI32;
        let pos = Self::lower_bound(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut PathEntryI32, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNodeI32::key(leaf, pos) == *k {
            return pair::with_u1(LeafNodeI32::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair::with_u1(
                Self::insert_into_non_full_leaf_kna_map_pool::<i32, LeafNode_2<i32, i32, 4>>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNodeI32::entries_mut(leaf);
        let right_entries = LeafNodeI32::entries_mut(right);
        let inserted_ptr: *mut PairI32 = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    PairI32::new_move_pair_move::<(), false, (), (), false>(left_entries.add(MIN_KEYS + i)),
                );
                PairI32::destroy::<(), 0>(left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<i32, LeafNode_2<i32, i32, 4>>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 4 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    PairI32::new_move_pair_move::<(), false, (), (), false>(left_entries.add(split + i)),
                );
                PairI32::destroy::<(), 0>(left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<i32, LeafNode_2<i32, i32, 4>>(right, pos - split, k, args)
        };
        let mut up_key = *LeafNodeI32::key(right, 0);
        let mut up_child = right as *mut TreeNodeBaseI32;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntryI32).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntryI32).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = InternalNodeI32::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut TreeNodeBaseI32; 6]);
                let p_keys = InternalNodeI32::keys_mut(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBaseI32).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBaseI32).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBaseI32).add(idx + 1) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBaseI32).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBaseI32).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBaseI32).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBaseI32).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBaseI32).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[4 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBaseI32;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBaseI32;
        pair::with_u1(inserted_ptr, true)
    }
}

impl KnaMap_2<i32, i32, 8, 9> {
    #[inline]
    pub unsafe fn erase_if(this: *mut Self, pred: *mut EraseClosure<i32, i32>) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosureI32_8 { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosureI32_8::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, i32>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, i32>;
                },
            );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosureI32_8::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn erase_if_destructively_merge_with_closure(
        this: *mut Self,
        pred: *mut KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf = KnaMapEraseIfClosure::<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2> { pred, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapEraseIfClosure::<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2>::call(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                *l = Self::unshare_leaf(this, *l);
                (*this).root = *l as *mut TreeNodeBase<i32, i32>;
            });
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<i32, i32, 8, KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2>::call(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                    ensure_detached();
                    if (**l).base.ref_count > 1 {
                        *l = Self::unshare_leaf(this, *l);
                    }
                });
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn erase_if_run_randomized_differential_against_std_map_closure(
        this: *mut Self,
        pred: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8,
    ) -> usize {
        if (*this).root.is_null() {
            return 0;
        }
        let process_leaf =
            KnaMapEraseIfClosure::<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8> {
                pred,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx =
                KnaMapEraseIfClosure::<i32, i32, 8, KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8>::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32>| {
                        *l = Self::unshare_leaf(this, *l);
                        (*this).root = *l as *mut TreeNodeBase<i32, i32>;
                    },
                );
            let erased = old_count.wrapping_sub(write_idx);
            if erased == 0 {
                return 0;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                (*this).size = 0;
                return erased;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = (*this).size.wrapping_sub(erased as u32);
            return erased;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let old_total_size = (*this).size as usize;
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let write_idx = KnaMapEraseIfClosure::<
                    i32,
                    i32,
                    8,
                    KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8,
                >::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, i32>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return 0;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
        old_total_size.wrapping_sub(new_total_size)
    }

    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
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
                KnaMapConstIteratorI32_8,
                *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry =
            KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_2 {
                merge,
                _of: std::marker::PhantomData,
            };
        let process_leaf =
            KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3 {
                rhs_it: &raw mut rhs_it,
                rhs_end: &raw mut rhs_end,
                eval_entry: &raw mut eval_entry,
                keep_lhs_only,
                _of: std::marker::PhantomData,
            };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3::call(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                *l = Self::unshare_leaf(this, *l);
                (*this).root = *l as *mut TreeNodeBase<i32, i32>;
            });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode_2<i32, i32>>::key(leaf, 0);
                while KnaMapConstIteratorI32_8::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_8::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_8::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_8::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_8::current_leaf(&raw const rhs_it) == leaf as *const LeafNode_2<i32, i32>
                    && Self::can_skip_shared_range::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_3,
                        false,
                    >(
                        <LeafNode_2<i32, i32>>::entries_mut(leaf),
                        <LeafNode_2<i32, i32>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorI32_8::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureNeverKeepLhsOnly_3::call(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                    ensure_detached();
                    if (**l).base.ref_count > 1 {
                        *l = Self::unshare_leaf(this, *l);
                    }
                });
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
    }

    #[inline]
    pub unsafe fn destructively_merge_with_run_randomized_differential_against_std_map_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
        keep_lhs_only: *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_5,
    ) {
        if (*this).root.is_null() {
            return;
        }
        if (*rhs).root.is_null() {
            Self::erase_if_destructively_merge_with_closure(this, &mut KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_2 { keep_lhs_only, _of: std::marker::PhantomData });
            return;
        }
        if Self::is_shared_with(this, rhs)
            && Self::can_skip_shared_range::<
                KnaMapConstIteratorI32_8,
                *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
                false,
            >(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_4 { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5 { rhs_it: &raw mut rhs_it, rhs_end: &raw mut rhs_end, eval_entry: &raw mut eval_entry, keep_lhs_only, _of: std::marker::PhantomData };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, i32>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5::call(&raw const process_leaf, &raw mut leaf, (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                *l = Self::unshare_leaf(this, *l);
                (*this).root = *l as *mut TreeNodeBase<i32, i32>;
            });
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            old_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut LeafNode_2<i32, i32>, 64>,
            out_leaves = <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::construct::<{ INLINE_SIZE_64 }>()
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
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::begin_mut(old_leaves),
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::end_mut(old_leaves),
                ) {
                    Self::add_ref(l as *mut TreeNodeBase<i32, i32>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, i32>>();
                <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::reserve(
                    out_leaves,
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves),
                );
                let mut j: usize = 0;
                while j < *leaf_idx {
                    <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::push_back(
                        out_leaves,
                        *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, j),
                    );
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut LeafNode_2<i32, i32>, 64>>::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = <LeafNode_2<i32, i32>>::key(leaf, 0);
                while KnaMapConstIteratorI32_8::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_8::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_8::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_8::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_8::current_leaf(&raw const rhs_it) == leaf as *const LeafNode_2<i32, i32>
                    && Self::can_skip_shared_range::<
                        *mut pair<i32, i32>,
                        *mut KnaMapTestRunRandomizedDifferentialAgainstStdMapClosure8_4,
                        false,
                    >(
                        <LeafNode_2<i32, i32>>::entries_mut(leaf),
                        <LeafNode_2<i32, i32>>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorI32_8::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32RunRandomizedDifferentialAgainstStdMapClosureRunRandomizedDifferentialAgainstStdMapClosure_5::call(&raw const process_leaf, &raw mut leaf, tree_detached && (*leaf).base.ref_count == 1, move |l: *mut *mut LeafNode_2<i32, i32>| {
                    ensure_detached();
                    if (**l).base.ref_count > 1 {
                        *l = Self::unshare_leaf(this, *l);
                    }
                });
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, i32>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ maglev_kna_map::MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ maglev_kna_map::MAX_CHILDREN }, { maglev_kna_map::MIN_KEYS }>(
            this,
            out_leaves,
            new_total_size,
        );
    }
}

impl KnaMap_2<i32, MockNodeInfo, 4, 5> {
    #[inline]
    pub unsafe fn destructively_merge_with(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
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
            && Self::can_skip_shared_range_const_iterator_i32(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureMockNodeInfo { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureMockNodeInfo_3 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, MockNodeInfo, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureMockNodeInfo_3::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, MockNodeInfo, 4>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, MockNodeInfo, 4>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode_2, old_leaves = SmallVectorLeafNode_2::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_2, out_leaves = SmallVectorLeafNode_2::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode_2::begin_mut(old_leaves), SmallVectorLeafNode_2::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, MockNodeInfo, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, MockNodeInfo, 4>>();
                SmallVectorLeafNode_2::reserve(out_leaves, SmallVectorLeafNode_2::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_2::push_back(out_leaves, *SmallVectorLeafNode_2::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_2::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_2::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::<i32, MockNodeInfo, 4>::key(leaf, 0);
                while KnaMapConstIteratorMockNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorMockNodeInfo::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorMockNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorMockNodeInfo::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, MockNodeInfo, 4>
                    && Self::can_skip_shared_range(
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(leaf),
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorMockNodeInfo::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureMockNodeInfo_3::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, MockNodeInfo, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn destructively_merge_with_test_body_closure(
        this: *mut Self,
        rhs: *const Self,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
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
            && Self::can_skip_shared_range_const_iterator_i32_2(Self::begin(this), Self::end(this), merge)
        {
            return;
        }
        let mut rhs_it = Self::begin(rhs);
        let mut rhs_end = Self::end(rhs);
        let mut eval_entry = KnaMapDestructivelyMergeWithClosureMockNodeInfo_2 { merge, _of: std::marker::PhantomData };
        let process_leaf = KnaMapDestructivelyMergeWithClosureMockNodeInfo_4 {
            rhs_it: &raw mut rhs_it,
            rhs_end: &raw mut rhs_end,
            eval_entry: &raw mut eval_entry,
            keep_lhs_only,
            _of: std::marker::PhantomData,
        };
        if (*(*this).root).is_leaf {
            let mut leaf = (*this).root as *mut LeafNode_2<i32, MockNodeInfo, 4>;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureMockNodeInfo_4::call(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                move |l: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>| {
                    *l = Self::unshare_leaf(this, *l);
                    (*this).root = *l as *mut TreeNodeBase<i32, MockNodeInfo, 4>;
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, MockNodeInfo, 4>>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(SmallVectorLeafNode_2, old_leaves = SmallVectorLeafNode_2::construct::<{ INLINE_SIZE_64 }>());
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(SmallVectorLeafNode_2, out_leaves = SmallVectorLeafNode_2::construct::<{ INLINE_SIZE_64 }>());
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
                    rt::values(SmallVectorLeafNode_2::begin_mut(old_leaves), SmallVectorLeafNode_2::end_mut(old_leaves))
                {
                    Self::add_ref(l as *mut TreeNodeBase<i32, MockNodeInfo, 4>);
                }
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<TreeNodeBase<i32, MockNodeInfo, 4>>();
                SmallVectorLeafNode_2::reserve(out_leaves, SmallVectorLeafNode_2::size(old_leaves));
                let mut j: usize = 0;
                while j < *leaf_idx {
                    SmallVectorLeafNode_2::push_back(out_leaves, *SmallVectorLeafNode_2::index_mut(old_leaves, j));
                    j += 1;
                }
            }
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < SmallVectorLeafNode_2::size(old_leaves) {
            'next: {
                let mut leaf = *SmallVectorLeafNode_2::index_mut(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = LeafNode_2::<i32, MockNodeInfo, 4>::key(leaf, 0);
                while KnaMapConstIteratorMockNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorMockNodeInfo::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorMockNodeInfo::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorMockNodeInfo::current_leaf(&raw const rhs_it)
                        == leaf as *const LeafNode_2<i32, MockNodeInfo, 4>
                    && Self::can_skip_shared_range_i32(
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(leaf),
                        LeafNode_2::<i32, MockNodeInfo, 4>::entries_mut(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorMockNodeInfo::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureMockNodeInfo_4::call(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    move |l: *mut *mut LeafNode_2<i32, MockNodeInfo, 4>| {
                        ensure_detached();
                        if (**l).base.ref_count > 1 {
                            *l = Self::unshare_leaf(this, *l);
                        }
                    },
                );
                if write_idx == 0 {
                    ensure_detached();
                    Self::release(this, leaf as *mut TreeNodeBase<i32, MockNodeInfo, 4>);
                    break 'next;
                }
                if write_idx < old_count {
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf::<{ MIN_KEYS }>(this, out_leaves, leaf);
                }
            }
            leaf_idx = leaf_idx.wrapping_add(1);
        }
        if !tree_detached {
            return;
        }
        Self::build_tree_from_leaves::<{ MAX_CHILDREN }, { MIN_KEYS }>(this, out_leaves, new_total_size);
    }

    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range(
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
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
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure::call(
                merge,
                &raw const (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_i32(
        first: *mut pair<i32, MockNodeInfo>,
        last: *mut pair<i32, MockNodeInfo>,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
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
    pub unsafe fn can_skip_shared_range_const_iterator_i32(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
        let mut it = first;
        while KnaMapConstIteratorMockNodeInfo::ne(&raw const it, &raw const last) {
            if (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.any_map_is_unstable()
                && !(*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.maps_are_stale()
            {
                unstable_entry = KnaMapConstIteratorMockNodeInfo::deref(&raw const it);
            }
            KnaMapConstIteratorMockNodeInfo::inc(&raw mut it);
        }
        if !unstable_entry.is_null() {
            let mut temp_val = (*unstable_entry).second;
            KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure::call(
                merge,
                &raw const (*unstable_entry).first,
                &raw mut temp_val,
                &raw const (*unstable_entry).second,
            );
        }
        true
    }

    #[inline]
    pub unsafe fn can_skip_shared_range_const_iterator_i32_2(
        first: KnaMapConstIteratorMockNodeInfo,
        last: KnaMapConstIteratorMockNodeInfo,
        merge: *mut KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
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
        let mut unstable_entry: *const pair<i32, MockNodeInfo> = std::ptr::null::<pair<i32, MockNodeInfo>>();
        let mut it = first;
        while KnaMapConstIteratorMockNodeInfo::ne(&raw const it, &raw const last) {
            if (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.no_info_available() {
                return false;
            }
            if unstable_entry.is_null()
                && (*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.any_map_is_unstable()
                && !(*KnaMapConstIteratorMockNodeInfo::arrow(&raw const it)).second.maps_are_stale()
            {
                unstable_entry = KnaMapConstIteratorMockNodeInfo::deref(&raw const it);
            }
            KnaMapConstIteratorMockNodeInfo::inc(&raw mut it);
        }
        if !unstable_entry.is_null() {}
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `EraseIf`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals(a: MockNodeInfo, b: MockNodeInfo) -> bool { a.eq(b) }
}

impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_default_merge_func(this: *const Self, k: *const i32, lhs_val: i32, rhs_val: i32) -> bool {
        let keep_value = (*(*this).merge).call_i32(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMap_2<u32, MockAvailableExpression, 4, 5> {
    #[inline]
    pub unsafe fn value_equals(a: MockAvailableExpression, b: MockAvailableExpression) -> bool { a.eq(b) }

    #[inline]
    pub unsafe fn find_child_index(
        node: *const InternalNode<u32, MockAvailableExpression, 4, 5>,
        k: *const u32,
    ) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = InternalNode::<u32, MockAvailableExpression, 4, 5>::keys(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound(leaf: *const LeafNode_2<u32, MockAvailableExpression, 4>, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = LeafNode_2::<u32, MockAvailableExpression, 4>::entries(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator(this: *const Self, k: *const u32) -> KnaMapConstIteratorMockAvailableExpression {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const TreeNodeBase<u32, MockAvailableExpression, 4>;
        while !(*curr).is_leaf {
            let internal = curr as *const InternalNode<u32, MockAvailableExpression, 4, 5>;
            curr = *(&raw const (*internal).children as *const *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                .add(Self::find_child_index(internal, k));
        }
        let leaf = curr as *const LeafNode_2<u32, MockAvailableExpression, 4>;
        let pos = Self::lower_bound(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::<u32, MockAvailableExpression, 4>::key(leaf, pos) == *k
        {
            return {
                rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct_with_leaf(leaf, pos as u16));
                *v
            };
        }
        {
            rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct());
            *v
        }
    }

    #[inline]
    pub unsafe fn insert_impl(this: *mut Self, k: *const u32) -> pair<*mut pair<u32, MockAvailableExpression>, bool> {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut TreeNodeBase<u32, MockAvailableExpression, 4>;
            (*this).size = 1;
            return pair::with_u1(res, true);
        }
        rt::local!(path, [PathEntry<u32, MockAvailableExpression, 4, 5>; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut InternalNode<u32, MockAvailableExpression, 4, 5>;
            let idx = Self::find_child_index(internal, k);
            *(path as *mut PathEntry<u32, MockAvailableExpression, 4, 5>).add(depth) =
                PathEntry::<u32, MockAvailableExpression, 4, 5> {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(idx);
        }
        let mut leaf = curr as *mut LeafNode_2<u32, MockAvailableExpression, 4>;
        let pos = Self::lower_bound(leaf, k);
        leaf =
            Self::unshare_path_to_leaf(this, path as *mut PathEntry<u32, MockAvailableExpression, 4, 5>, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *LeafNode_2::<u32, MockAvailableExpression, 4>::key(leaf, pos) == *k
        {
            return pair::with_u1(LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return pair::with_u1(Self::insert_into_non_full_leaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(leaf);
        let right_entries = LeafNode_2::<u32, MockAvailableExpression, 4>::entries_mut(right);
        let inserted_ptr: *mut pair<u32, MockAvailableExpression> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(right_entries.add(i), *left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf(leaf, pos, k)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 4 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(right_entries.add(i), *left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf(right, pos - split, k)
        };
        let mut up_key = *LeafNode_2::<u32, MockAvailableExpression, 4>::key(right, 0);
        let mut up_child = right as *mut TreeNodeBase<u32, MockAvailableExpression, 4>;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut PathEntry<u32, MockAvailableExpression, 4, 5>).offset(d as isize)).parent;
                let idx = (*(path as *mut PathEntry<u32, MockAvailableExpression, 4, 5>).offset(d as isize)).child_idx
                    as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = InternalNode::<u32, MockAvailableExpression, 4, 5>::keys_mut(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return pair::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut TreeNodeBase<u32, MockAvailableExpression, 4>; 6]);
                let p_keys = InternalNode::<u32, MockAvailableExpression, 4, 5>::keys_mut(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(i) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                            .add(i);
                }
                *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(idx + 1) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(i) =
                        *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>).add(i);
                }
                (*parent).children[MIN_KEYS] = (*tmp_children)[MIN_KEYS];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                        .add(i) = *(tmp_children as *mut *mut TreeNodeBase<u32, MockAvailableExpression, 4>)
                        .add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[MIN_KEYS] = (*tmp_children)[4 + 1];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut TreeNodeBase<u32, MockAvailableExpression, 4>;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut TreeNodeBase<u32, MockAvailableExpression, 4>;
        pair::with_u1(inserted_ptr, true)
    }
}
