// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::include::v8_maybe::New;
use crate::lib::array::{array, eq};
use crate::src::base::macros::bit_cast;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::str_format_with_arg;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::common::simd128::absl_stringify;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg::AbslStringifyWithValue;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::{FormatSink, format_conversion_char_set};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::{ostream, print_string};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Simd128 {
    pub val: array<u8, 16>,
}

impl Simd128 {
    #[inline]
    pub unsafe fn new() -> Self { Self { val: array::<u8, 16> { __elems: [0; 16] } } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val(val: array<f32, 4>) -> Self { Self { val: bit_cast(val.p()) } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val_i32(val: array<i32, 4>) -> Self { Self { val: bit_cast(val.p()) } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_val_i16(val: array<i16, 8>) -> Self { Self { val: bit_cast(val.p()) } }

    #[inline]
    pub unsafe fn with_val_i8(val: array<i8, 16>) -> Self { Self { val: bit_cast(val.p()) } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f32x4(&self) -> array<f32, 4> { bit_cast(self.val.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_f64x2(&self) -> array<f64, 2> { bit_cast(self.val.p()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i16x8(&self) -> array<i16, 8> { bit_cast(self.val.p()) }

    #[inline]
    pub unsafe fn to_i32x4(&self) -> array<i32, 4> { bit_cast(self.val.p()) }

    #[inline]
    pub unsafe fn to_i64x2(&self) -> array<isize, 2> { bit_cast(self.val.p()) }

    #[inline]
    pub unsafe fn to_i8x16(&self) -> array<i8, 16> { bit_cast(self.val.p()) }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.val.p(), other.val.p()) }

    #[inline]
    pub unsafe fn bytes(&self) -> Ptr<u8> { self.val.data() }
}

rt::forward!(Simd128 as New: new() -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<FormatSink> as AbslStringifyWithValue<Simd128>: absl_stringify(sink: Self, value: Simd128) = absl_stringify);

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn print_simd128(os: Ptr<ostream>, simd: Ptr<Simd128>) -> Ptr<ostream> {
    let mut t = FormatSpecTemplate::<{ format_conversion_char_set::V }>::new(c"%v".p());
    rt::object!(string, t_2 = str_format_with_arg::<Simd128, { format_conversion_char_set::V }>(t.p(), simd));
    print_string(os, t_2)
}
