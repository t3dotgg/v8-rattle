// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map
// What libv8.so has in another form than src/copies/lib/unordered_map.rs, or alone.

use super::*;
use crate::lib::tuple::TupleIsolateMove;
use crate::src::execution::isolate::Isolate;

impl UnorderedMapContext {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut TupleIsolateMove,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeContext>>, bool>::from_pair(
            HashTableContext::__emplace_unique_tuple::<tuple_1_2<*mut usize>, TupleIsolateMove, (), ()>(
                &raw mut (*this).__table,
                __args,
                __args_2,
                __args_3,
            ),
        )
    }
}

impl UnorderedMapScriptData {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut i32,
        __args: *mut Tagged<Script>,
        __args_2: *mut *mut Isolate,
        __args_3: *mut *mut AllocationTracker,
        __args_4: *const DisallowGarbageCollection,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeScriptData>>, bool>::from_pair(
            HashTableScriptData::__emplace_unique_i32_move(
                &raw mut (*this).__table,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<i32, _, tuple_1_2<*mut i32>>(__k),
                &mut forward_as_tuple_with_4_args(__args, __args_2, __args_3, __args_4),
            ),
        )
    }
}

impl unordered_multimap {
    #[inline]
    pub unsafe fn emplace(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeCpuProfiler>> {
        __hash_map_iterator::from___hash_value_type(HashTableCpuProfiler::__emplace_multi(
            &raw mut (*this).__table,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const *mut Isolate) -> PairIsolateHashMapIteratorIsolate {
        PairIsolateHashMapIteratorIsolate::from_pair_4(HashTableCpuProfiler::__equal_range_multi(
            &raw mut (*this).__table,
            __k,
        ))
    }
}
