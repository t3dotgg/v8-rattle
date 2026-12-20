// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_cast.h

use crate::lib::array::array_i32_4;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    FlagValueAndInitBit_TimeBudgetType, FlagValueAndInitBit_bool, FlagValueAndInitBit_optional_bool,
};
use crate::src::copies::lib::array::{array_f32_4, array_i8_16, array_isize_2, array_u16_8, array_u8_16};
use crate::test_::unittests::copies::lib::array::{array_f64_2, array_i16_8, array_u32_4};

#[inline]
pub unsafe fn bit_cast_FlagValueAndInitBit_bool_isize(__from: *const isize) -> FlagValueAndInitBit_bool {
    rt::bit_cast(*__from)
}

#[inline]
pub unsafe fn bit_cast_68ea(__from: *const isize) -> FlagValueAndInitBit_TimeBudgetType { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_3d99(__from: *const isize) -> FlagValueAndInitBit_optional_bool { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_f64_u64(__from: *const u64) -> f64 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_f64_2_array_u8_16(__from: *const array_u8_16) -> array_f64_2 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_f32_4_array_u8_16(__from: *const array_u8_16) -> array_f32_4 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i16_8_array_u8_16(__from: *const array_u8_16) -> array_i16_8 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_f32_4(__from: *const array_f32_4) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_i32_4(__from: *const array_i32_4) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_isize_2(__from: *const array_isize_2) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_i16_8(__from: *const array_i16_8) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_i8_16(__from: *const array_i8_16) -> array_i8_16 { *__from }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_u32_4(__from: *const array_u32_4) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_i8_16_array_u16_8(__from: *const array_u16_8) -> array_i8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_u8_16_array_f32_4(__from: *const array_f32_4) -> array_u8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_u8_16_array_i32_4(__from: *const array_i32_4) -> array_u8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_array_u8_16_array_i16_8(__from: *const array_i16_8) -> array_u8_16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u64_i64(__from: *const i64) -> u64 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_u16_i16(__from: *const i16) -> u16 { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_void_ptr_FastTypeIdType(__from: *const FastTypeIdType) -> *mut rt::c_void {
    rt::bit_cast(*__from)
}
