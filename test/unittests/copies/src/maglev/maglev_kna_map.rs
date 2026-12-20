// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h

use crate::lib::new::launder;
use crate::lib::utility::{PairI32PairPtrBool_3, PairU32PairPtrBool_2, pair};
use crate::src::base::logging::check_lt;
use crate::src::base::small_vector::SmallVector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMapConstIteratorI32KnaMap, KnaMapConstIteratorI32_4,
    KnaMapConstIteratorMockAvailableExpression, KnaMapConstIteratorMockNodeInfo,
    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc, KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2,
    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_3, KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_4,
    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_5, KnaMapDestructivelyMergeWithClosureI32KnaMap,
    KnaMapDestructivelyMergeWithClosureI32KnaMap_2, KnaMapDestructivelyMergeWithClosureI32KnaMap_3,
    KnaMapDestructivelyMergeWithClosureI32KnaMap_4, KnaMapDestructivelyMergeWithClosureI32KnaMap_5, KnaMapI32KnaMap,
    KnaMapI32_4, KnaMapInternalNodeI32KnaMap, KnaMapInternalNodeI32_4, KnaMapInternalNodeMockAvailableExpression,
    KnaMapLeafNodeI32, KnaMapLeafNodeI32KnaMap, KnaMapLeafNodeMockAvailableExpression, KnaMapMockAvailableExpression,
    KnaMapMockNodeInfo, KnaMapPathEntryI32KnaMap, KnaMapPathEntryI32_4, KnaMapPathEntryMockAvailableExpression,
    KnaMapPoolI32_4, KnaMapTreeNodeBaseI32, KnaMapTreeNodeBaseI32KnaMap, KnaMapTreeNodeBaseMockAvailableExpression,
    MAX_DEPTH, NeverKeepLhsOnly,
};
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{
    KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure,
    KnaMapTestDestructivelyMergeWithNodeInfoAndAvailableExpressionFlavorsTestTestBodyClosure_2,
    KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure, MockAvailableExpression,
    MockNodeInfo,
};

impl DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_i32(self, p1: *const i32, lhs: i32, rhs: i32) -> bool { lhs == rhs }
}

pub const MIN_KEYS: usize = 4 / 2;

pub const MAX_CHILDREN: usize = 4 + 1;

impl KnaMapI32_4 {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { root: (*other).root, pool: (*other).pool, size: (*other).size };
        (*other).root = std::ptr::null_mut::<KnaMapTreeNodeBaseI32>();
        (*other).size = 0;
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
            let mut leaf = (*this).root as *mut KnaMapLeafNodeI32;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2::call_3::<
                KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_3 {
                    this_: this,
                    _of: std::marker::PhantomData,
                },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseI32>();
                (*this).size = 0;
                return;
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeI32, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeI32, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeI32, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeI32, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeI32, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut KnaMapLeafNodeI32, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeI32::key(leaf, 0);
                while KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32_4::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32_4::inc_2(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32_4::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32_4::current_leaf(&raw const rhs_it) == leaf as *const KnaMapLeafNodeI32
                    && Self::can_skip_shared_range::<*mut pair<i32, i32>, DefaultMergeFunc, true>(
                        KnaMapLeafNodeI32::entries(leaf),
                        KnaMapLeafNodeI32::entries(leaf).add(old_count),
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
                let write_idx = KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_2::call_3::<
                    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_5,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_5 {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc_4::call_2(&raw const ensure_detached);
                    Self::release(this, leaf as *mut KnaMapTreeNodeBaseI32);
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
    pub unsafe fn mutate_values_rec_test_body_closure(
        this: *mut Self,
        curr: *mut KnaMapTreeNodeBaseI32,
        path: *mut KnaMapPathEntryI32_4,
        depth: usize,
        mut path_unshared: bool,
        fn_: *mut KnaMapTestCopyOnWriteAndPoolFreelistReuseTestTestBodyClosure_2,
    ) {
        if (*curr).is_leaf {
            let mut leaf = curr as *mut KnaMapLeafNodeI32;
            let mut unshared = path_unshared && (*leaf).base.ref_count == 1;
            let mut i: usize = 0;
            let n = (*leaf).base.num_keys as usize;
            while i < n {
                'next: {
                    if !unshared {
                        let temp_val = *KnaMapLeafNodeI32::value(leaf, i);
                        if Self::value_equals(temp_val, *KnaMapLeafNodeI32::value(leaf, i)) {
                            break 'next;
                        }
                        leaf = Self::unshare_path_to_leaf(this, path, depth, leaf);
                        unshared = true;
                        *KnaMapLeafNodeI32::value(leaf, i) = temp_val;
                    }
                }
                i += 1;
            }
            return;
        }
        let mut internal = curr as *mut KnaMapInternalNodeI32_4;
        let count = (*internal).base.num_keys as usize;
        let mut i: usize = 0;
        while i <= count {
            *path.add(depth) =
                KnaMapPathEntryI32_4 { parent: internal, child_idx: i as u16, _of: std::marker::PhantomData };
            Self::mutate_values_rec_test_body_closure(
                this,
                *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseI32).add(i),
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

impl KnaMapI32KnaMap {
    #[inline]
    pub unsafe fn contains(this: *const Self, k: *const i32) -> bool { !Self::find_entry(this, k).is_null() }

    #[inline]
    pub unsafe fn destructively_merge_with_i32(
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
            let mut leaf = (*this).root as *mut KnaMapLeafNodeI32KnaMap;
            let old_count = (*leaf).base.num_keys as usize;
            let write_idx = KnaMapDestructivelyMergeWithClosureI32KnaMap_2::call_3::<
                KnaMapDestructivelyMergeWithClosureI32KnaMap_3,
            >(
                &raw const process_leaf,
                &raw mut leaf,
                (*leaf).base.ref_count == 1,
                &mut KnaMapDestructivelyMergeWithClosureI32KnaMap_3 { this_: this, _of: std::marker::PhantomData },
            );
            if write_idx == old_count {
                return;
            }
            if write_idx == 0 {
                Self::release_2(this, (*this).root);
                (*this).root = std::ptr::null_mut::<KnaMapTreeNodeBaseI32KnaMap>();
                (*this).size = 0;
                return;
            }
            for i in write_idx..old_count {
                pair::<i32, KnaMapI32_4>::destroy::<(), 0>(KnaMapLeafNodeI32KnaMap::entries(leaf).add(i));
            }
            (*leaf).base.num_keys = write_idx as u16;
            (*this).size = write_idx as u32;
            return;
        }
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>,
            old_leaves = <SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>>::construct_7()
        );
        Self::collect_leaves((*this).root, old_leaves);
        rt::object!(
            SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>,
            out_leaves = <SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>>::construct_7()
        );
        let mut tree_detached = false;
        let mut leaf_idx: usize = 0;
        let mut ensure_detached = KnaMapDestructivelyMergeWithClosureI32KnaMap_4 {
            tree_detached: &raw mut tree_detached,
            old_leaves,
            this_: this,
            out_leaves,
            leaf_idx: &raw mut leaf_idx,
            _of: std::marker::PhantomData,
        };
        let mut new_total_size: usize = 0;
        while leaf_idx < <SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>>::size(old_leaves) {
            'next: {
                let mut leaf = *<SmallVector<*mut KnaMapLeafNodeI32KnaMap, 64>>::index(old_leaves, leaf_idx);
                let old_count = (*leaf).base.num_keys as usize;
                let first_k = KnaMapLeafNodeI32KnaMap::key(leaf, 0);
                while KnaMapConstIteratorI32KnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && (*KnaMapConstIteratorI32KnaMap::arrow(&raw const rhs_it)).first < *first_k
                {
                    KnaMapConstIteratorI32KnaMap::inc(&raw mut rhs_it);
                }
                if KnaMapConstIteratorI32KnaMap::ne(&raw const rhs_it, &raw const rhs_end)
                    && KnaMapConstIteratorI32KnaMap::current_leaf(&raw const rhs_it)
                        == leaf as *const KnaMapLeafNodeI32KnaMap
                    && Self::can_skip_shared_range_pair_ptr::<
                        KnaMapTestFindConstVsMutableAndSharedInnerMapDestructiveMergeTestTestBodyClosure,
                    >(
                        KnaMapLeafNodeI32KnaMap::entries(leaf),
                        KnaMapLeafNodeI32KnaMap::entries(leaf).add(old_count),
                        merge,
                    )
                {
                    KnaMapConstIteratorI32KnaMap::skip_current_leaf(&raw mut rhs_it);
                    new_total_size = new_total_size.wrapping_add(old_count);
                    if tree_detached {
                        Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
                    }
                    break 'next;
                }
                let write_idx = KnaMapDestructivelyMergeWithClosureI32KnaMap_2::call_3::<
                    KnaMapDestructivelyMergeWithClosureI32KnaMap_5,
                >(
                    &raw const process_leaf,
                    &raw mut leaf,
                    tree_detached && (*leaf).base.ref_count == 1,
                    &mut KnaMapDestructivelyMergeWithClosureI32KnaMap_5 {
                        ensure_detached: &raw mut ensure_detached,
                        this_: this,
                        _of: std::marker::PhantomData,
                    },
                );
                if write_idx == 0 {
                    KnaMapDestructivelyMergeWithClosureI32KnaMap_4::call(&raw const ensure_detached);
                    Self::release_2(this, leaf as *mut KnaMapTreeNodeBaseI32KnaMap);
                    break 'next;
                }
                if write_idx < old_count {
                    for i in write_idx..old_count {
                        pair::<i32, KnaMapI32_4>::destroy::<(), 0>(KnaMapLeafNodeI32KnaMap::entries(leaf).add(i));
                    }
                    (*leaf).base.num_keys = write_idx as u16;
                }
                new_total_size = new_total_size.wrapping_add(write_idx);
                if tree_detached {
                    Self::append_or_coalesce_leaf_2::<{ MIN_KEYS }>(this, out_leaves, leaf);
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
    pub unsafe fn find_child_index_i32(node: *const KnaMapInternalNodeI32KnaMap, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeI32KnaMap::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_i32(leaf: *const KnaMapLeafNodeI32KnaMap, k: *const i32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMapLeafNodeI32KnaMap::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator_i32(this: *const Self, k: *const i32) -> KnaMapConstIteratorI32KnaMap {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorI32KnaMap::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBaseI32KnaMap;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeI32KnaMap;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBaseI32KnaMap)
                .add(Self::find_child_index_i32(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNodeI32KnaMap;
        let pos = Self::lower_bound_i32(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNodeI32KnaMap::key(leaf, pos) == *k {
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
    pub unsafe fn find_entry(this: *const Self, k: *const i32) -> *const pair<i32, KnaMapI32_4> {
        let it = Self::find_const_iterator_i32(this, k);
        if KnaMapConstIteratorI32KnaMap::ne(&raw const it, &Self::end(this)) {
            KnaMapConstIteratorI32KnaMap::deref(&raw const it)
        } else {
            std::ptr::null::<pair<i32, KnaMapI32_4>>()
        }
    }

    #[inline]
    pub unsafe fn find_mutable_entry(this: *mut Self, k: *const i32) -> *mut pair<i32, KnaMapI32_4> {
        if (*this).root.is_null() {
            return std::ptr::null_mut::<pair<i32, KnaMapI32_4>>();
        }
        rt::local!(path, [KnaMapPathEntryI32KnaMap; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeI32KnaMap;
            let idx = Self::find_child_index_i32(internal, k);
            *(path as *mut KnaMapPathEntryI32KnaMap).add(depth) =
                KnaMapPathEntryI32KnaMap { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeI32KnaMap;
        let pos = Self::lower_bound_i32(leaf, k);
        if pos == (*leaf).base.num_keys as usize || *KnaMapLeafNodeI32KnaMap::key(leaf, pos) != *k {
            return std::ptr::null_mut::<pair<i32, KnaMapI32_4>>();
        }
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryI32KnaMap, depth, leaf);
        KnaMapLeafNodeI32KnaMap::entries(leaf).add(pos)
    }

    #[inline]
    pub unsafe fn insert_impl_i32(
        this: *mut Self,
        k: *const i32,
        args: *mut *mut KnaMapPoolI32_4,
    ) -> PairI32PairPtrBool_3 {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf_kna_map_pool::<i32, KnaMapLeafNodeI32>(leaf, 0, k, args);
            (*this).root = leaf as *mut KnaMapTreeNodeBaseI32KnaMap;
            (*this).size = 1;
            return PairI32PairPtrBool_3::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryI32KnaMap; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeI32KnaMap;
            let idx = Self::find_child_index_i32(internal, k);
            *(path as *mut KnaMapPathEntryI32KnaMap).add(depth) =
                KnaMapPathEntryI32KnaMap { parent: internal, child_idx: idx as u16, _of: std::marker::PhantomData };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeI32KnaMap;
        let pos = Self::lower_bound_i32(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryI32KnaMap, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNodeI32KnaMap::key(leaf, pos) == *k {
            return PairI32PairPtrBool_3::with_u1(KnaMapLeafNodeI32KnaMap::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return PairI32PairPtrBool_3::with_u1(
                Self::insert_into_non_full_leaf_kna_map_pool::<i32, KnaMapLeafNodeI32>(leaf, pos, k, args),
                true,
            );
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNodeI32KnaMap::entries(leaf);
        let right_entries = KnaMapLeafNodeI32KnaMap::entries(right);
        let inserted_ptr: *mut pair<i32, KnaMapI32_4> = if pos <= MIN_KEYS {
            for i in 0..MIN_KEYS {
                rt::new_at(
                    right_entries.add(i),
                    pair::<i32, KnaMapI32_4>::new_move::<false, (), (), (), false>(left_entries.add(MIN_KEYS + i)),
                );
                pair::<i32, KnaMapI32_4>::destroy::<(), 0>(left_entries.add(MIN_KEYS + i));
            }
            (*right).base.num_keys = MIN_KEYS as u16;
            (*leaf).base.num_keys = MIN_KEYS as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<i32, KnaMapLeafNodeI32>(leaf, pos, k, args)
        } else {
            let split = MIN_KEYS + 1;
            let right_initial: usize = 4 - (MIN_KEYS + 1);
            for i in 0..right_initial {
                rt::new_at(
                    right_entries.add(i),
                    pair::<i32, KnaMapI32_4>::new_move::<false, (), (), (), false>(left_entries.add(split + i)),
                );
                pair::<i32, KnaMapI32_4>::destroy::<(), 0>(left_entries.add(split + i));
            }
            (*leaf).base.num_keys = split as u16;
            (*right).base.num_keys = right_initial as u16;
            Self::insert_into_non_full_leaf_kna_map_pool::<i32, KnaMapLeafNodeI32>(right, pos - split, k, args)
        };
        let mut up_key = *KnaMapLeafNodeI32KnaMap::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBaseI32KnaMap;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryI32KnaMap).offset(d as isize)).parent;
                let idx = (*(path as *mut KnaMapPathEntryI32KnaMap).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMapInternalNodeI32KnaMap::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap)
                            .add(i.wrapping_add(1)) =
                            *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairI32PairPtrBool_3::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut i32>(&raw mut (*tmp_keys_buf).0 as *mut i32);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBaseI32KnaMap; 6]);
                let p_keys = KnaMapInternalNodeI32KnaMap::keys(parent) as *const i32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(idx + 1) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseI32KnaMap).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBaseI32KnaMap;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBaseI32KnaMap;
        PairI32PairPtrBool_3::with_u1(inserted_ptr, true)
    }
}

impl KnaMapDestructivelyMergeWithClosureI32DefaultMergeFunc {
    #[inline]
    pub unsafe fn call_default_merge_func(this: *const Self, k: *const i32, lhs_val: i32, rhs_val: i32) -> bool {
        let keep_value = (*(*this).merge).call_i32(k, lhs_val, rhs_val);
        keep_value
    }
}

impl KnaMapMockNodeInfo {
    /// LINT.IfChange(KnaMergeSkipShared)
    #[inline]
    pub unsafe fn can_skip_shared_range_i32(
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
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
    pub unsafe fn can_skip_shared_range_i32_2(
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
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
            KnaMapConstIteratorMockNodeInfo::inc_2(&raw mut it);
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
        if (*V8_FLAGS.p()).trace_maglev_kna.to_bool() {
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
            KnaMapConstIteratorMockNodeInfo::inc_2(&raw mut it);
        }
        if !unstable_entry.is_null() {}
        true
    }

    // LINT.ThenChange(maglev-known-node-aspects.cc:KnaMergeSkipShared)

    /// Tests whether a tentatively mutated copy `a` (initialized from `b`) is
    /// identical to `b`, allowing `erase_if`, `mutate_values`, and
    /// `DestructivelyMergeWith` to avoid unsharing a leaf when a callback leaves
    /// the value unchanged.
    #[inline]
    pub unsafe fn value_equals_mock_node_info(a: MockNodeInfo, b: MockNodeInfo) -> bool { a.eq(b) }
}

impl KnaMapMockAvailableExpression {
    #[inline]
    pub unsafe fn value_equals_mock_available_expression(
        a: MockAvailableExpression,
        b: MockAvailableExpression,
    ) -> bool {
        a.eq(b)
    }

    #[inline]
    pub unsafe fn find_child_index_u32(node: *const KnaMapInternalNodeMockAvailableExpression, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*node).base.num_keys as usize;
        let keys = KnaMapInternalNodeMockAvailableExpression::keys_const(node);
        while i < count && *k >= *keys.add(i) {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn lower_bound_u32(leaf: *const KnaMapLeafNodeMockAvailableExpression, k: *const u32) -> usize {
        let mut i: usize = 0;
        let count = (*leaf).base.num_keys as usize;
        let entries = KnaMapLeafNodeMockAvailableExpression::entries_const(leaf);
        while i < count && (*entries.add(i)).first < *k {
            i += 1;
        }
        i
    }

    #[inline]
    pub unsafe fn find_const_iterator_u32(
        this: *const Self,
        k: *const u32,
    ) -> KnaMapConstIteratorMockAvailableExpression {
        if (*this).root.is_null() {
            return {
                rt::local!(v = KnaMapConstIteratorMockAvailableExpression::construct());
                *v
            };
        }
        let mut curr = (*this).root as *const KnaMapTreeNodeBaseMockAvailableExpression;
        while !(*curr).is_leaf {
            let internal = curr as *const KnaMapInternalNodeMockAvailableExpression;
            curr = *(&raw const (*internal).children as *const *mut KnaMapTreeNodeBaseMockAvailableExpression)
                .add(Self::find_child_index_u32(internal, k));
        }
        let leaf = curr as *const KnaMapLeafNodeMockAvailableExpression;
        let pos = Self::lower_bound_u32(leaf, k);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNodeMockAvailableExpression::key(leaf, pos) == *k {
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
    pub unsafe fn insert_impl_u32(this: *mut Self, k: *const u32) -> PairU32PairPtrBool_2 {
        if (*this).root.is_null() {
            let mut leaf = Self::alloc_leaf(this);
            let res = Self::insert_into_non_full_leaf(leaf, 0, k);
            (*this).root = leaf as *mut KnaMapTreeNodeBaseMockAvailableExpression;
            (*this).size = 1;
            return PairU32PairPtrBool_2::with_u1(res, true);
        }
        rt::local!(path, [KnaMapPathEntryMockAvailableExpression; MAX_DEPTH]);
        let mut depth: usize = 0;
        let mut curr = (*this).root;
        while !(*curr).is_leaf {
            let internal = curr as *mut KnaMapInternalNodeMockAvailableExpression;
            let idx = Self::find_child_index_u32(internal, k);
            *(path as *mut KnaMapPathEntryMockAvailableExpression).add(depth) =
                KnaMapPathEntryMockAvailableExpression {
                    parent: internal,
                    child_idx: idx as u16,
                    _of: std::marker::PhantomData,
                };
            depth = depth.wrapping_add(1);
            curr = *(&raw mut (*internal).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(idx);
        }
        let mut leaf = curr as *mut KnaMapLeafNodeMockAvailableExpression;
        let pos = Self::lower_bound_u32(leaf, k);
        leaf = Self::unshare_path_to_leaf(this, path as *mut KnaMapPathEntryMockAvailableExpression, depth, leaf);
        if pos < (*leaf).base.num_keys as usize && *KnaMapLeafNodeMockAvailableExpression::key(leaf, pos) == *k {
            return PairU32PairPtrBool_2::with_u1(KnaMapLeafNodeMockAvailableExpression::entries(leaf).add(pos), false);
        }
        (*this).size = (*this).size.wrapping_add(1);
        if (*leaf).base.num_keys < 4 {
            return PairU32PairPtrBool_2::with_u1(Self::insert_into_non_full_leaf(leaf, pos, k), true);
        }
        // Split full leaf into `leaf` (left) and `right`.
        let right = Self::alloc_leaf(this);
        let left_entries = KnaMapLeafNodeMockAvailableExpression::entries(leaf);
        let right_entries = KnaMapLeafNodeMockAvailableExpression::entries(right);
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
        let mut up_key = *KnaMapLeafNodeMockAvailableExpression::key(right, 0);
        let mut up_child = right as *mut KnaMapTreeNodeBaseMockAvailableExpression;
        let mut d = (depth as i32).wrapping_sub(1);
        while d >= 0 {
            {
                let parent = (*(path as *mut KnaMapPathEntryMockAvailableExpression).offset(d as isize)).parent;
                let idx =
                    (*(path as *mut KnaMapPathEntryMockAvailableExpression).offset(d as isize)).child_idx as usize;
                let p_count = (*parent).base.num_keys as usize;
                if p_count < 4 {
                    let p_keys = KnaMapInternalNodeMockAvailableExpression::keys(parent);
                    let mut i = p_count;
                    while i > idx {
                        Self::set_key(parent, i, *p_keys.add(i - 1));
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression)
                            .add(i.wrapping_add(1)) = *(&raw mut (*parent).children
                            as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression)
                            .add(i);
                        i -= 1;
                    }
                    Self::set_key(parent, idx, up_key);
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression)
                        .add(idx + 1) = up_child;
                    (*parent).base.num_keys = (p_count + 1) as u16;
                    return PairU32PairPtrBool_2::with_u1(inserted_ptr, true);
                }
                // Split full InternalNode `parent`.
                rt::local!(tmp_keys_buf, rt::Align4<[i8; 20]>);
                let tmp_keys = launder::<*mut u32>(&raw mut (*tmp_keys_buf).0 as *mut u32);
                rt::local!(tmp_children, [*mut KnaMapTreeNodeBaseMockAvailableExpression; 6]);
                let p_keys = KnaMapInternalNodeMockAvailableExpression::keys(parent) as *const u32;
                for i in 0..idx {
                    rt::new_at(tmp_keys.add(i), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(i) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(i);
                }
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(idx) =
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(idx);
                rt::new_at(tmp_keys.add(idx), up_key);
                *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(idx + 1) = up_child;
                for i in idx..4 {
                    rt::new_at(tmp_keys.add(i + 1), *p_keys.add(i));
                    *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(i + 2) =
                        *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression)
                            .add(i + 1);
                }
                (*parent).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(parent, i, *tmp_keys.add(i));
                    *(&raw mut (*parent).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(i);
                }
                (*parent).children[2] = (*tmp_children)[2];
                let right_internal = Self::alloc_internal(this);
                (*right_internal).base.num_keys = MIN_KEYS as u16;
                for i in 0..MIN_KEYS {
                    Self::set_key(right_internal, i, *tmp_keys.add(MIN_KEYS + 1 + i));
                    *(&raw mut (*right_internal).children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression)
                        .add(i) =
                        *(tmp_children as *mut *mut KnaMapTreeNodeBaseMockAvailableExpression).add(MIN_KEYS + 1 + i);
                }
                (*right_internal).children[2] = (*tmp_children)[5];
                up_key = *tmp_keys.add(MIN_KEYS);
                up_child = right_internal as *mut KnaMapTreeNodeBaseMockAvailableExpression;
            }
            d -= 1;
        }
        check_lt!(depth.wrapping_add(1));
        let new_root = Self::alloc_internal(this);
        (*new_root).base.num_keys = 1;
        Self::set_key(new_root, 0, up_key);
        (*new_root).children[0] = (*this).root;
        (*new_root).children[1] = up_child;
        (*this).root = new_root as *mut KnaMapTreeNodeBaseMockAvailableExpression;
        PairU32PairPtrBool_2::with_u1(inserted_ptr, true)
    }
}
