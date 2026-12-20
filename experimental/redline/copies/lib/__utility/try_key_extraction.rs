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
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::lib::__hash_table::{
    __hash_iterator_a5f8, __hash_iterator_e46a, __hash_table_458e___emplace_unique_58a3_Lambda_792,
    __hash_table_458e___emplace_unique_58a3_Lambda_841, __hash_table_4fd5___emplace_unique_689c_Lambda_792,
    __hash_table_4fd5___emplace_unique_689c_Lambda_841, __hash_table_6d31___emplace_unique_b220_Lambda_792,
    __hash_table_6d31___emplace_unique_b220_Lambda_841, __hash_table_87be___emplace_unique_4ef4_Lambda_792,
    __hash_table_87be___emplace_unique_4ef4_Lambda_841,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __tree_3152___emplace_unique_e49c_Lambda_1078, __tree_3152___emplace_unique_e49c_Lambda_1090,
    __tree_6f32___emplace_unique_900a_Lambda_1078, __tree_6f32___emplace_unique_900a_Lambda_1090,
    __tree_8156___emplace_unique_6ea8_Lambda_1078, __tree_8156___emplace_unique_6ea8_Lambda_1090,
    __tree_b6eb___emplace_unique_21c2_Lambda_1078, __tree_b6eb___emplace_unique_21c2_Lambda_1090,
    __tree_bf3c___emplace_unique_1627_Lambda_1078, __tree_bf3c___emplace_unique_1627_Lambda_1090,
    __tree_c2e5___emplace_unique_64b3_Lambda_1078, __tree_c2e5___emplace_unique_64b3_Lambda_1090, __tree_iterator_380e,
    __tree_iterator_60b0, __tree_iterator_7a8e, __tree_iterator_a2c5, __tree_iterator_a6a2, __tree_iterator_af2b,
    __tree_iterator_string_d3f1, __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
};
use crate::lib::__utility::pair::{pair, pair_670a, pair_6d7b};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::priority_tag::__priority_tag_0;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_bb6fb,
    __Cr_tuple_string_view_ref_c4d50,
};

pub unsafe fn __try_key_extraction_impl_string_0cc4(
    p1: __priority_tag_0,
    p2: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __without_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __args: *mut basic_string_view<i8, char_traits_i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090::call(
        &raw const __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_void_Lambda_Lambda_u32_ref_0(
    p1: __priority_tag_1,
    __with_key: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    p3: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
    __arg: *mut u32,
) {
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186::call_u32_ref(
        &raw const __with_key,
        __arg,
        __arg,
    );
}

pub unsafe fn __try_key_extraction_impl_string_faac(
    p1: __priority_tag_1,
    __with_key: __hash_table_458e___emplace_unique_58a3_Lambda_792,
    p3: __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_e46a, bool> {
    __hash_table_458e___emplace_unique_58a3_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_70371(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_dbbe(
    p1: __priority_tag_1,
    __with_key: __tree_8156___emplace_unique_6ea8_Lambda_1078,
    p3: __tree_8156___emplace_unique_6ea8_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_380e, bool> {
    __tree_8156___emplace_unique_6ea8_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_02837(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_8443(
    p1: __priority_tag_1,
    __with_key: __tree_3152___emplace_unique_e49c_Lambda_1078,
    p3: __tree_3152___emplace_unique_e49c_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __tree_3152___emplace_unique_e49c_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_d9628(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_c711(
    p1: __priority_tag_1,
    __with_key: __tree_6f32___emplace_unique_900a_Lambda_1078,
    p3: __tree_6f32___emplace_unique_900a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_60b0, bool> {
    __tree_6f32___emplace_unique_900a_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_44c65(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_view_f2fa(
    p1: __priority_tag_1,
    __with_key: __hash_table_87be___emplace_unique_4ef4_Lambda_792,
    p3: __hash_table_87be___emplace_unique_4ef4_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_view_ref_c4d50,
    __tuple2: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
) -> pair<__hash_iterator_a5f8, bool> {
    __hash_table_87be___emplace_unique_4ef4_Lambda_792::call_string_view_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string_view<i8, char_traits_i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_view_3aca(
    p1: __priority_tag_1,
    __with_key: __tree_b6eb___emplace_unique_21c2_Lambda_1078,
    p3: __tree_b6eb___emplace_unique_21c2_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_view_ref_bb6fb,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_a6a2, bool> {
    __tree_b6eb___emplace_unique_21c2_Lambda_1078::call_string_view_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string_view<i8, char_traits_i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_fc44(
    p1: __priority_tag_1,
    __with_key: __hash_table_4fd5___emplace_unique_689c_Lambda_792,
    p3: __hash_table_4fd5___emplace_unique_689c_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_670a {
    __hash_table_4fd5___emplace_unique_689c_Lambda_792::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_462c2(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_f0d0(
    p1: __priority_tag_1,
    __with_key: __hash_table_6d31___emplace_unique_b220_Lambda_792,
    p3: __hash_table_6d31___emplace_unique_b220_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_6d7b {
    __hash_table_6d31___emplace_unique_b220_Lambda_792::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_269f7(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_c0b1(
    p1: __priority_tag_1,
    __with_key: __tree_c2e5___emplace_unique_64b3_Lambda_1078,
    p3: __tree_c2e5___emplace_unique_64b3_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const usize>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_7a8e, bool> {
    __tree_c2e5___emplace_unique_64b3_Lambda_1078::__Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_cd54a(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const usize>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_b17c(
    p1: __priority_tag_1,
    __with_key: __tree_bf3c___emplace_unique_1627_Lambda_1078,
    p3: __tree_bf3c___emplace_unique_1627_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut usize>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_a2c5, bool> {
    __tree_bf3c___emplace_unique_1627_Lambda_1078::__Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_65af5(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut usize>(__tuple1),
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
pub unsafe fn __try_key_extraction_string_Lambda_6ce0(
    __with_key: __hash_table_458e___emplace_unique_58a3_Lambda_792,
    __without_key: __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_e46a, bool> {
    __try_key_extraction_impl_string_faac(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_f264(
    __with_key: __tree_6f32___emplace_unique_900a_Lambda_1078,
    __without_key: __tree_6f32___emplace_unique_900a_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_60b0, bool> {
    __try_key_extraction_impl_string_c711(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_6aa9(
    __with_key: __tree_8156___emplace_unique_6ea8_Lambda_1078,
    __without_key: __tree_8156___emplace_unique_6ea8_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_380e, bool> {
    __try_key_extraction_impl_string_dbbe(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_049c(
    __with_key: __tree_3152___emplace_unique_e49c_Lambda_1078,
    __without_key: __tree_3152___emplace_unique_e49c_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_af2b, bool> {
    __try_key_extraction_impl_string_8443(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_ed1b(
    __with_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __without_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __args: *mut basic_string_view<i8, char_traits_i8>,
) -> pair<__tree_iterator_string_d3f1, bool> {
    __try_key_extraction_impl_string_0cc4(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_view_1c83(
    __with_key: __hash_table_87be___emplace_unique_4ef4_Lambda_792,
    __without_key: __hash_table_87be___emplace_unique_4ef4_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_view_ref_c4d50,
    __args_5: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
) -> pair<__hash_iterator_a5f8, bool> {
    __try_key_extraction_impl_string_view_f2fa(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_view_6f77(
    __with_key: __tree_b6eb___emplace_unique_21c2_Lambda_1078,
    __without_key: __tree_b6eb___emplace_unique_21c2_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_view_ref_bb6fb,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_a6a2, bool> {
    __try_key_extraction_impl_string_view_3aca(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_2a64(
    __with_key: __hash_table_6d31___emplace_unique_b220_Lambda_792,
    __without_key: __hash_table_6d31___emplace_unique_b220_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_6d7b {
    __try_key_extraction_impl_u32_f0d0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_6c5d(
    __with_key: __hash_table_4fd5___emplace_unique_689c_Lambda_792,
    __without_key: __hash_table_4fd5___emplace_unique_689c_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_670a {
    __try_key_extraction_impl_u32_fc44(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_Lambda_u32_ref(
    __with_key: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    __without_key: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
    __args: *mut u32,
) {
    __try_key_extraction_impl_u32_void_Lambda_Lambda_u32_ref_0(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_usize_Lambda_742a(
    __with_key: __tree_c2e5___emplace_unique_64b3_Lambda_1078,
    __without_key: __tree_c2e5___emplace_unique_64b3_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const usize>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_7a8e, bool> {
    __try_key_extraction_impl_usize_c0b1(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_c1dc(
    __with_key: __tree_bf3c___emplace_unique_1627_Lambda_1078,
    __without_key: __tree_bf3c___emplace_unique_1627_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut usize>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_a2c5, bool> {
    __try_key_extraction_impl_usize_b17c(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
