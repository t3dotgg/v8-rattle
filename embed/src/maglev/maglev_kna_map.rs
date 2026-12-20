// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-map.h
// What libv8.so has in another form than src/maglev/maglev_kna_map.rs, or alone.

use super::*;

impl<Key: Copy, Value: Copy, const MAX_KEYS: usize, const N: usize> KnaMap<Key, Value, MAX_KEYS, N> {
    #[inline]
    pub unsafe fn insert_into_non_full_leaf_kna_map_pool<T: Copy, U: Copy>(
        leaf: *mut LeafNode<Key, Value, MAX_KEYS>,
        pos: usize,
        k: *const Key,
        args: *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
    ) -> *mut pair<Key, Value>
    where
        Value: NewWithZone<*mut Value, (), false, (), (), false>
            + AssignMove<*mut Value, (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + NewWithN<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>,
    {
        let entries = LeafNode::<Key, Value, MAX_KEYS>::entries_mut(leaf);
        let count = (*leaf).base.num_keys as usize;
        if pos < count {
            rt::new_at(
                entries.add(count),
                pair::<Key, Value>::new_move_pair_move::<(), false, (), (), false>(entries.add(count - 1)),
            );
            let mut i = count - 1;
            while i > pos {
                pair::<Key, Value>::assign_move_pair_move_2(entries.add(i), entries.add(i - 1));
                i -= 1;
            }
            pair::<Key, Value>::destroy::<(), 0>(entries.add(pos));
        }
        let res = rt::new_at(
            entries.add(pos),
            pair::<Key, Value>::with_pc_piecewise_construct_t_move::<*mut KnaMapPool<T, T, MAX_KEYS, U, N>>(
                PIECEWISE_CONSTRUCT,
                forward_as_tuple_9::<*const Key, tuple_1<*const Key>>(k),
                forward_as_tuple_move::<
                    *mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
                    tuple_1_2<*mut *mut KnaMapPool<T, T, MAX_KEYS, U, N>>,
                    *mut KnaMapPool<T, T, MAX_KEYS, U, N>,
                >(args),
            ),
        );
        (*leaf).base.num_keys = (count + 1) as u16;
        res
    }
}
