//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::test_::cctest::copies::lib::map::{
    __map_value_compare_const_void_ptr_ea4b, __map_value_compare_const_void_ptr_ecd6, __map_value_compare_i32_4b36,
    __map_value_compare_i32_pair_const_i32_usize_less, __map_value_compare_string_407b,
    __map_value_compare_string_733e, __map_value_compare_string_7444, __map_value_compare_string_ed35,
};

pub unsafe fn __as_transparent_const_void_ptr_e660(
    p1: __map_value_compare_const_void_ptr_ecd6,
) -> __map_value_compare_const_void_ptr_ea4b {
    __map_value_compare_const_void_ptr_ea4b::new()
}

pub unsafe fn __as_transparent_i32_a555(
    p1: __map_value_compare_i32_4b36,
) -> __map_value_compare_i32_pair_const_i32_usize_less {
    __map_value_compare_i32_pair_const_i32_usize_less::new()
}

pub unsafe fn __as_transparent_string_598f(p1: __map_value_compare_string_ed35) -> __map_value_compare_string_733e {
    __map_value_compare_string_733e::new()
}

pub unsafe fn __as_transparent_string_06cc(p1: __map_value_compare_string_407b) -> __map_value_compare_string_7444 {
    __map_value_compare_string_7444::new()
}
