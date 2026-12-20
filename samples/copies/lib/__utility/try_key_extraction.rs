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
use crate::lib::__tree::{
    __tree_2d39___emplace_unique_4bf6_Lambda, __tree_2d39___emplace_unique_6010_Lambda, __tree_iterator_af2b,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};

pub unsafe fn __try_key_extraction_impl_string_b5e0(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_6010_Lambda,
    p3: __tree_2d39___emplace_unique_4bf6_Lambda,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __tree_2d39___emplace_unique_6010_Lambda::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_0ee50(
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
pub unsafe fn __try_key_extraction_string_Lambda_1f28(
    __with_key: __tree_2d39___emplace_unique_6010_Lambda,
    __without_key: __tree_2d39___emplace_unique_4bf6_Lambda,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __try_key_extraction_impl_string_b5e0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
