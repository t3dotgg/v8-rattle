//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::experimental::redline::copies::lib::map::{
    __map_value_compare_string_3c3c, __map_value_compare_string_3eb0, __map_value_compare_string_43ab,
    __map_value_compare_string_514d, __map_value_compare_string_5ac0, __map_value_compare_string_acd6,
    __map_value_compare_string_c344, __map_value_compare_string_eea0, __map_value_compare_string_f310,
    __map_value_compare_string_fbc7, __map_value_compare_string_view_a81d, __map_value_compare_string_view_de5c,
    __map_value_compare_usize_521d, __map_value_compare_usize_e81b, __map_value_compare_usize_ea94,
    __map_value_compare_usize_f128,
};
use crate::lib::__functional::operations::less;
use crate::lib::map::__map_value_compare_string_d2b3;

pub unsafe fn __as_transparent_string_fee6(
    __comp: *mut __map_value_compare_string_d2b3,
) -> *mut __map_value_compare_string_d2b3 {
    __comp
}

pub unsafe fn __as_transparent_string_less_0(__comp: *mut less) -> *mut less { __comp }

pub unsafe fn __as_transparent_string_fdaf(p1: __map_value_compare_string_3c3c) -> __map_value_compare_string_514d {
    __map_value_compare_string_514d::new()
}

pub unsafe fn __as_transparent_string_a7bb(p1: __map_value_compare_string_3eb0) -> __map_value_compare_string_acd6 {
    __map_value_compare_string_acd6::new()
}

pub unsafe fn __as_transparent_string_08dd(p1: __map_value_compare_string_f310) -> __map_value_compare_string_43ab {
    __map_value_compare_string_43ab::new()
}

pub unsafe fn __as_transparent_string_3afe(p1: __map_value_compare_string_eea0) -> __map_value_compare_string_5ac0 {
    __map_value_compare_string_5ac0::new()
}

pub unsafe fn __as_transparent_string_1365(p1: __map_value_compare_string_fbc7) -> __map_value_compare_string_c344 {
    __map_value_compare_string_c344::new()
}

pub unsafe fn __as_transparent_string_view_f84d(
    p1: __map_value_compare_string_view_a81d,
) -> __map_value_compare_string_view_de5c {
    __map_value_compare_string_view_de5c::new()
}

pub unsafe fn __as_transparent_usize_da84(p1: __map_value_compare_usize_f128) -> __map_value_compare_usize_ea94 {
    __map_value_compare_usize_ea94::new()
}

pub unsafe fn __as_transparent_usize_6959(p1: __map_value_compare_usize_e81b) -> __map_value_compare_usize_521d {
    __map_value_compare_usize_521d::new()
}
