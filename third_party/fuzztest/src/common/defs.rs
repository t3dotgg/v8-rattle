// Copyright 2022 The Centipede Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/common/defs.h

use crate::lib::absl::types::span::Span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

/// Wraps a container's data into a `byte_span`. The lifetime of `blob` should be
/// >= that of the returned object.
pub unsafe fn as_byte_span_string(blob: Ptr<string>) -> Span<u8> {
    Span::with_array(blob.data().cast(), blob.size().wrapping_mul(size_of::<i8>()))
}

pub unsafe fn as_byte_span_string_view(blob: string_view) -> Span<u8> {
    Span::with_array(blob.data().cast(), blob.size().wrapping_mul(size_of::<i8>()))
}

/// Reinterprets a `byte_span` as a string_view pointing at the same data. The
/// lifetime of `str` should be >= that of the returned object.
#[inline]
pub unsafe fn as_string_view(str_: Span<u8>) -> string_view { string_view::with_value(str_.data().cast(), str_.size()) }
