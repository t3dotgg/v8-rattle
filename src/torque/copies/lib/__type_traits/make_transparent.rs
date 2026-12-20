//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::lib::__functional::operations::{less, less_string};
use crate::lib::map::{
    __map_value_compare_string_2888, __map_value_compare_string_5332, __map_value_compare_string_a718,
    __map_value_compare_string_d2b3,
};
use crate::src::torque::copies::lib::__functional::operations::{
    less_CppInclude, less_SourceId, less_const_Item_ptr, less_pair_TorqueMacro_ptr_SourceId,
};
use crate::src::torque::copies::lib::map::{
    __map_value_compare_060f, __map_value_compare_4726, __map_value_compare_73dc, __map_value_compare_9683,
    __map_value_compare_9c07, __map_value_compare_SourceId_11ea, __map_value_compare_SourceId_2240,
    __map_value_compare_SourceId_621f, __map_value_compare_SourceId_7336, __map_value_compare_SourceId_89a7,
    __map_value_compare_SourceId_9b0e, __map_value_compare_SourceId_a540, __map_value_compare_SourceId_c94c,
    __map_value_compare_SourceId_e507, __map_value_compare_SourceId_ec9d,
    __map_value_compare_fn_pair_const_fn_Symbol_less, __map_value_compare_fn_pair_const_fn_Symbol_less_fn,
    __map_value_compare_string_00d1, __map_value_compare_string_05f4, __map_value_compare_string_1cdc,
    __map_value_compare_string_23c1, __map_value_compare_string_2702, __map_value_compare_string_2995,
    __map_value_compare_string_29c7, __map_value_compare_string_344c, __map_value_compare_string_498f,
    __map_value_compare_string_5280, __map_value_compare_string_538b, __map_value_compare_string_5588,
    __map_value_compare_string_6aaa, __map_value_compare_string_761a, __map_value_compare_string_8353,
    __map_value_compare_string_8db9, __map_value_compare_string_8ea6, __map_value_compare_string_8eef,
    __map_value_compare_string_9c77, __map_value_compare_string_b011, __map_value_compare_string_b321,
    __map_value_compare_string_b5f7, __map_value_compare_string_cc81, __map_value_compare_string_e320,
    __map_value_compare_string_ece2, __map_value_compare_string_fdd5,
};
use crate::src::torque::types::TypeLess;

pub unsafe fn __as_transparent_const_Type_ptr_TypeLess_0(__comp: *mut TypeLess) -> *mut TypeLess { __comp }

pub unsafe fn __as_transparent_8688(__comp: *mut __map_value_compare_4726) -> *mut __map_value_compare_4726 { __comp }

pub unsafe fn __as_transparent_fn_d6e7(
    p1: __map_value_compare_fn_pair_const_fn_Symbol_less_fn,
) -> __map_value_compare_fn_pair_const_fn_Symbol_less {
    __map_value_compare_fn_pair_const_fn_Symbol_less::new()
}

pub unsafe fn __as_transparent_c9bf(p1: __map_value_compare_060f) -> __map_value_compare_9c07 {
    __map_value_compare_9c07::new()
}

pub unsafe fn __as_transparent_const_Item_ptr_bde2(p1: less_const_Item_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_9c97(p1: less_pair_TorqueMacro_ptr_SourceId) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_string_96a3(p1: __map_value_compare_string_b5f7) -> __map_value_compare_string_cc81 {
    __map_value_compare_string_cc81::new()
}

pub unsafe fn __as_transparent_string_09fd(p1: __map_value_compare_string_538b) -> __map_value_compare_string_6aaa {
    __map_value_compare_string_6aaa::new()
}

pub unsafe fn __as_transparent_string_2b69(p1: __map_value_compare_string_29c7) -> __map_value_compare_string_761a {
    __map_value_compare_string_761a::new()
}

pub unsafe fn __as_transparent_string_8f00(p1: __map_value_compare_string_8eef) -> __map_value_compare_string_23c1 {
    __map_value_compare_string_23c1::new()
}

pub unsafe fn __as_transparent_string_69fb(p1: __map_value_compare_string_fdd5) -> __map_value_compare_string_2995 {
    __map_value_compare_string_2995::new()
}

pub unsafe fn __as_transparent_string_33f3(p1: __map_value_compare_string_a718) -> __map_value_compare_string_d2b3 {
    __map_value_compare_string_d2b3::__Cr_new_f6c7d()
}

pub unsafe fn __as_transparent_string_aaab(p1: __map_value_compare_string_00d1) -> __map_value_compare_string_5588 {
    __map_value_compare_string_5588::new()
}

pub unsafe fn __as_transparent_string_a409(p1: __map_value_compare_string_5332) -> __map_value_compare_string_2888 {
    __map_value_compare_string_2888::__Cr_new_6db0c()
}

pub unsafe fn __as_transparent_string_ca28(p1: __map_value_compare_string_344c) -> __map_value_compare_string_498f {
    __map_value_compare_string_498f::new()
}

pub unsafe fn __as_transparent_string_55d2(p1: __map_value_compare_string_8ea6) -> __map_value_compare_string_9c77 {
    __map_value_compare_string_9c77::new()
}

pub unsafe fn __as_transparent_string_cf93(p1: __map_value_compare_string_8353) -> __map_value_compare_string_b321 {
    __map_value_compare_string_b321::new()
}

pub unsafe fn __as_transparent_string_c394(p1: __map_value_compare_string_e320) -> __map_value_compare_string_05f4 {
    __map_value_compare_string_05f4::new()
}

pub unsafe fn __as_transparent_string_7320(p1: __map_value_compare_string_8db9) -> __map_value_compare_string_1cdc {
    __map_value_compare_string_1cdc::new()
}

pub unsafe fn __as_transparent_string_d9b5(p1: __map_value_compare_string_2702) -> __map_value_compare_string_b011 {
    __map_value_compare_string_b011::new()
}

pub unsafe fn __as_transparent_string_cf54(p1: __map_value_compare_string_ece2) -> __map_value_compare_string_5280 {
    __map_value_compare_string_5280::__Cr_new_672dd()
}

pub unsafe fn __as_transparent_string_less_string_0(p1: less_string) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_CppInclude_less_CppInclude_0(p1: less_CppInclude) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_ed58(p1: __map_value_compare_73dc) -> __map_value_compare_9683 {
    __map_value_compare_9683::new()
}

pub unsafe fn __as_transparent_SourceId_255f(
    p1: __map_value_compare_SourceId_c94c,
) -> __map_value_compare_SourceId_621f {
    __map_value_compare_SourceId_621f::new()
}

pub unsafe fn __as_transparent_SourceId_791f(
    p1: __map_value_compare_SourceId_a540,
) -> __map_value_compare_SourceId_11ea {
    __map_value_compare_SourceId_11ea::new()
}

pub unsafe fn __as_transparent_SourceId_e545(
    p1: __map_value_compare_SourceId_7336,
) -> __map_value_compare_SourceId_e507 {
    __map_value_compare_SourceId_e507::new()
}

pub unsafe fn __as_transparent_SourceId_850f(
    p1: __map_value_compare_SourceId_ec9d,
) -> __map_value_compare_SourceId_2240 {
    __map_value_compare_SourceId_2240::new()
}

pub unsafe fn __as_transparent_SourceId_4be6(
    p1: __map_value_compare_SourceId_9b0e,
) -> __map_value_compare_SourceId_89a7 {
    __map_value_compare_SourceId_89a7::new()
}

pub unsafe fn __as_transparent_SourceId_less_SourceId_0(p1: less_SourceId) -> less { rt::zeroed!(less) }
