// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/boxed-float.h

use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
use crate::lib::absl::strings::str_format::{FormatRawSink, FormatSink, format_with_2_args};
use crate::src::utils::boxed_float::Float32;
use rt::{Place as _, Ptr, Text as _};

/// absl stringify support, enabling e.g. FuzzTest outputting Float32 values
/// instead of printing "unprintable value".
#[inline]
pub unsafe fn absl_stringify(sink: Ptr<FormatSink>, f: Float32) {
    format_with_2_args(
        FormatRawSink::new(sink),
        Ptr::to(&mut FormatSpecTemplate2::<0x9fe00, 655355>::new(c"%f (0x%08x)".p())),
        Ptr::to(&mut f.get_scalar()),
        Ptr::to(&mut f.get_bits()),
    );
}
