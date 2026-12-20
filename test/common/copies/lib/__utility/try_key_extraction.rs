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
use crate::lib::__utility::pair::pair_737e;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{tuple, tuple_usize_ref};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e, __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035,
    __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_usize_ref_70780,
};
use crate::test_::common::copies::lib::__hash_table::{
    __hash_table_495f___emplace_unique_03e4_Lambda_792, __hash_table_495f___emplace_unique_03e4_Lambda_841,
    __hash_table_495f___emplace_unique_d094_Lambda_792, __hash_table_495f___emplace_unique_d094_Lambda_841,
    __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792,
    __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841,
    __hash_table_bcf4___emplace_unique_69ec_Lambda_792, __hash_table_bcf4___emplace_unique_69ec_Lambda_841,
    __hash_table_string_e946___emplace_unique_string_Lambda_792,
    __hash_table_string_e946___emplace_unique_string_Lambda_841,
};
use crate::test_::common::copies::lib::__tree::{
    __tree_0d79___emplace_unique_d44a_Lambda_1078, __tree_0d79___emplace_unique_d44a_Lambda_1090,
    __tree_3565___emplace_unique_1513_Lambda_1078, __tree_3565___emplace_unique_1513_Lambda_1090,
    __tree_3565___emplace_unique_5f6a_Lambda_1078, __tree_3565___emplace_unique_5f6a_Lambda_1090,
    __tree_518b___emplace_unique_4061_Lambda_1078, __tree_518b___emplace_unique_4061_Lambda_1090,
    __tree_7745___emplace_unique_b071_Lambda_1078, __tree_7745___emplace_unique_b071_Lambda_1090,
    __tree_7fba___emplace_unique_eb7f_Lambda_1078, __tree_7fba___emplace_unique_eb7f_Lambda_1090,
    __tree_8493___emplace_unique_8bc3_Lambda_1078, __tree_8493___emplace_unique_8bc3_Lambda_1090,
    __tree_9d5c___emplace_unique_24f8_Lambda_1078, __tree_9d5c___emplace_unique_24f8_Lambda_1090,
    __tree_9e4a___emplace_unique_string_1af0_Lambda_1078, __tree_9e4a___emplace_unique_string_1af0_Lambda_1090,
    __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078,
    __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_00ad, pair_19c7, pair_2f4e, pair_31c7, pair_43f2, pair_85a7, pair_8b05, pair_abad, pair_b14a, pair_cb39,
    pair_def4, pair_e2a8,
};
use crate::test_::common::copies::lib::tuple::{
    __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_0c9bc,
    __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_c8c01, __Cr_tuple_vector_u16_ref_0ae57,
    __Cr_tuple_vector_u16_ref_1bb5f, get_0_WasmOpcode_ref, get_0_void_ptr_ref, tuple_WasmOpcode_ref,
    tuple_void_ptr_ref,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;

pub unsafe fn __try_key_extraction_impl_string_fa64(
    p1: __priority_tag_1,
    __with_key: __hash_table_string_e946___emplace_unique_string_Lambda_792,
    p3: __hash_table_string_e946___emplace_unique_string_Lambda_841,
    __arg: *mut string,
) -> pair_737e {
    __hash_table_string_e946___emplace_unique_string_Lambda_792::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Expectation_17d8(
    p1: __priority_tag_1,
    __with_key: __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078,
    p3: __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090,
    __arg: *const Expectation,
) -> pair_19c7 {
    __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_d402(
    p1: __priority_tag_1,
    __with_key: __tree_518b___emplace_unique_4061_Lambda_1078,
    p3: __tree_518b___emplace_unique_4061_Lambda_1090,
    __arg: *const *mut UntypedFunctionMockerBase,
) -> pair_abad {
    __tree_518b___emplace_unique_4061_Lambda_1078::call(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_4ee6(
    p1: __priority_tag_1,
    __with_key: __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792,
    p3: __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841,
    __arg1: *const string,
    __arg2: *const *mut TestSuite,
) -> pair_8b05 {
    __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792::call(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_db49(
    p1: __priority_tag_1,
    __with_key: __tree_9e4a___emplace_unique_string_1af0_Lambda_1078,
    p3: __tree_9e4a___emplace_unique_string_1af0_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> pair_85a7 {
    __tree_9e4a___emplace_unique_string_1af0_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_const_void_ptr_7165(
    p1: __priority_tag_1,
    __with_key: __tree_0d79___emplace_unique_d44a_Lambda_1078,
    p3: __tree_0d79___emplace_unique_d44a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_void_ptr_ref,
    __tuple2: *mut tuple,
) -> pair_b14a {
    __tree_0d79___emplace_unique_d44a_Lambda_1078::call(
        &raw const __with_key,
        get_0_void_ptr_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_aafa(
    p1: __priority_tag_1,
    __with_key: __tree_8493___emplace_unique_8bc3_Lambda_1078,
    p3: __tree_8493___emplace_unique_8bc3_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_7cb02,
    __tuple2: *mut tuple,
) -> pair_2f4e {
    __tree_8493___emplace_unique_8bc3_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_6b15(
    p1: __priority_tag_1,
    __with_key: __tree_7fba___emplace_unique_eb7f_Lambda_1078,
    p3: __tree_7fba___emplace_unique_eb7f_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_cb39 {
    __tree_7fba___emplace_unique_eb7f_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_ba00(
    p1: __priority_tag_1,
    __with_key: __tree_7745___emplace_unique_b071_Lambda_1078,
    p3: __tree_7745___emplace_unique_b071_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_42602,
    __tuple2: *mut tuple,
) -> pair_00ad {
    __tree_7745___emplace_unique_b071_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_vector_u16_091d(
    p1: __priority_tag_1,
    __with_key: __tree_3565___emplace_unique_1513_Lambda_1078,
    p3: __tree_3565___emplace_unique_1513_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_vector_u16_ref_1bb5f,
    __tuple2: *mut tuple,
) -> pair_e2a8 {
    __tree_3565___emplace_unique_1513_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_0c9bc(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_vector_u16_cb19(
    p1: __priority_tag_1,
    __with_key: __tree_3565___emplace_unique_5f6a_Lambda_1078,
    p3: __tree_3565___emplace_unique_5f6a_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_vector_u16_ref_0ae57,
    __tuple2: *mut tuple,
) -> pair_e2a8 {
    __tree_3565___emplace_unique_5f6a_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_c8c01(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_4378(
    p1: __priority_tag_1,
    __with_key: __hash_table_495f___emplace_unique_03e4_Lambda_792,
    p3: __hash_table_495f___emplace_unique_03e4_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_usize_ref,
    __tuple2: *mut tuple,
) -> pair_31c7 {
    __hash_table_495f___emplace_unique_03e4_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_usize_d2c2(
    p1: __priority_tag_1,
    __with_key: __hash_table_495f___emplace_unique_d094_Lambda_792,
    p3: __hash_table_495f___emplace_unique_d094_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_usize_ref_70780,
    __tuple2: *mut tuple,
) -> pair_31c7 {
    __hash_table_495f___emplace_unique_d094_Lambda_792::call(
        &raw const __with_key,
        __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_WasmOpcode_ad9f(
    p1: __priority_tag_1,
    __with_key: __hash_table_bcf4___emplace_unique_69ec_Lambda_792,
    p3: __hash_table_bcf4___emplace_unique_69ec_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_WasmOpcode_ref,
    __tuple2: *mut tuple,
) -> pair_43f2 {
    __hash_table_bcf4___emplace_unique_69ec_Lambda_792::call(
        &raw const __with_key,
        get_0_WasmOpcode_ref(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_WasmOpcode_0ab3(
    p1: __priority_tag_1,
    __with_key: __tree_9d5c___emplace_unique_24f8_Lambda_1078,
    p3: __tree_9d5c___emplace_unique_24f8_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_WasmOpcode_ref,
    __tuple2: *mut tuple,
) -> pair_def4 {
    __tree_9d5c___emplace_unique_24f8_Lambda_1078::call(
        &raw const __with_key,
        get_0_WasmOpcode_ref(__tuple1),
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
pub unsafe fn __try_key_extraction_const_void_ptr_3d06(
    __with_key: __tree_0d79___emplace_unique_d44a_Lambda_1078,
    __without_key: __tree_0d79___emplace_unique_d44a_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_void_ptr_ref,
    __args_5: *mut tuple,
) -> pair_b14a {
    __try_key_extraction_impl_const_void_ptr_7165(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_3683(
    __with_key: __tree_7fba___emplace_unique_eb7f_Lambda_1078,
    __without_key: __tree_7fba___emplace_unique_eb7f_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_cb39 {
    __try_key_extraction_impl_i32_6b15(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_71fa(
    __with_key: __tree_7745___emplace_unique_b071_Lambda_1078,
    __without_key: __tree_7745___emplace_unique_b071_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_42602,
    __args_5: *mut tuple,
) -> pair_00ad {
    __try_key_extraction_impl_i32_ba00(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_i32_Lambda_a73c(
    __with_key: __tree_8493___emplace_unique_8bc3_Lambda_1078,
    __without_key: __tree_8493___emplace_unique_8bc3_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_7cb02,
    __args_5: *mut tuple,
) -> pair_2f4e {
    __try_key_extraction_impl_i32_aafa(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_78e4(
    __with_key: __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792,
    __without_key: __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841,
    __args: *const string,
    __args_4: *const *mut TestSuite,
) -> pair_8b05 {
    __try_key_extraction_impl_string_4ee6(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_Lambda_string(
    __with_key: __hash_table_string_e946___emplace_unique_string_Lambda_792,
    __without_key: __hash_table_string_e946___emplace_unique_string_Lambda_841,
    __args: *mut string,
) -> pair_737e {
    __try_key_extraction_impl_string_fa64(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_Lambda_1f4e(
    __with_key: __tree_9e4a___emplace_unique_string_1af0_Lambda_1078,
    __without_key: __tree_9e4a___emplace_unique_string_1af0_Lambda_1090,
    __args: *mut string,
    __args_4: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
) -> pair_85a7 {
    __try_key_extraction_impl_string_db49(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_vector_u16_2fe4(
    __with_key: __tree_3565___emplace_unique_1513_Lambda_1078,
    __without_key: __tree_3565___emplace_unique_1513_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_vector_u16_ref_1bb5f,
    __args_5: *mut tuple,
) -> pair_e2a8 {
    __try_key_extraction_impl_vector_u16_091d(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_vector_u16_f2c8(
    __with_key: __tree_3565___emplace_unique_5f6a_Lambda_1078,
    __without_key: __tree_3565___emplace_unique_5f6a_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_vector_u16_ref_0ae57,
    __args_5: *mut tuple,
) -> pair_e2a8 {
    __try_key_extraction_impl_vector_u16_cb19(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_Expectation_f834(
    __with_key: __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078,
    __without_key: __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090,
    __args: *const Expectation,
) -> pair_19c7 {
    __try_key_extraction_impl_Expectation_17d8(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_e48d(
    __with_key: __tree_518b___emplace_unique_4061_Lambda_1078,
    __without_key: __tree_518b___emplace_unique_4061_Lambda_1090,
    __args: *const *mut UntypedFunctionMockerBase,
) -> pair_abad {
    __try_key_extraction_impl_d402(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_Lambda_cec8(
    __with_key: __hash_table_495f___emplace_unique_03e4_Lambda_792,
    __without_key: __hash_table_495f___emplace_unique_03e4_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_usize_ref,
    __args_5: *mut tuple,
) -> pair_31c7 {
    __try_key_extraction_impl_usize_4378(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_7697(
    __with_key: __hash_table_495f___emplace_unique_d094_Lambda_792,
    __without_key: __hash_table_495f___emplace_unique_d094_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_usize_ref_70780,
    __args_5: *mut tuple,
) -> pair_31c7 {
    __try_key_extraction_impl_usize_d2c2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_WasmOpcode_9c9b(
    __with_key: __hash_table_bcf4___emplace_unique_69ec_Lambda_792,
    __without_key: __hash_table_bcf4___emplace_unique_69ec_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_WasmOpcode_ref,
    __args_5: *mut tuple,
) -> pair_43f2 {
    __try_key_extraction_impl_WasmOpcode_ad9f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_WasmOpcode_089f(
    __with_key: __tree_9d5c___emplace_unique_24f8_Lambda_1078,
    __without_key: __tree_9d5c___emplace_unique_24f8_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple_WasmOpcode_ref,
    __args_5: *mut tuple,
) -> pair_def4 {
    __try_key_extraction_impl_WasmOpcode_0ab3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
