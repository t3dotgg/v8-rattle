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
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::priority_tag::__priority_tag_0;
use crate::lib::tuple::tuple;
use crate::src::builtins::copies::lib::__utility::pair::pair_fbf1;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;
use crate::src::copies::lib::tuple::{__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf, __Cr_tuple_u32_ref_08377};
use crate::src::snapshot::copies::lib::__hash_table::{
    __hash_table_fc11___emplace_unique_a9ff_Lambda_792, __hash_table_fc11___emplace_unique_a9ff_Lambda_841,
};
use crate::src::snapshot::copies::lib::__tree::{
    __tree_5083___emplace_unique_dc20_Lambda_1078, __tree_5083___emplace_unique_dc20_Lambda_1090,
    __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078, __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090,
    __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078,
    __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090,
};
use crate::src::snapshot::copies::lib::__utility::pair::{pair_702d, pair_7272};
use crate::src::snapshot::copies::lib::tuple::{get_0_RootIndex_ref, tuple_RootIndex_ref};

pub unsafe fn __try_key_extraction_impl_string_dace(
    p1: __priority_tag_0,
    p2: __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090,
    __args: *mut *const i8,
    __args_5: *mut i32,
) -> pair_fbf1 {
    __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090::call(&raw const __without_key, __args, __args_5)
}

pub unsafe fn __try_key_extraction_impl_string_745e(
    p1: __priority_tag_0,
    p2: __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090,
    __args: *mut pair_const_i8_ptr_i32,
) -> pair_fbf1 {
    __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090::call(&raw const __without_key, __args)
}

pub unsafe fn __try_key_extraction_impl_u32_5dfc(
    p1: __priority_tag_1,
    __with_key: __tree_5083___emplace_unique_dc20_Lambda_1078,
    p3: __tree_5083___emplace_unique_dc20_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_u32_ref_08377,
    __tuple2: *mut tuple,
) -> pair_702d {
    __tree_5083___emplace_unique_dc20_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_RootIndex_fdab(
    p1: __priority_tag_1,
    __with_key: __hash_table_fc11___emplace_unique_a9ff_Lambda_792,
    p3: __hash_table_fc11___emplace_unique_a9ff_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_RootIndex_ref,
    __tuple2: *mut tuple,
) -> pair_7272 {
    __hash_table_fc11___emplace_unique_a9ff_Lambda_792::call(
        &raw const __with_key,
        get_0_RootIndex_ref(__tuple1),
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
pub unsafe fn __try_key_extraction_string_Lambda_931e(
    __with_key: __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_i8_ptr_ref_i32_Lambda_1090,
    __args: *mut *const i8,
    __args_4: *mut i32,
) -> pair_fbf1 {
    __try_key_extraction_impl_string_dace(
        *(&mut rt::zeroed!(__priority_tag_1) as *mut __priority_tag_1 as *mut __priority_tag_0),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_577a(
    __with_key: __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1078,
    __without_key: __tree_dd3b___emplace_unique_pair_const_i8_ptr_i32_Lambda_1090,
    __args: *mut pair_const_i8_ptr_i32,
) -> pair_fbf1 {
    __try_key_extraction_impl_string_745e(
        *(&mut rt::zeroed!(__priority_tag_1) as *mut __priority_tag_1 as *mut __priority_tag_0),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_75c1(
    __with_key: __tree_5083___emplace_unique_dc20_Lambda_1078,
    __without_key: __tree_5083___emplace_unique_dc20_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_08377,
    __args_5: *mut tuple,
) -> pair_702d {
    __try_key_extraction_impl_u32_5dfc(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_RootIndex_Lambda_70d3(
    __with_key: __hash_table_fc11___emplace_unique_a9ff_Lambda_792,
    __without_key: __hash_table_fc11___emplace_unique_a9ff_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_RootIndex_ref,
    __args_5: *mut tuple,
) -> pair_7272 {
    __try_key_extraction_impl_RootIndex_fdab(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
