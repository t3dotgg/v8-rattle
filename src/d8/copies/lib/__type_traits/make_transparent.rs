//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::lib::__functional::operations::less;
use crate::src::d8::copies::lib::__functional::operations::less_shared_ptr_Worker;
use crate::src::d8::copies::lib::map::{
    __map_value_compare_7fdd, __map_value_compare_9f9d, __map_value_compare_Isolate_ptr_55e8,
    __map_value_compare_Isolate_ptr_771d, __map_value_compare_af3b, __map_value_compare_b414, __map_value_compare_ce66,
    __map_value_compare_dab2, __map_value_compare_ed91, __map_value_compare_f7b6, __map_value_compare_string_b7af,
    __map_value_compare_string_f743,
};

pub unsafe fn __as_transparent_f7df(p1: __map_value_compare_9f9d) -> __map_value_compare_af3b {
    __map_value_compare_af3b::new()
}

pub unsafe fn __as_transparent_3b35(p1: __map_value_compare_b414) -> __map_value_compare_ed91 {
    __map_value_compare_ed91::new()
}

pub unsafe fn __as_transparent_e7a2(p1: __map_value_compare_f7b6) -> __map_value_compare_7fdd {
    __map_value_compare_7fdd::new()
}

pub unsafe fn __as_transparent_c9a9(p1: __map_value_compare_dab2) -> __map_value_compare_ce66 {
    __map_value_compare_ce66::new()
}

pub unsafe fn __as_transparent_0eea(p1: less_shared_ptr_Worker) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_string_4f56(p1: __map_value_compare_string_b7af) -> __map_value_compare_string_f743 {
    __map_value_compare_string_f743::new()
}

pub unsafe fn __as_transparent_Isolate_ptr_1e2b(
    p1: __map_value_compare_Isolate_ptr_55e8,
) -> __map_value_compare_Isolate_ptr_771d {
    __map_value_compare_Isolate_ptr_771d::new()
}
