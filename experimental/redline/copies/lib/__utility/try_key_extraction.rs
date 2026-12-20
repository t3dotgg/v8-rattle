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
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_table_1623___emplace_unique_ccec_Lambda_792, __hash_table_1623___emplace_unique_ccec_Lambda_841,
    __hash_table_458e___emplace_unique_58a3_Lambda_792, __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __hash_table_4fd5___emplace_unique_689c_Lambda_792, __hash_table_4fd5___emplace_unique_689c_Lambda_841,
    __hash_table_6d31___emplace_unique_b220_Lambda_792, __hash_table_6d31___emplace_unique_b220_Lambda_841,
    __hash_table_87be___emplace_unique_4ef4_Lambda_792, __hash_table_87be___emplace_unique_4ef4_Lambda_841,
    __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792,
    __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_841,
    __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792,
    __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_841,
    __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792,
    __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_841,
};
use crate::experimental::redline::copies::lib::__tree::{
    __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078,
    __tree_056b___emplace_unique_string_ref_Entry_Lambda_1090, __tree_3152___emplace_unique_e49c_Lambda_1078,
    __tree_3152___emplace_unique_e49c_Lambda_1090, __tree_6f32___emplace_unique_900a_Lambda_1078,
    __tree_6f32___emplace_unique_900a_Lambda_1090, __tree_8156___emplace_unique_6ea8_Lambda_1078,
    __tree_8156___emplace_unique_6ea8_Lambda_1090, __tree_b6eb___emplace_unique_21c2_Lambda_1078,
    __tree_b6eb___emplace_unique_21c2_Lambda_1090, __tree_bf3c___emplace_unique_1627_Lambda_1078,
    __tree_bf3c___emplace_unique_1627_Lambda_1090, __tree_c2e5___emplace_unique_64b3_Lambda_1078,
    __tree_c2e5___emplace_unique_64b3_Lambda_1090, __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078,
    __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1090,
    __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078,
    __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1090,
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_0046, pair_16c4, pair_1b66, pair_2ecd, pair_30e2, pair_38d9, pair_670a, pair_7346, pair_8f3a, pair_bfe9,
    pair_c313, pair_cab6, pair_d699, pair_de78, pair_e91c,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_Statement_ptr;
use crate::experimental::redline::copies::lib::tuple::tuple_BindingInfo_ref;
use crate::experimental::redline::core_::selection::{
    SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
};
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::lib::__utility::pair::{pair_44d5, pair_4f21};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::priority_tag::__priority_tag_0;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    __Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple, tuple_usize_ref,
};
use crate::src::copies::lib::__utility::pair::pair_6d7b;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035,
    __Cr_tuple_u32_ref_08377, __Cr_tuple_usize_ref_70780, get_0_string_view_ref, tuple_string_view_ref,
};

pub unsafe fn __try_key_extraction_impl_string_0cc4(
    p1: __priority_tag_0,
    p2: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __without_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __args: *mut string_view,
) -> pair_44d5 {
    __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090::call(
        &raw const __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_impl_ba16(
    p1: __priority_tag_1,
    __with_key: __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792,
    p3: __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_841,
    __arg: *const *const Identifier,
) -> pair_cab6 {
    __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Statement_ptr_c389(
    p1: __priority_tag_1,
    __with_key: __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792,
    p3: __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_841,
    __arg: *const *mut Statement,
) -> pair_16c4 {
    __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_148b(
    p1: __priority_tag_1,
    __with_key: __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792,
    p3: __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_841,
    __arg: *const *mut vector_Statement_ptr,
) -> pair_7346 {
    __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792::call(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_void_Lambda_Lambda_u32_ref_0(
    p1: __priority_tag_1,
    __with_key: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186,
    p3: __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202,
    __arg: *mut u32,
) {
    __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186::call(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_string_b8a0(
    p1: __priority_tag_1,
    __with_key: __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078,
    p3: __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistry_const_Program_Entry,
) -> pair_30e2 {
    __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_b1c1(
    p1: __priority_tag_1,
    __with_key: __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078,
    p3: __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistry_Generator_Entry,
) -> pair_38d9 {
    __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_040b(
    p1: __priority_tag_1,
    __with_key: __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078,
    p3: __tree_056b___emplace_unique_string_ref_Entry_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistry_Mutator_Entry,
) -> pair_0046 {
    __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_faac(
    p1: __priority_tag_1,
    __with_key: __hash_table_458e___emplace_unique_58a3_Lambda_792,
    p3: __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_e91c {
    __hash_table_458e___emplace_unique_58a3_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_8f3a {
    __tree_8156___emplace_unique_6ea8_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_4f21 {
    __tree_3152___emplace_unique_e49c_Lambda_1078::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_2ecd {
    __tree_6f32___emplace_unique_900a_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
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
    __tuple1: *mut tuple_string_view_ref,
    __tuple2: *mut tuple_BindingInfo_ref,
) -> pair_bfe9 {
    __hash_table_87be___emplace_unique_4ef4_Lambda_792::call(
        &raw const __with_key,
        get_0_string_view_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_view_3aca(
    p1: __priority_tag_1,
    __with_key: __tree_b6eb___emplace_unique_21c2_Lambda_1078,
    p3: __tree_b6eb___emplace_unique_21c2_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __tuple2: *mut tuple,
) -> pair_de78 {
    __tree_b6eb___emplace_unique_21c2_Lambda_1078::call(
        &raw const __with_key,
        crate::experimental::redline::copies::lib::tuple::get_0_string_view_ref(__tuple1),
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
    __tuple1: *mut __Cr_tuple_u32_ref_08377,
    __tuple2: *mut tuple,
) -> pair_670a {
    __hash_table_4fd5___emplace_unique_689c_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_8e9c(
    p1: __priority_tag_1,
    __with_key: __hash_table_1623___emplace_unique_ccec_Lambda_792,
    p3: __hash_table_1623___emplace_unique_ccec_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_u32_ref_08377,
    __tuple2: *mut tuple,
) -> pair_1b66 {
    __hash_table_1623___emplace_unique_ccec_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__tuple1),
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
    __tuple1: *mut __Cr_tuple_u32_ref_08377,
    __tuple2: *mut tuple,
) -> pair_6d7b {
    __hash_table_6d31___emplace_unique_b220_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__tuple1),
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
    __tuple1: *mut tuple_usize_ref,
    __tuple2: *mut tuple,
) -> pair_d699 {
    __tree_c2e5___emplace_unique_64b3_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__tuple1),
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
    __tuple1: *mut __Cr_tuple_usize_ref_70780,
    __tuple2: *mut tuple,
) -> pair_c313 {
    __tree_bf3c___emplace_unique_1627_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__tuple1),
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
pub unsafe fn __try_key_extraction_1009(
    __with_key: __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792,
    __without_key: __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_841,
    __args: *const *const Identifier,
) -> pair_cab6 {
    __try_key_extraction_impl_ba16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Statement_ptr_6a6b(
    __with_key: __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792,
    __without_key: __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_841,
    __args: *const *mut Statement,
) -> pair_16c4 {
    __try_key_extraction_impl_Statement_ptr_c389(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_6ce0(
    __with_key: __hash_table_458e___emplace_unique_58a3_Lambda_792,
    __without_key: __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_e91c {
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
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_2ecd {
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
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_8f3a {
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
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_4f21 {
    __try_key_extraction_impl_string_8443(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_d530(
    __with_key: __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078,
    __without_key: __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1090,
    __args: *mut string,
    __args_4: *mut SelectorRegistry_const_Program_Entry,
) -> pair_30e2 {
    __try_key_extraction_impl_string_b8a0(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_d30b(
    __with_key: __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078,
    __without_key: __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1090,
    __args: *mut string,
    __args_4: *mut SelectorRegistry_Generator_Entry,
) -> pair_38d9 {
    __try_key_extraction_impl_string_b1c1(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_3a1c(
    __with_key: __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078,
    __without_key: __tree_056b___emplace_unique_string_ref_Entry_Lambda_1090,
    __args: *mut string,
    __args_4: *mut SelectorRegistry_Mutator_Entry,
) -> pair_0046 {
    __try_key_extraction_impl_string_040b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_ed1b(
    __with_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078,
    __without_key: __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090,
    __args: *mut string_view,
) -> pair_44d5 {
    __try_key_extraction_impl_string_0cc4(
        *(&mut rt::zeroed!(__priority_tag_1) as *mut __priority_tag_1 as *mut __priority_tag_0),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_view_1c83(
    __with_key: __hash_table_87be___emplace_unique_4ef4_Lambda_792,
    __without_key: __hash_table_87be___emplace_unique_4ef4_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_string_view_ref,
    __args_5: *mut tuple_BindingInfo_ref,
) -> pair_bfe9 {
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
    __args: *const piecewise_construct_t,
    __args_4: *mut crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref,
    __args_5: *mut tuple,
) -> pair_de78 {
    __try_key_extraction_impl_string_view_3aca(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_0d49(
    __with_key: __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792,
    __without_key: __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_841,
    __args: *const *mut vector_Statement_ptr,
) -> pair_7346 {
    __try_key_extraction_impl_148b(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_u32_Lambda_2a64(
    __with_key: __hash_table_6d31___emplace_unique_b220_Lambda_792,
    __without_key: __hash_table_6d31___emplace_unique_b220_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_08377,
    __args_5: *mut tuple,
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

pub unsafe fn __try_key_extraction_u32_Lambda_0125(
    __with_key: __hash_table_1623___emplace_unique_ccec_Lambda_792,
    __without_key: __hash_table_1623___emplace_unique_ccec_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_08377,
    __args_5: *mut tuple,
) -> pair_1b66 {
    __try_key_extraction_impl_u32_8e9c(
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
    __args_4: *mut __Cr_tuple_u32_ref_08377,
    __args_5: *mut tuple,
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
    __args_4: *mut tuple_usize_ref,
    __args_5: *mut tuple,
) -> pair_d699 {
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
    __args_4: *mut __Cr_tuple_usize_ref_70780,
    __args_5: *mut tuple,
) -> pair_c313 {
    __try_key_extraction_impl_usize_b17c(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
