// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/boxed-float.h

use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::str_format_internal_FormatSpecTemplate_9b98b;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::Format_f32_u32;

/// absl stringify support, enabling e.g. FuzzTest outputting Float32 values
/// instead of printing "unprintable value".
#[inline]
pub unsafe fn AbslStringify_FormatSink(sink: *mut FormatSink, f: Float32) {
    Format_f32_u32(
        FormatRawSink::new_FormatSink_void(sink),
        &str_format_internal_FormatSpecTemplate_9b98b::<0x9fe00, 655355>::new(c"%f (0x%08x)".as_ptr()),
        &Float32::get_scalar(&raw const f),
        &f.get_bits(),
    );
}
