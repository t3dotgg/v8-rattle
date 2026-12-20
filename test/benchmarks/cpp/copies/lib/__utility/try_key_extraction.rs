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
use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__utility::pair::pair_4f21;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2, __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51,
    __Cr_tuple_i32_ref_7cb02,
};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__tree::{
    __tree_28bb___emplace_unique_495c_Lambda_1078, __tree_28bb___emplace_unique_495c_Lambda_1090,
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090,
    __tree_2d39___emplace_unique_string_string_Lambda_1078, __tree_2d39___emplace_unique_string_string_Lambda_1090,
    __tree_4626___emplace_unique_149b_Lambda_1078, __tree_4626___emplace_unique_149b_Lambda_1090,
    __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078,
    __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090, __tree_b5b3___emplace_unique_d396_Lambda_1078,
    __tree_b5b3___emplace_unique_d396_Lambda_1090, __tree_e2ee___emplace_unique_4e4b_Lambda_1078,
    __tree_e2ee___emplace_unique_4e4b_Lambda_1090,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{pair_4edf, pair_bfea, pair_f7b1, pair_fc44};
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

pub unsafe fn __try_key_extraction_impl_2db7(
    p1: __priority_tag_1,
    __with_key: __tree_28bb___emplace_unique_495c_Lambda_1078,
    p3: __tree_28bb___emplace_unique_495c_Lambda_1090,
    __arg1: *mut *mut WrapperTypeInfo,
    __arg2: *mut Global_ObjectTemplate,
) -> pair_bfea {
    __tree_28bb___emplace_unique_495c_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_4d25(
    p1: __priority_tag_1,
    __with_key: __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078,
    p3: __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090,
    __arg1: *const string,
    __arg2: *mut ComputeStats_CounterStat,
) -> pair_4edf {
    __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_0be7(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    p3: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090,
    __arg1: *const string,
    __arg2: *const string,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_b585(
    p1: __priority_tag_1,
    __with_key: __tree_2d39___emplace_unique_string_string_Lambda_1078,
    p3: __tree_2d39___emplace_unique_string_string_Lambda_1090,
    __arg1: *mut string,
    __arg2: *mut string,
) -> pair_4f21 {
    __tree_2d39___emplace_unique_string_string_Lambda_1078::call(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_i32_8ac7(
    p1: __priority_tag_1,
    __with_key: __tree_e2ee___emplace_unique_4e4b_Lambda_1078,
    p3: __tree_e2ee___emplace_unique_4e4b_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_i32_ref_7cb02,
    __tuple2: *mut tuple,
) -> pair_fc44 {
    __tree_e2ee___emplace_unique_4e4b_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_f53d(
    p1: __priority_tag_1,
    __with_key: __tree_4626___emplace_unique_149b_Lambda_1078,
    p3: __tree_4626___emplace_unique_149b_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_4edf {
    __tree_4626___emplace_unique_149b_Lambda_1078::call(
        &raw const __with_key,
        __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_e02f(
    p1: __priority_tag_1,
    __with_key: __tree_b5b3___emplace_unique_d396_Lambda_1078,
    p3: __tree_b5b3___emplace_unique_d396_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_string_ref_3e9f0,
    __tuple2: *mut tuple,
) -> pair_f7b1 {
    __tree_b5b3___emplace_unique_d396_Lambda_1078::call(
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
pub unsafe fn __try_key_extraction_cfd3(
    __with_key: __tree_28bb___emplace_unique_495c_Lambda_1078,
    __without_key: __tree_28bb___emplace_unique_495c_Lambda_1090,
    __args: *mut *mut WrapperTypeInfo,
    __args_4: *mut Global_ObjectTemplate,
) -> pair_bfea {
    __try_key_extraction_impl_2db7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_i32_Lambda_e418(
    __with_key: __tree_e2ee___emplace_unique_4e4b_Lambda_1078,
    __without_key: __tree_e2ee___emplace_unique_4e4b_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_i32_ref_7cb02,
    __args_5: *mut tuple,
) -> pair_fc44 {
    __try_key_extraction_impl_i32_8ac7(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_c709(
    __with_key: __tree_4626___emplace_unique_149b_Lambda_1078,
    __without_key: __tree_4626___emplace_unique_149b_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_4edf {
    __try_key_extraction_impl_string_f53d(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_fce6(
    __with_key: __tree_b5b3___emplace_unique_d396_Lambda_1078,
    __without_key: __tree_b5b3___emplace_unique_d396_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_string_ref_3e9f0,
    __args_5: *mut tuple,
) -> pair_f7b1 {
    __try_key_extraction_impl_string_e02f(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_9672(
    __with_key: __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078,
    __without_key: __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090,
    __args: *const string,
    __args_4: *mut ComputeStats_CounterStat,
) -> pair_4edf {
    __try_key_extraction_impl_string_4d25(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_eb4d(
    __with_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090,
    __args: *const string,
    __args_4: *const string,
) -> pair_4f21 {
    __try_key_extraction_impl_string_0be7(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}

pub unsafe fn __try_key_extraction_string_Lambda_012d(
    __with_key: __tree_2d39___emplace_unique_string_string_Lambda_1078,
    __without_key: __tree_2d39___emplace_unique_string_string_Lambda_1090,
    __args: *mut string,
    __args_4: *mut string,
) -> pair_4f21 {
    __try_key_extraction_impl_string_b585(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_4)
}
