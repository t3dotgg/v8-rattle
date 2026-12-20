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
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687,
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039,
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3da17,
    __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792,
    __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_841,
};
use crate::lib::__tree::{
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090, __tree_ae29___emplace_unique_c497_Lambda_1078,
    __tree_ae29___emplace_unique_c497_Lambda_1090,
};
use crate::lib::__utility::pair::{pair_0f5f, pair_1966, pair_5072, pair_const_usize_usize, pair_e9ac};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple};
use crate::src::base::region_allocator::RegionAllocator_Region;

pub unsafe fn __try_key_extraction_impl_usize_a4db(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    p3: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039,
    __arg: *const usize,
) -> pair_0f5f {
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_a0c2(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687,
    p3: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3da17,
    __arg: *mut usize,
) -> pair_0f5f {
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_Region_ptr_9d2c(
    p1: __priority_tag_1,
    __with_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    p3: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __arg: *const *mut RegionAllocator_Region,
) -> pair_1966 {
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Region_ptr_2122(
    p1: __priority_tag_1,
    __with_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    p3: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090,
    __arg: *const *mut RegionAllocator_Region,
) -> pair_1966 {
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_408d(
    p1: __priority_tag_1,
    __with_key: __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792,
    p3: __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_841,
    __arg: *mut pair_const_usize_usize,
) -> pair_e9ac {
    __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string_a597(
    p1: __priority_tag_1,
    __with_key: __tree_ae29___emplace_unique_c497_Lambda_1078,
    p3: __tree_ae29___emplace_unique_c497_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_5072 {
    __tree_ae29___emplace_unique_c497_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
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
pub unsafe fn __try_key_extraction_string_Lambda_deda(
    __with_key: __tree_ae29___emplace_unique_c497_Lambda_1078,
    __without_key: __tree_ae29___emplace_unique_c497_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_5072 {
    __try_key_extraction_impl_string_a597(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_72534(
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    __without_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039,
    __args: *const usize,
) -> pair_0f5f {
    __try_key_extraction_impl_usize_a4db(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_89cc(
    __with_key: __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792,
    __without_key: __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_841,
    __args: *mut pair_const_usize_usize,
) -> pair_e9ac {
    __try_key_extraction_impl_usize_408d(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_36040(
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687,
    __without_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3da17,
    __args: *mut usize,
) -> pair_0f5f {
    __try_key_extraction_impl_usize_a0c2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Region_ptr_4158(
    __with_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    __without_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __args: *const *mut RegionAllocator_Region,
) -> pair_1966 {
    __try_key_extraction_impl_Region_ptr_9d2c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Region_ptr_fa24(
    __with_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    __without_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090,
    __args: *const *mut RegionAllocator_Region,
) -> pair_1966 {
    __try_key_extraction_impl_Region_ptr_2122(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
