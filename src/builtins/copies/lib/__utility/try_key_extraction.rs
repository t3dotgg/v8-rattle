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
use crate::lib::__hash_table::{
    __hash_iterator_97db, __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
};
use crate::lib::__tree::{
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090, __tree_iterator_8f1b,
};
use crate::lib::__utility::pair::{pair, pair_const_pair_usize_usize_bool};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};

pub unsafe fn __try_key_extraction_impl_pair_usize_usize_04a4(
    p1: __priority_tag_1,
    __with_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    p3: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090,
    __arg: *mut pair_const_pair_usize_usize_bool,
) -> pair<__tree_iterator_8f1b, bool> {
    __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078::call_pair_usize_usize_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_519f(
    p1: __priority_tag_1,
    __with_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    p3: __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_97db, bool> {
    __hash_table_e7d0___emplace_unique_4d26_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_9f590(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_pair_usize_usize_8d9b(
    __with_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1078,
    __without_key: __tree_4a9c___emplace_unique_pair_pair_usize_usize_bool_Lambda_1090,
    __args: *mut pair_const_pair_usize_usize_bool,
) -> pair<__tree_iterator_8f1b, bool> {
    __try_key_extraction_impl_pair_usize_usize_04a4(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_1a69(
    __with_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    __without_key: __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_97db, bool> {
    __try_key_extraction_impl_string_519f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
