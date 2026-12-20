// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/span.h

use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::span::span_const_u16;

// This SpanFrom routine works for std::vector<uint8_t> and
// std::vector<uint16_t>, but also for base::span<const uint8_t> in Chromium.
#[inline]
pub unsafe fn SpanFrom_vector_u16_void(v: *const __Cr_vector_u16_afb8d) -> span_const_u16 {
    span_const_u16::new_const_u16_ptr(__Cr_vector_u16_afb8d::data_const(v), __Cr_vector_u16_afb8d::size(v))
}
