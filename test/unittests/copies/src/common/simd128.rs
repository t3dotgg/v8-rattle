// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/simd128.h

use crate::lib::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::src::common::simd128::Simd128;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate654848;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_f64;
use rt::{Place as _, Ptr, Text as _};

/// absl stringify support, enabling e.g. FuzzTest outputting Simd128 values
/// instead of printing "unprintable value".
#[inline]
pub unsafe fn absl_stringify(sink: Ptr<FormatSink>, value: Simd128) {
    let f64x2 = value.to_f64x2();
    let f32x4 = value.to_f32x4();
    let i64x2 = value.to_i64x2();
    let i32x4 = value.to_i32x4();
    let i16x8 = value.to_i16x8();
    let i8x16 = value.to_i8x16();
    // f64x2
    // f32x4
    // i64x2
    // i32x4
    // i16x8
    // i8x16
    format_f64(FormatRawSink::new(sink), Ptr::to(&mut FormatSpecTemplate654848::new(c"Simd128 {\n  f64x2: %g, %g\n  f32x4: %g, %g, %g, %g\n  i64x2: %d (0x%016x), %d (0x%016x)\n  i32x4: %d (0x%08x), %d (0x%08x), %d (0x%08x), %d (0x%08x)\n  i16x8: %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x), %d (0x%04x)\n  i8x16: %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x), %d (0x%02x)\n}".p())), f64x2.index_mut(0), f64x2.index_mut(1), f32x4.index_mut(0), f32x4.index_mut(1), f32x4.index_mut(2), f32x4.index_mut(3), i64x2.index_mut(0), i64x2.index_mut(0), i64x2.index_mut(1), i64x2.index_mut(1), i32x4.index_mut(0), i32x4.index_mut(0), i32x4.index_mut(1), i32x4.index_mut(1), i32x4.index_mut(2), i32x4.index_mut(2), i32x4.index_mut(3), i32x4.index_mut(3), i16x8.index_mut(0), i16x8.index_mut(0), i16x8.index_mut(1), i16x8.index_mut(1), i16x8.index_mut(2), i16x8.index_mut(2), i16x8.index_mut(3), i16x8.index_mut(3), i16x8.index_mut(4), i16x8.index_mut(4), i16x8.index_mut(5), i16x8.index_mut(5), i16x8.index_mut(6), i16x8.index_mut(6), i16x8.index_mut(7), i16x8.index_mut(7), i8x16.index_mut(0), i8x16.index_mut(0), i8x16.index_mut(1), i8x16.index_mut(1), i8x16.index_mut(2), i8x16.index_mut(2), i8x16.index_mut(3), i8x16.index_mut(3), i8x16.index_mut(4), i8x16.index_mut(4), i8x16.index_mut(5), i8x16.index_mut(5), i8x16.index_mut(6), i8x16.index_mut(6), i8x16.index_mut(7), i8x16.index_mut(7), i8x16.index_mut(8), i8x16.index_mut(8), i8x16.index_mut(9), i8x16.index_mut(9), i8x16.index_mut(10), i8x16.index_mut(10), i8x16.index_mut(11), i8x16.index_mut(11), i8x16.index_mut(12), i8x16.index_mut(12), i8x16.index_mut(13), i8x16.index_mut(13), i8x16.index_mut(14), i8x16.index_mut(14), i8x16.index_mut(15), i8x16.index_mut(15));
}
