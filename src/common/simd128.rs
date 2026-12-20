// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::array::array_i32_4;
use crate::lib::string::string;
use crate::src::copies::base::macros::{
    bit_cast_array_i32_4_array_u8_16, bit_cast_array_i8_16_array_u8_16, bit_cast_array_isize_2_array_u8_16,
    bit_cast_array_u8_16_array_i8_16,
};
use crate::src::copies::lib::array::{array_f32_4, array_i8_16, array_isize_2, array_u8_16, op_eq_u8_16};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::array::{array_f64_2, array_i16_8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_524288;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_Simd128;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::macros::{
    bit_cast_array_f32_4_array_u8_16, bit_cast_array_f64_2_array_u8_16, bit_cast_array_i16_8_array_u8_16,
    bit_cast_array_u8_16_array_f32_4, bit_cast_array_u8_16_array_i16_8, bit_cast_array_u8_16_array_i32_4,
};

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Simd128 {
    pub val_: array_u8_16,
}

impl Simd128 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { val_: array_u8_16 { __elems_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] } }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_f32_4(val: array_f32_4) -> Self {
        Self { val_: bit_cast_array_u8_16_array_f32_4(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_i32_4(val: array_i32_4) -> Self {
        Self { val_: bit_cast_array_u8_16_array_i32_4(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_i16_8(val: array_i16_8) -> Self {
        Self { val_: bit_cast_array_u8_16_array_i16_8(&raw const val) }
    }

    #[inline]
    pub unsafe fn new_array_i8_16(val: array_i8_16) -> Self {
        Self { val_: bit_cast_array_u8_16_array_i8_16(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f32x4(this: *const Self) -> array_f32_4 {
        bit_cast_array_f32_4_array_u8_16(&raw const (*this).val_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f64x2(this: *const Self) -> array_f64_2 {
        bit_cast_array_f64_2_array_u8_16(&raw const (*this).val_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i16x8(this: *const Self) -> array_i16_8 {
        bit_cast_array_i16_8_array_u8_16(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i32x4(this: *const Self) -> array_i32_4 {
        bit_cast_array_i32_4_array_u8_16(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i64x2(this: *const Self) -> array_isize_2 {
        bit_cast_array_isize_2_array_u8_16(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i8x16(this: *const Self) -> array_i8_16 {
        bit_cast_array_i8_16_array_u8_16(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, p1: *const Self) -> bool {
        op_eq_u8_16(&raw const (*this).val_, &raw const (*p1).val_)
    }

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> *const u8 { array_u8_16::data_const(&raw const (*this).val_) }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_shl(os: *mut ostream, simd: *const Simd128) -> *mut ostream {
    let mut t_2 = rt::room!(FormatSpecTemplate_524288);
    rt::temp!(t_1, string);
    StrFormat_Simd128(
        t_1.p(),
        {
            t_2 = FormatSpecTemplate_524288::new(c"%v".as_ptr());
            &raw const t_2
        },
        simd,
    );
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}
