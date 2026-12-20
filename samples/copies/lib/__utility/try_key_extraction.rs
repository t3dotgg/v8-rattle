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
use crate::lib::__utility::pair::pair_4f21;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::samples::copies::lib::__tree::{
    __tree_2d39___emplace_unique_4bf6_Lambda_1078, __tree_2d39___emplace_unique_4bf6_Lambda_1090,
};
use crate::src::copies::lib::tuple::__Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51;

pub unsafe fn __try_key_extraction_impl_string_b5e0(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_4bf6_Lambda_1078,
    p3: __tree_2d39___emplace_unique_4bf6_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_4bf6_Lambda_1078::call(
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
pub unsafe fn __try_key_extraction_string_Lambda_1f28(
    __with_key: __tree_2d39___emplace_unique_4bf6_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_4bf6_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_4f21 {
    __try_key_extraction_impl_string_b5e0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
