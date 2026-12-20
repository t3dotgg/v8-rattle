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
use crate::test_::common::copies::lib::__functional::operations::less_UntypedFunctionMockerBase_ptr;
use crate::test_::common::copies::lib::map::{
    __map_value_compare_WasmOpcode_a474, __map_value_compare_WasmOpcode_aa1d, __map_value_compare_const_void_ptr_553e,
    __map_value_compare_const_void_ptr_8750, __map_value_compare_i32_1221, __map_value_compare_i32_16a8,
    __map_value_compare_i32_5f8b, __map_value_compare_i32_aee4, __map_value_compare_i32_pair_const_i32_u32_less,
    __map_value_compare_i32_pair_const_i32_u32_less_i32, __map_value_compare_string_acc3,
    __map_value_compare_string_f468, __map_value_compare_vector_u16_9a0b, __map_value_compare_vector_u16_d080,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation_Less;

pub unsafe fn __as_transparent_Expectation_Less_0(__comp: *mut Expectation_Less) -> *mut Expectation_Less { __comp }

pub unsafe fn __as_transparent_const_void_ptr_3dec(
    p1: __map_value_compare_const_void_ptr_553e,
) -> __map_value_compare_const_void_ptr_8750 {
    __map_value_compare_const_void_ptr_8750::new()
}

pub unsafe fn __as_transparent_i32_96f6(p1: __map_value_compare_i32_1221) -> __map_value_compare_i32_16a8 {
    __map_value_compare_i32_16a8::new()
}

pub unsafe fn __as_transparent_i32_28eb(p1: __map_value_compare_i32_aee4) -> __map_value_compare_i32_5f8b {
    __map_value_compare_i32_5f8b::new()
}

pub unsafe fn __as_transparent_i32_5aac(
    p1: __map_value_compare_i32_pair_const_i32_u32_less_i32,
) -> __map_value_compare_i32_pair_const_i32_u32_less {
    __map_value_compare_i32_pair_const_i32_u32_less::new()
}

pub unsafe fn __as_transparent_string_9121(p1: __map_value_compare_string_f468) -> __map_value_compare_string_acc3 {
    __map_value_compare_string_acc3::new()
}

pub unsafe fn __as_transparent_vector_u16_1ab5(
    p1: __map_value_compare_vector_u16_9a0b,
) -> __map_value_compare_vector_u16_d080 {
    __map_value_compare_vector_u16_d080::new()
}

pub unsafe fn __as_transparent_28c2(p1: less_UntypedFunctionMockerBase_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_WasmOpcode_5b14(
    p1: __map_value_compare_WasmOpcode_aa1d,
) -> __map_value_compare_WasmOpcode_a474 {
    __map_value_compare_WasmOpcode_a474::new()
}
