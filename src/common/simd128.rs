// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::array::{__Cr_array_b7f31, op_eq};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_19611;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_Simd128;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Simd128 {
    pub val_: __Cr_array_b7f31<u8, 16>,
}

impl Simd128 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { val_: __Cr_array_b7f31::<u8, 16> { __elems_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] } }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_f32_4(val: __Cr_array_b7f31<f32, 4>) -> Self {
        Self { val_: base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<f32, 4>, __Cr_array_b7f31<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_i32_4(val: __Cr_array_b7f31<i32, 4>) -> Self {
        Self { val_: base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<i32, 4>, __Cr_array_b7f31<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_array_i16_8(val: __Cr_array_b7f31<i16, 8>) -> Self {
        Self { val_: base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<i16, 8>, __Cr_array_b7f31<u8, 16>>(&raw const val) }
    }

    #[inline]
    pub unsafe fn new_array_i8_16(val: __Cr_array_b7f31<i8, 16>) -> Self {
        Self { val_: base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<i8, 16>, __Cr_array_b7f31<u8, 16>>(&raw const val) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f32x4(this: *const Self) -> __Cr_array_b7f31<f32, 4> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<f32, 4>>(&raw const (*this).val_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f64x2(this: *const Self) -> __Cr_array_b7f31<f64, 2> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<f64, 2>>(&raw const (*this).val_)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i16x8(this: *const Self) -> __Cr_array_b7f31<i16, 8> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<i16, 8>>(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i32x4(this: *const Self) -> __Cr_array_b7f31<i32, 4> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<i32, 4>>(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i64x2(this: *const Self) -> __Cr_array_b7f31<isize, 2> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<isize, 2>>(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn to_i8x16(this: *const Self) -> __Cr_array_b7f31<i8, 16> {
        base_bit_cast_T_144_2b5b3::<__Cr_array_b7f31<u8, 16>, __Cr_array_b7f31<i8, 16>>(&raw const (*this).val_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, p1: *const Self) -> bool {
        op_eq::<u8, 16>(&raw const (*this).val_, &raw const (*p1).val_)
    }

    #[inline]
    pub unsafe fn bytes(this: *const Self) -> *const u8 {
        __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*this).val_)
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_shl(os: *mut ostream, simd: *const Simd128) -> *mut ostream {
    let mut t_2 = rt::room!(str_format_internal_FormatSpecTemplate_19611<524288>);
    rt::temp!(t_1, basic_string<i8>);
    StrFormat_Simd128(
        t_1.p(),
        {
            t_2 = str_format_internal_FormatSpecTemplate_19611::<524288>::new(c"%v".as_ptr());
            &raw const t_2
        },
        simd,
    );
    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
}
