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
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__hash_table::{
    __hash_iterator_0c20, __hash_iterator_77ff, __hash_iterator_79e9, __hash_iterator_9f7a, __hash_iterator_d1f7,
    __hash_table_0933___emplace_unique_24fe_Lambda_792, __hash_table_0933___emplace_unique_24fe_Lambda_841,
    __hash_table_302c___emplace_unique_64c2_Lambda_792, __hash_table_302c___emplace_unique_64c2_Lambda_841,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841,
    __hash_table_ac44___emplace_unique_955e_Lambda_792, __hash_table_ac44___emplace_unique_955e_Lambda_841,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__tree::{
    __tree_2746___emplace_unique_3f45_Lambda_1078, __tree_2746___emplace_unique_3f45_Lambda_1090,
    __tree_32b9___emplace_unique_257a_Lambda_1078, __tree_32b9___emplace_unique_257a_Lambda_1090,
    __tree_bcbe___emplace_unique_3025_Lambda_1078, __tree_bcbe___emplace_unique_3025_Lambda_1090,
    __tree_daff___emplace_unique_a8d5_Lambda_1078, __tree_daff___emplace_unique_a8d5_Lambda_1090,
    __tree_f33f___emplace_unique_5f97_Lambda_1078, __tree_f33f___emplace_unique_5f97_Lambda_1090, __tree_iterator_538c,
    __tree_iterator_9024, __tree_iterator_a414, __tree_iterator_a665, __tree_iterator_ce59,
};
use crate::lib::__utility::pair::{
    pair, pair_Global_Context_Global_Function, pair_const_Global_Module_string, pair_const_string_i32,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::d8::Worker;

pub unsafe fn __try_key_extraction_impl_Global_Module_59ce(
    p1: __priority_tag_1,
    __with_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    p3: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
    __arg: *mut pair_const_Global_Module_string,
) -> pair<__hash_iterator_d1f7, bool> {
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792::call_Global_Module_ref(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_649c(
    p1: __priority_tag_1,
    __with_key: __tree_f33f___emplace_unique_5f97_Lambda_1078,
    p3: __tree_f33f___emplace_unique_5f97_Lambda_1090,
    __arg1: *const shared_ptr<Worker>,
    __arg2: *mut pair_Global_Context_Global_Function,
) -> pair<__tree_iterator_a665, bool> {
    __tree_f33f___emplace_unique_5f97_Lambda_1078::call_shared_ptr_Worker_ref(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_ed8f(
    p1: __priority_tag_1,
    __with_key: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    p3: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841,
    __arg1: *const basic_string<i8>,
    __arg2: *const basic_string<i8>,
) -> pair<__hash_iterator_0c20, bool> {
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792::call_string_ref_string_ref_string_ref_const(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_612c(
    p1: __priority_tag_1,
    __with_key: __tree_2746___emplace_unique_3f45_Lambda_1078,
    p3: __tree_2746___emplace_unique_3f45_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_9024, bool> {
    __tree_2746___emplace_unique_3f45_Lambda_1078::call_pair_string_ScriptType_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const pair_const_string_i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_5593(
    p1: __priority_tag_1,
    __with_key: __hash_table_ac44___emplace_unique_955e_Lambda_792,
    p3: __hash_table_ac44___emplace_unique_955e_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_77ff, bool> {
    __hash_table_ac44___emplace_unique_955e_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_f2e01(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_d79a(
    p1: __priority_tag_1,
    __with_key: __hash_table_302c___emplace_unique_64c2_Lambda_792,
    p3: __hash_table_302c___emplace_unique_64c2_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_9f7a, bool> {
    __hash_table_302c___emplace_unique_64c2_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_1c3d4(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_7fda(
    p1: __priority_tag_1,
    __with_key: __tree_bcbe___emplace_unique_3025_Lambda_1078,
    p3: __tree_bcbe___emplace_unique_3025_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __tuple2: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
) -> pair<__tree_iterator_a414, bool> {
    __tree_bcbe___emplace_unique_3025_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_5ea20(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_c2ad(
    p1: __priority_tag_1,
    __with_key: __tree_32b9___emplace_unique_257a_Lambda_1078,
    p3: __tree_32b9___emplace_unique_257a_Lambda_1090,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut u32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<__tree_iterator_ce59, bool> {
    __tree_32b9___emplace_unique_257a_Lambda_1078::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_07712(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_Isolate_ptr_aae2(
    p1: __priority_tag_1,
    __with_key: __tree_daff___emplace_unique_a8d5_Lambda_1078,
    p3: __tree_daff___emplace_unique_a8d5_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_538c, bool> {
    __tree_daff___emplace_unique_a8d5_Lambda_1078::__Cr_call_Isolate_ptr_ref_piecewise_construct_t_ref_tuple_bc774(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *mut Isolate>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_TaskRunner_ptr_2cb5(
    p1: __priority_tag_1,
    __with_key: __hash_table_0933___emplace_unique_24fe_Lambda_792,
    p3: __hash_table_0933___emplace_unique_24fe_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_79e9, bool> {
    __hash_table_0933___emplace_unique_24fe_Lambda_792::call_TaskRunner_ptr_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut *mut TaskRunner>(__tuple1),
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
pub unsafe fn __try_key_extraction_1643(
    __with_key: __tree_2746___emplace_unique_3f45_Lambda_1078,
    __without_key: __tree_2746___emplace_unique_3f45_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const pair_const_string_i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_9024, bool> {
    __try_key_extraction_impl_612c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_0c9b(
    __with_key: __tree_f33f___emplace_unique_5f97_Lambda_1078,
    __without_key: __tree_f33f___emplace_unique_5f97_Lambda_1090,
    __args: *const shared_ptr<Worker>,
    __args_4: *mut pair_Global_Context_Global_Function,
) -> pair<__tree_iterator_a665, bool> {
    __try_key_extraction_impl_649c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_4dad(
    __with_key: __hash_table_302c___emplace_unique_64c2_Lambda_792,
    __without_key: __hash_table_302c___emplace_unique_64c2_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_9f7a, bool> {
    __try_key_extraction_impl_string_d79a(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_5c82(
    __with_key: __hash_table_ac44___emplace_unique_955e_Lambda_792,
    __without_key: __hash_table_ac44___emplace_unique_955e_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_77ff, bool> {
    __try_key_extraction_impl_string_5593(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_5795(
    __with_key: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    __without_key: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841,
    __args: *const basic_string<i8>,
    __args_4: *const basic_string<i8>,
) -> pair<__hash_iterator_0c20, bool> {
    __try_key_extraction_impl_string_ed8f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_3cbb(
    __with_key: __tree_bcbe___emplace_unique_3025_Lambda_1078,
    __without_key: __tree_bcbe___emplace_unique_3025_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
) -> pair<__tree_iterator_a414, bool> {
    __try_key_extraction_impl_string_7fda(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_u32_Lambda_3008(
    __with_key: __tree_32b9___emplace_unique_257a_Lambda_1078,
    __without_key: __tree_32b9___emplace_unique_257a_Lambda_1090,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut u32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<__tree_iterator_ce59, bool> {
    __try_key_extraction_impl_u32_c2ad(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_Global_Module_b8c0(
    __with_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    __without_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
    __args: *mut pair_const_Global_Module_string,
) -> pair<__hash_iterator_d1f7, bool> {
    __try_key_extraction_impl_Global_Module_59ce(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Isolate_ptr_dea1(
    __with_key: __tree_daff___emplace_unique_a8d5_Lambda_1078,
    __without_key: __tree_daff___emplace_unique_a8d5_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_538c, bool> {
    __try_key_extraction_impl_Isolate_ptr_aae2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_TaskRunner_ptr_7bc2(
    __with_key: __hash_table_0933___emplace_unique_24fe_Lambda_792,
    __without_key: __hash_table_0933___emplace_unique_24fe_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator_79e9, bool> {
    __try_key_extraction_impl_TaskRunner_ptr_2cb5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
