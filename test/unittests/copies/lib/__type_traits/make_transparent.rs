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
use crate::src::compiler::backend::instruction::CompareOperandModuloType;
use crate::src::copies::lib::__functional::operations::{less_Tagged_Smi, less_f64, less_isize, less_u8};
use crate::src::torque::copies::lib::map::{__map_value_compare_string_5280, __map_value_compare_string_ece2};
use crate::test_::unittests::copies::lib::__functional::operations::{
    less_BasePage_ptr, less_Node_ptr, less_NormalPage_ptr, less_const_CopyAssignable_ptr,
    less_const_MoveAssignable_ptr, less_const_NotAssignable_ptr, less_f32, less_i16, less_i64, less_i8, less_u16,
    less_u64,
};
use crate::test_::unittests::copies::lib::map::{
    __map_value_compare_031b, __map_value_compare_07af, __map_value_compare_1076, __map_value_compare_5c49,
    __map_value_compare_62c0, __map_value_compare_64dd, __map_value_compare_7acf, __map_value_compare_82ae,
    __map_value_compare_Key_pair_const_Key_Key_less, __map_value_compare_Key_pair_const_Key_Key_less_Key,
    __map_value_compare_ShuffleKey_4be5, __map_value_compare_ShuffleKey_cbe1, __map_value_compare_b2bd,
    __map_value_compare_i32_34e6, __map_value_compare_i32_6246, __map_value_compare_i32_a580,
    __map_value_compare_i32_ae81, __map_value_compare_i32_b421, __map_value_compare_i32_c31f,
    __map_value_compare_i32_dc6a, __map_value_compare_i32_f508, __map_value_compare_i32_pair_const_i32_Constant_less,
    __map_value_compare_i32_pair_const_i32_string_less, __map_value_compare_string_0b4d,
    __map_value_compare_string_0e1e, __map_value_compare_string_3fd5, __map_value_compare_string_515c,
    __map_value_compare_string_54a2, __map_value_compare_string_6397, __map_value_compare_string_91a7,
    __map_value_compare_string_9c54, __map_value_compare_string_a5b3, __map_value_compare_string_e9a3,
    __map_value_compare_string_f072, __map_value_compare_string_f113, __map_value_compare_string_f17d,
    __map_value_compare_string_fd27, __map_value_compare_usize_4429, __map_value_compare_usize_60a3,
    __map_value_compare_usize_9fd6, __map_value_compare_usize_pair_const_usize_bool_less,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
use crate::third_party::re2::src::re2::regexp::RuneRangeLess;

pub unsafe fn __as_transparent_RuneRange_RuneRangeLess_0(__comp: *mut RuneRangeLess) -> *mut RuneRangeLess { __comp }

pub unsafe fn __as_transparent_string_LengthThenLex_0(
    __comp: *mut Prefilter_LengthThenLex,
) -> *mut Prefilter_LengthThenLex {
    __comp
}

pub unsafe fn __as_transparent_5d57(__comp: *mut PositionTableEntryComparer) -> *mut PositionTableEntryComparer {
    __comp
}

pub unsafe fn __as_transparent_e924(__comp: *mut __map_value_compare_7acf) -> *mut __map_value_compare_7acf { __comp }

pub unsafe fn __as_transparent_799c(__comp: *mut CompareOperandModuloType) -> *mut CompareOperandModuloType { __comp }

pub unsafe fn __as_transparent_f990(p1: less_const_CopyAssignable_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_13b0(p1: less_const_MoveAssignable_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_c22e(p1: less_const_NotAssignable_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_BasePage_ptr_less_BasePage_ptr_0(p1: less_BasePage_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_f64_less_f64_0(p1: less_f64) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_f32_less_f32_0(p1: less_f32) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_i32_2ed3(
    p1: __map_value_compare_i32_ae81,
) -> __map_value_compare_i32_pair_const_i32_string_less {
    __map_value_compare_i32_pair_const_i32_string_less::new()
}

pub unsafe fn __as_transparent_i32_ac92(p1: __map_value_compare_i32_b421) -> __map_value_compare_i32_dc6a {
    __map_value_compare_i32_dc6a::new()
}

pub unsafe fn __as_transparent_i32_2623(p1: __map_value_compare_i32_6246) -> __map_value_compare_i32_34e6 {
    __map_value_compare_i32_34e6::new()
}

pub unsafe fn __as_transparent_i32_502a(
    p1: __map_value_compare_i32_a580,
) -> __map_value_compare_i32_pair_const_i32_Constant_less {
    __map_value_compare_i32_pair_const_i32_Constant_less::new()
}

pub unsafe fn __as_transparent_i32_3ba7(p1: __map_value_compare_i32_f508) -> __map_value_compare_i32_c31f {
    __map_value_compare_i32_c31f::new()
}

pub unsafe fn __as_transparent_i64_less_i64_0(p1: less_i64) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_isize_less_isize_0(p1: less_isize) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_i16_less_i16_0(p1: less_i16) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_i8_less_i8_0(p1: less_i8) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_string_1cf4(p1: __map_value_compare_string_f113) -> __map_value_compare_string_9c54 {
    __map_value_compare_string_9c54::new()
}

pub unsafe fn __as_transparent_string_ed42(p1: __map_value_compare_string_fd27) -> __map_value_compare_string_f072 {
    __map_value_compare_string_f072::new()
}

pub unsafe fn __as_transparent_string_e249(p1: __map_value_compare_string_f17d) -> __map_value_compare_string_0b4d {
    __map_value_compare_string_0b4d::new()
}

pub unsafe fn __as_transparent_string_8cd9(p1: __map_value_compare_string_6397) -> __map_value_compare_string_0e1e {
    __map_value_compare_string_0e1e::new()
}

pub unsafe fn __as_transparent_string_eafb(p1: __map_value_compare_string_3fd5) -> __map_value_compare_string_a5b3 {
    __map_value_compare_string_a5b3::new()
}

pub unsafe fn __as_transparent_string_b2a3(p1: __map_value_compare_string_515c) -> __map_value_compare_string_91a7 {
    __map_value_compare_string_91a7::new()
}

pub unsafe fn __as_transparent_string_c269(p1: __map_value_compare_string_ece2) -> __map_value_compare_string_5280 {
    __map_value_compare_string_5280::__Cr_new_70abc()
}

pub unsafe fn __as_transparent_string_8d4a(p1: __map_value_compare_string_54a2) -> __map_value_compare_string_e9a3 {
    __map_value_compare_string_e9a3::new()
}

pub unsafe fn __as_transparent_u8_less_u8_0(p1: less_u8) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_u64_less_u64_0(p1: less_u64) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_usize_35c9(
    p1: __map_value_compare_usize_60a3,
) -> __map_value_compare_usize_pair_const_usize_bool_less {
    __map_value_compare_usize_pair_const_usize_bool_less::new()
}

pub unsafe fn __as_transparent_usize_1b90(p1: __map_value_compare_usize_9fd6) -> __map_value_compare_usize_4429 {
    __map_value_compare_usize_4429::new()
}

pub unsafe fn __as_transparent_u16_less_u16_0(p1: less_u16) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_65cf(p1: __map_value_compare_07af) -> __map_value_compare_82ae {
    __map_value_compare_82ae::new()
}

pub unsafe fn __as_transparent_0133(p1: __map_value_compare_031b) -> __map_value_compare_b2bd {
    __map_value_compare_b2bd::new()
}

pub unsafe fn __as_transparent_335a(p1: __map_value_compare_64dd) -> __map_value_compare_62c0 {
    __map_value_compare_62c0::new()
}

pub unsafe fn __as_transparent_2e59(p1: __map_value_compare_1076) -> __map_value_compare_5c49 {
    __map_value_compare_5c49::new()
}

pub unsafe fn __as_transparent_NormalPage_ptr_bd2d(p1: less_NormalPage_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Tagged_Smi_less_Tagged_Smi_0(p1: less_Tagged_Smi) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Key_b5a3(
    p1: __map_value_compare_Key_pair_const_Key_Key_less_Key,
) -> __map_value_compare_Key_pair_const_Key_Key_less {
    __map_value_compare_Key_pair_const_Key_Key_less::new()
}

pub unsafe fn __as_transparent_Node_ptr_less_Node_ptr_0(p1: less_Node_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_ShuffleKey_aff0(
    p1: __map_value_compare_ShuffleKey_4be5,
) -> __map_value_compare_ShuffleKey_cbe1 {
    __map_value_compare_ShuffleKey_cbe1::new()
}
