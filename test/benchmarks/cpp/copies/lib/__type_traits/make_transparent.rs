//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::test_::benchmarks::cpp::copies::lib::map::{
    __map_value_compare_2a9f, __map_value_compare_c509, __map_value_compare_i32_845e, __map_value_compare_i32_a547,
    __map_value_compare_string_7a42, __map_value_compare_string_8b5f, __map_value_compare_string_cf6a,
    __map_value_compare_string_f50e,
};

pub unsafe fn __as_transparent_30a6(p1: __map_value_compare_c509) -> __map_value_compare_2a9f {
    __map_value_compare_2a9f::new()
}

pub unsafe fn __as_transparent_i32_5e55(p1: __map_value_compare_i32_a547) -> __map_value_compare_i32_845e {
    __map_value_compare_i32_845e::new()
}

pub unsafe fn __as_transparent_string_0f8d(p1: __map_value_compare_string_cf6a) -> __map_value_compare_string_8b5f {
    __map_value_compare_string_8b5f::new()
}

pub unsafe fn __as_transparent_string_3c81(p1: __map_value_compare_string_7a42) -> __map_value_compare_string_f50e {
    __map_value_compare_string_f50e::new()
}
