// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::lib::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::lib::array::array;
use crate::src::common::simd128::Simd128;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate654848;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_f64;

/// absl stringify support, enabling e.g. FuzzTest outputting Simd128 values
/// instead of printing "unprintable value".
#[inline]
pub unsafe fn absl_stringify(sink: *mut FormatSink, value: Simd128) {
    let mut f64x2 = Simd128::to_f64x2(&raw const value);
    let mut f32x4 = Simd128::to_f32x4(&raw const value);
    let mut i64x2 = Simd128::to_i64x2(&raw const value);
    let mut i32x4 = Simd128::to_i32x4(&raw const value);
    let mut i16x8 = Simd128::to_i16x8(&raw const value);
    let mut i8x16 = Simd128::to_i8x16(&raw const value);
    // f64x2
    // f32x4
    // i64x2
    // i32x4
    // i16x8
    // i8x16
    format_f64(FormatRawSink::new::<FormatSink>(sink), &FormatSpecTemplate654848::new(c"Simd128 {\n  f64x2: %g, %g\n  f32x4: %g, %g, %g, %g\n  i64x2: %d (0x%016x), %d (0x%016x)\n  i32x4: %d (0x%08x), %d (0x%08x), %d (0x%08x), %d (0x%08x)\n  i16x8: %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x)\n  i8x16: %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x)\n}".as_ptr()), array::<f64, 2>::index_mut(&raw mut f64x2, 0), array::<f64, 2>::index_mut(&raw mut f64x2, 1), array::<f32, 4>::index_mut(&raw mut f32x4, 0), array::<f32, 4>::index_mut(&raw mut f32x4, 1), array::<f32, 4>::index_mut(&raw mut f32x4, 2), array::<f32, 4>::index_mut(&raw mut f32x4, 3), array::<isize, 2>::index_mut(&raw mut i64x2, 0), array::<isize, 2>::index_mut(&raw mut i64x2, 0), array::<isize, 2>::index_mut(&raw mut i64x2, 1), array::<isize, 2>::index_mut(&raw mut i64x2, 1), array::<i32, 4>::index_mut(&raw mut i32x4, 0), array::<i32, 4>::index_mut(&raw mut i32x4, 0), array::<i32, 4>::index_mut(&raw mut i32x4, 1), array::<i32, 4>::index_mut(&raw mut i32x4, 1), array::<i32, 4>::index_mut(&raw mut i32x4, 2), array::<i32, 4>::index_mut(&raw mut i32x4, 2), array::<i32, 4>::index_mut(&raw mut i32x4, 3), array::<i32, 4>::index_mut(&raw mut i32x4, 3), array::<i16, 8>::index_mut(&raw mut i16x8, 0), array::<i16, 8>::index_mut(&raw mut i16x8, 0), array::<i16, 8>::index_mut(&raw mut i16x8, 1), array::<i16, 8>::index_mut(&raw mut i16x8, 1), array::<i16, 8>::index_mut(&raw mut i16x8, 2), array::<i16, 8>::index_mut(&raw mut i16x8, 2), array::<i16, 8>::index_mut(&raw mut i16x8, 3), array::<i16, 8>::index_mut(&raw mut i16x8, 3), array::<i16, 8>::index_mut(&raw mut i16x8, 4), array::<i16, 8>::index_mut(&raw mut i16x8, 4), array::<i16, 8>::index_mut(&raw mut i16x8, 5), array::<i16, 8>::index_mut(&raw mut i16x8, 5), array::<i16, 8>::index_mut(&raw mut i16x8, 6), array::<i16, 8>::index_mut(&raw mut i16x8, 6), array::<i16, 8>::index_mut(&raw mut i16x8, 7), array::<i16, 8>::index_mut(&raw mut i16x8, 7), array::<i8, 16>::index_mut(&raw mut i8x16, 0), array::<i8, 16>::index_mut(&raw mut i8x16, 0), array::<i8, 16>::index_mut(&raw mut i8x16, 1), array::<i8, 16>::index_mut(&raw mut i8x16, 1), array::<i8, 16>::index_mut(&raw mut i8x16, 2), array::<i8, 16>::index_mut(&raw mut i8x16, 2), array::<i8, 16>::index_mut(&raw mut i8x16, 3), array::<i8, 16>::index_mut(&raw mut i8x16, 3), array::<i8, 16>::index_mut(&raw mut i8x16, 4), array::<i8, 16>::index_mut(&raw mut i8x16, 4), array::<i8, 16>::index_mut(&raw mut i8x16, 5), array::<i8, 16>::index_mut(&raw mut i8x16, 5), array::<i8, 16>::index_mut(&raw mut i8x16, 6), array::<i8, 16>::index_mut(&raw mut i8x16, 6), array::<i8, 16>::index_mut(&raw mut i8x16, 7), array::<i8, 16>::index_mut(&raw mut i8x16, 7), array::<i8, 16>::index_mut(&raw mut i8x16, 8), array::<i8, 16>::index_mut(&raw mut i8x16, 8), array::<i8, 16>::index_mut(&raw mut i8x16, 9), array::<i8, 16>::index_mut(&raw mut i8x16, 9), array::<i8, 16>::index_mut(&raw mut i8x16, 10), array::<i8, 16>::index_mut(&raw mut i8x16, 10), array::<i8, 16>::index_mut(&raw mut i8x16, 11), array::<i8, 16>::index_mut(&raw mut i8x16, 11), array::<i8, 16>::index_mut(&raw mut i8x16, 12), array::<i8, 16>::index_mut(&raw mut i8x16, 12), array::<i8, 16>::index_mut(&raw mut i8x16, 13), array::<i8, 16>::index_mut(&raw mut i8x16, 13), array::<i8, 16>::index_mut(&raw mut i8x16, 14), array::<i8, 16>::index_mut(&raw mut i8x16, 14), array::<i8, 16>::index_mut(&raw mut i8x16, 15), array::<i8, 16>::index_mut(&raw mut i8x16, 15));
}
