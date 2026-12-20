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
use crate::lib::__utility::pair::pair_9d8a;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple};
use crate::src::copies::lib::__utility::pair::pair_8699;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_Isolate_ptr_ref_tuple_Isolate_ptr_ref_ref_1086_93ef9,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033,
    __Cr_tuple_Isolate_ptr_ref_5cd55, __Cr_tuple_u32_ref_e6c8d, get_0_void_ptr_ref, tuple_void_ptr_ref,
};
use crate::src::d8::copies::lib::__hash_table::{
    __hash_table_0933___emplace_unique_24fe_Lambda_792, __hash_table_0933___emplace_unique_24fe_Lambda_841,
    __hash_table_1193___emplace_unique_84ce_Lambda_792, __hash_table_1193___emplace_unique_84ce_Lambda_841,
    __hash_table_302c___emplace_unique_64c2_Lambda_792, __hash_table_302c___emplace_unique_64c2_Lambda_841,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841,
    __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792,
    __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_841,
    __hash_table_ac44___emplace_unique_955e_Lambda_792, __hash_table_ac44___emplace_unique_955e_Lambda_841,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
    __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792,
    __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_841,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__tree::{
    __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078,
    __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1090, __tree_2746___emplace_unique_3f45_Lambda_1078,
    __tree_2746___emplace_unique_3f45_Lambda_1090, __tree_32b9___emplace_unique_257a_Lambda_1078,
    __tree_32b9___emplace_unique_257a_Lambda_1090, __tree_4bc3___emplace_unique_489e_Lambda_1078,
    __tree_4bc3___emplace_unique_489e_Lambda_1090, __tree_bcbe___emplace_unique_3025_Lambda_1078,
    __tree_bcbe___emplace_unique_3025_Lambda_1090, __tree_d522___emplace_unique_f770_Lambda_1078,
    __tree_d522___emplace_unique_f770_Lambda_1090, __tree_daff___emplace_unique_a8d5_Lambda_1078,
    __tree_daff___emplace_unique_a8d5_Lambda_1090, __tree_f33f___emplace_unique_5f97_Lambda_1078,
    __tree_f33f___emplace_unique_5f97_Lambda_1090,
};
use crate::src::d8::copies::lib::__utility::pair::{
    pair_020e, pair_1a03, pair_1e21, pair_3d0d, pair_4070, pair_4d86, pair_5809, pair_5e2c, pair_6029, pair_84e5,
    pair_9cfd, pair_Global_Context_Global_Function, pair_Global_Module_string, pair_a57d, pair_b632, pair_c3ae,
    pair_cfc1, pair_f6dd,
};
use crate::src::d8::copies::lib::tuple::{
    get_0_TaskRunner_ptr_ref, get_0_pair_string_ScriptType_ref, tuple_TaskRunner_ptr_ref, tuple_TimeTicks_ref,
    tuple_pair_string_ScriptType_ref,
};
use crate::src::d8::d8::DynamicImportData;

pub unsafe fn __try_key_extraction_impl_b646(
    p1: __priority_tag_1,
    __with_key: __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792,
    p3: __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_841,
    __arg: *const shared_ptr_Worker,
) -> pair_4070 {
    __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_5073(
    p1: __priority_tag_1,
    __with_key: __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078,
    p3: __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1090,
    __arg: *mut shared_ptr_Worker,
) -> pair_4d86 {
    __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_fbd6(
    p1: __priority_tag_1,
    __with_key: __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792,
    p3: __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_841,
    __arg: *const *mut DynamicImportData,
) -> pair_1a03 {
    __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_f4de(
    p1: __priority_tag_1,
    __with_key: __tree_d522___emplace_unique_f770_Lambda_1078,
    p3: __tree_d522___emplace_unique_f770_Lambda_1090,
    __arg: *mut pair_cfc1,
) -> pair_3d0d {
    __tree_d522___emplace_unique_f770_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_3ffb(
    p1: __priority_tag_1,
    __with_key: __tree_4bc3___emplace_unique_489e_Lambda_1078,
    p3: __tree_4bc3___emplace_unique_489e_Lambda_1090,
    __arg: *mut pair_b632,
) -> pair_1e21 {
    __tree_4bc3___emplace_unique_489e_Lambda_1078::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_Global_Module_59ce(
    p1: __priority_tag_1,
    __with_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    p3: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
    __arg: *mut pair_Global_Module_string,
) -> pair_6029 {
    __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_649c(
    p1: __priority_tag_1,
    __with_key: __tree_f33f___emplace_unique_5f97_Lambda_1078,
    p3: __tree_f33f___emplace_unique_5f97_Lambda_1090,
    __arg1: *const shared_ptr_Worker,
    __arg2: *mut pair_Global_Context_Global_Function,
) -> pair_c3ae {
    __tree_f33f___emplace_unique_5f97_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_ed8f(
    p1: __priority_tag_1,
    __with_key: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792,
    p3: __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_841,
    __arg1: *const string,
    __arg2: *const string,
) -> pair_9d8a {
    __hash_table_67aa___emplace_unique_string_ref_string_ref_Lambda_792::call(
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
    __tuple1: *mut tuple_pair_string_ScriptType_ref,
    __tuple2: *mut tuple,
) -> pair_a57d {
    __tree_2746___emplace_unique_3f45_Lambda_1078::call(
        &raw const __with_key,
        get_0_pair_string_ScriptType_ref(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_020e {
    __hash_table_ac44___emplace_unique_955e_Lambda_792::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_7c4f5,
    __tuple2: *mut tuple,
) -> pair_5e2c {
    __hash_table_302c___emplace_unique_64c2_Lambda_792::call(
        &raw const __with_key,
        get_0_string_ref(__tuple1),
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
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple_TimeTicks_ref,
) -> pair_84e5 {
    __tree_bcbe___emplace_unique_3025_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_u32_c2ad(
    p1: __priority_tag_1,
    __with_key: __tree_32b9___emplace_unique_257a_Lambda_1078,
    p3: __tree_32b9___emplace_unique_257a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_u32_ref_e6c8d,
    __tuple2: *mut tuple,
) -> pair_8699 {
    __tree_32b9___emplace_unique_257a_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033(__tuple1),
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
    __tuple1: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
    __tuple2: *mut tuple,
) -> pair_f6dd {
    __tree_daff___emplace_unique_a8d5_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_Isolate_ptr_ref_tuple_Isolate_ptr_ref_ref_1086_93ef9(__tuple1),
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
    __tuple1: *mut tuple_TaskRunner_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_5809 {
    __hash_table_0933___emplace_unique_24fe_Lambda_792::call(
        &raw const __with_key,
        get_0_TaskRunner_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_void_ptr_6394(
    p1: __priority_tag_1,
    __with_key: __hash_table_1193___emplace_unique_84ce_Lambda_792,
    p3: __hash_table_1193___emplace_unique_84ce_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_void_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_9cfd {
    __hash_table_1193___emplace_unique_84ce_Lambda_792::call(
        &raw const __with_key,
        get_0_void_ptr_ref(__tuple1),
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
pub unsafe fn __try_key_extraction_8c76(
    __with_key: __tree_d522___emplace_unique_f770_Lambda_1078,
    __without_key: __tree_d522___emplace_unique_f770_Lambda_1090,
    __args: *mut pair_cfc1,
) -> pair_3d0d {
    __try_key_extraction_impl_f4de(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_ae46(
    __with_key: __tree_4bc3___emplace_unique_489e_Lambda_1078,
    __without_key: __tree_4bc3___emplace_unique_489e_Lambda_1090,
    __args: *mut pair_b632,
) -> pair_1e21 {
    __try_key_extraction_impl_3ffb(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_1643(
    __with_key: __tree_2746___emplace_unique_3f45_Lambda_1078,
    __without_key: __tree_2746___emplace_unique_3f45_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_pair_string_ScriptType_ref,
    __args_5: *mut tuple,
) -> pair_a57d {
    __try_key_extraction_impl_612c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_65b8(
    __with_key: __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_792,
    __without_key: __hash_table_6f07___emplace_unique_shared_ptr_Worker_ref_Lambda_841,
    __args: *const shared_ptr_Worker,
) -> pair_4070 {
    __try_key_extraction_impl_b646(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_0c9b(
    __with_key: __tree_f33f___emplace_unique_5f97_Lambda_1078,
    __without_key: __tree_f33f___emplace_unique_5f97_Lambda_1090,
    __args: *const shared_ptr_Worker,
    __args_4: *mut pair_Global_Context_Global_Function,
) -> pair_c3ae {
    __try_key_extraction_impl_649c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_29cb(
    __with_key: __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078,
    __without_key: __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1090,
    __args: *mut shared_ptr_Worker,
) -> pair_4d86 {
    __try_key_extraction_impl_5073(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_4dad(
    __with_key: __hash_table_302c___emplace_unique_64c2_Lambda_792,
    __without_key: __hash_table_302c___emplace_unique_64c2_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_5e2c {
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
    __args_4: *mut __Cr_tuple_string_ref_7c4f5,
    __args_5: *mut tuple,
) -> pair_020e {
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
    __args: *const string,
    __args_4: *const string,
) -> pair_9d8a {
    __try_key_extraction_impl_string_ed8f(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_3cbb(
    __with_key: __tree_bcbe___emplace_unique_3025_Lambda_1078,
    __without_key: __tree_bcbe___emplace_unique_3025_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple_TimeTicks_ref,
) -> pair_84e5 {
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
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_u32_ref_e6c8d,
    __args_5: *mut tuple,
) -> pair_8699 {
    __try_key_extraction_impl_u32_c2ad(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_0a23(
    __with_key: __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_792,
    __without_key: __hash_table_d8ad___emplace_unique_DynamicImportData_ptr_ref_Lambda_841,
    __args: *const *mut DynamicImportData,
) -> pair_1a03 {
    __try_key_extraction_impl_fbd6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Global_Module_b8c0(
    __with_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_792,
    __without_key: __hash_table_bf6b___emplace_unique_pair_Global_Module_string_Lambda_841,
    __args: *mut pair_Global_Module_string,
) -> pair_6029 {
    __try_key_extraction_impl_Global_Module_59ce(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Isolate_ptr_dea1(
    __with_key: __tree_daff___emplace_unique_a8d5_Lambda_1078,
    __without_key: __tree_daff___emplace_unique_a8d5_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
    __args_5: *mut tuple,
) -> pair_f6dd {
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
    __args_4: *mut tuple_TaskRunner_ptr_ref,
    __args_5: *mut tuple,
) -> pair_5809 {
    __try_key_extraction_impl_TaskRunner_ptr_2cb5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_void_ptr_Lambda_fed4(
    __with_key: __hash_table_1193___emplace_unique_84ce_Lambda_792,
    __without_key: __hash_table_1193___emplace_unique_84ce_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_void_ptr_ref,
    __args_5: *mut tuple,
) -> pair_9cfd {
    __try_key_extraction_impl_void_ptr_6394(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
