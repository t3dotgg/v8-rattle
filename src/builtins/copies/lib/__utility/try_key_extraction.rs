//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::copies::lib::__utility::priority_tag::__priority_tag_1;
use crate::lib::__utility::pair::pair_e9ac;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::builtins::copies::lib::__hash_table::{
    __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792,
    __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_841,
    __hash_table_e7d0___emplace_unique_4d26_Lambda_792, __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
};
use crate::src::builtins::copies::lib::__tree::{
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090,
};
use crate::src::builtins::copies::lib::__utility::pair::{pair_9709, pair_b9e3, pair_pair_usize_usize_bool};
use crate::src::copies::lib::tuple::__Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51;

pub unsafe fn __try_key_extraction_impl_pair_usize_usize_04a4(
    p1: __priority_tag_1,
    __with_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    p3: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090,
    __arg: *mut pair_pair_usize_usize_bool,
) -> pair_b9e3 {
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_373c(
    p1: __priority_tag_1,
    __with_key: __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792,
    p3: __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_841,
    __arg1: *mut usize,
    __arg2: *mut usize,
) -> pair_e9ac {
    __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_519f(
    p1: __priority_tag_1,
    __with_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    p3: __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_9709 {
    __hash_table_e7d0___emplace_unique_4d26_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

// This function tries extracting the given _KeyT from _Args...
// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
//
// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_pair_usize_usize_8d9b(
    __with_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    __without_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090,
    __args: *mut pair_pair_usize_usize_bool,
) -> pair_b9e3 {
    __try_key_extraction_impl_pair_usize_usize_04a4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_1a69(
    __with_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    __without_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_9709 {
    __try_key_extraction_impl_string_519f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_6c2d(
    __with_key: __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792,
    __without_key: __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_841,
    __args: *mut usize,
    __args_4: *mut usize,
) -> pair_e9ac {
    __try_key_extraction_impl_usize_373c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}
