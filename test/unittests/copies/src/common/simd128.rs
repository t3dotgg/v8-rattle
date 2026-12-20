// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::lib::array::array_i32_4;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::array::{array_f32_4, array_i8_16, array_isize_2};
use crate::test_::unittests::copies::lib::array::{array_f64_2, array_i16_8};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_654848_654848_7df9;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::Format_f64_f64_f32_f32_9a24;

// absl stringify support, enabling e.g. FuzzTest outputting Simd128 values
// instead of printing "unprintable value".
#[inline]
pub unsafe fn AbslStringify_FormatSink(sink: *mut FormatSink, value: Simd128) {
    let mut f64x2 = Simd128::to_f64x2(&raw const value);
    let mut f32x4 = Simd128::to_f32x4(&raw const value);
    let mut i64x2 = Simd128::to_i64x2(&raw const value);
    let mut i32x4 = Simd128::to_i32x4(&raw const value);
    let mut i16x8 = Simd128::to_i16x8(&raw const value);
    let mut i8x16 = Simd128::to_i8x16(&raw const value);
    Format_f64_f64_f32_f32_9a24(FormatRawSink::new_FormatSink_void(sink), &FormatSpecTemplate_654848_654848_7df9::new(c"Simd128 {\n  f64x2: %g, %g\n  f32x4: %g, %g, %g, %g\n  i64x2: %d (0x%016x), %d (0x%016x)\n  i32x4: %d (0x%08x), %d (0x%08x), %d (0x%08x), %d (0x%08x)\n  i16x8: %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x)\n  i8x16: %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x)\n}".as_ptr()), array_f64_2::op_index(&raw mut f64x2, 0), array_f64_2::op_index(&raw mut f64x2, 1), array_f32_4::op_index(&raw mut f32x4, 0), array_f32_4::op_index(&raw mut f32x4, 1), array_f32_4::op_index(&raw mut f32x4, 2), array_f32_4::op_index(&raw mut f32x4, 3), array_isize_2::op_index(&raw mut i64x2, 0), array_isize_2::op_index(&raw mut i64x2, 0), array_isize_2::op_index(&raw mut i64x2, 1), array_isize_2::op_index(&raw mut i64x2, 1), array_i32_4::op_index(&raw mut i32x4, 0), array_i32_4::op_index(&raw mut i32x4, 0), array_i32_4::op_index(&raw mut i32x4, 1), array_i32_4::op_index(&raw mut i32x4, 1), array_i32_4::op_index(&raw mut i32x4, 2), array_i32_4::op_index(&raw mut i32x4, 2), array_i32_4::op_index(&raw mut i32x4, 3), array_i32_4::op_index(&raw mut i32x4, 3), array_i16_8::op_index(&raw mut i16x8, 0), array_i16_8::op_index(&raw mut i16x8, 0), array_i16_8::op_index(&raw mut i16x8, 1), array_i16_8::op_index(&raw mut i16x8, 1), array_i16_8::op_index(&raw mut i16x8, 2), array_i16_8::op_index(&raw mut i16x8, 2), array_i16_8::op_index(&raw mut i16x8, 3), array_i16_8::op_index(&raw mut i16x8, 3), array_i16_8::op_index(&raw mut i16x8, 4), array_i16_8::op_index(&raw mut i16x8, 4), array_i16_8::op_index(&raw mut i16x8, 5), array_i16_8::op_index(&raw mut i16x8, 5), array_i16_8::op_index(&raw mut i16x8, 6), array_i16_8::op_index(&raw mut i16x8, 6), array_i16_8::op_index(&raw mut i16x8, 7), array_i16_8::op_index(&raw mut i16x8, 7), array_i8_16::op_index(&raw mut i8x16, 0), array_i8_16::op_index(&raw mut i8x16, 0), array_i8_16::op_index(&raw mut i8x16, 1), array_i8_16::op_index(&raw mut i8x16, 1), array_i8_16::op_index(&raw mut i8x16, 2), array_i8_16::op_index(&raw mut i8x16, 2), array_i8_16::op_index(&raw mut i8x16, 3), array_i8_16::op_index(&raw mut i8x16, 3), array_i8_16::op_index(&raw mut i8x16, 4), array_i8_16::op_index(&raw mut i8x16, 4), array_i8_16::op_index(&raw mut i8x16, 5), array_i8_16::op_index(&raw mut i8x16, 5), array_i8_16::op_index(&raw mut i8x16, 6), array_i8_16::op_index(&raw mut i8x16, 6), array_i8_16::op_index(&raw mut i8x16, 7), array_i8_16::op_index(&raw mut i8x16, 7), array_i8_16::op_index(&raw mut i8x16, 8), array_i8_16::op_index(&raw mut i8x16, 8), array_i8_16::op_index(&raw mut i8x16, 9), array_i8_16::op_index(&raw mut i8x16, 9), array_i8_16::op_index(&raw mut i8x16, 10), array_i8_16::op_index(&raw mut i8x16, 10), array_i8_16::op_index(&raw mut i8x16, 11), array_i8_16::op_index(&raw mut i8x16, 11), array_i8_16::op_index(&raw mut i8x16, 12), array_i8_16::op_index(&raw mut i8x16, 12), array_i8_16::op_index(&raw mut i8x16, 13), array_i8_16::op_index(&raw mut i8x16, 13), array_i8_16::op_index(&raw mut i8x16, 14), array_i8_16::op_index(&raw mut i8x16, 14), array_i8_16::op_index(&raw mut i8x16, 15), array_i8_16::op_index(&raw mut i8x16, 15));
}
