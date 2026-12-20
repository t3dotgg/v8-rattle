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
// What libv8.so has in another form than lib/unordered_map.rs, or alone.

use super::*;
use crate::lib::hash_table::{ConstructNodeHashPiecewiseConstructT, HashTableI32String};

impl<_Tp: Copy> unordered_map<usize, _Tp, functional::hash<usize>, equal_to<usize>> {
    pub unsafe fn index_copy_usize<T: Copy>(this: *mut Self, __k: *const usize) -> *mut _Tp
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>>,
        >: rt::Destroy,
        __hash_table<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, _Tp>,
        >: ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, _Tp, T>,
        *mut __hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<usize, _Tp>, pair<usize, _Tp>>>,
                piecewise_construct_t,
                tuple_1<*const usize>,
                tuple_0,
                T,
            >,
    {
        &raw mut (*__hash_table::<
            __hash_value_type<usize, _Tp>,
            __unordered_map_hasher<usize, pair<usize, _Tp>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, _Tp>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, _Tp>,
        >::__emplace_unique_usize_tuple_piecewise_construct_t::<T>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const usize, tuple_1<*const usize>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapI32String {
    pub unsafe fn index_copy_5(this: *mut Self, __k: *const string) -> *mut i32 {
        &raw mut (*HashTableI32String::__emplace_unique_tuple::<
            tuple_0,
            *const piecewise_construct_t,
            *mut tuple_1<*const string>,
            *mut tuple_0,
            *const string,
            (),
        >(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}
