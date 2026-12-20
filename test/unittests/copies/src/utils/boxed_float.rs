// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/boxed-float.h

use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate_2;
use crate::lib::absl::strings::str_format::{FormatRawSink, FormatSink, format_format_raw_sink};
use crate::src::utils::boxed_float::Float32;

/// absl stringify support, enabling e.g. FuzzTest outputting Float32 values
/// instead of printing "unprintable value".
#[inline]
pub unsafe fn absl_stringify(sink: *mut FormatSink, f: Float32) {
    format_format_raw_sink::<0x9fe00, 655355, f32, u32>(
        FormatRawSink::new::<FormatSink>(sink),
        &FormatSpecTemplate_2::<0x9fe00, 655355>::new(c"%f (0x%08x)".as_ptr()),
        &Float32::get_scalar(&raw const f),
        &f.get_bits(),
    );
}
