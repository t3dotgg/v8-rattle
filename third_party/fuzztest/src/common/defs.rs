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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;

/// Wraps a container's data into a `ByteSpan`. The lifetime of `blob` should be
/// >= that of the returned object.
pub unsafe fn AsByteSpan_string(blob: *const string) -> Span<u8, *const u8> {
    Span::<u8, *const u8>::new_T_usize(
        string::__Cr_data_const_40dc9(blob) as *const u8,
        string::__Cr_size_const_a6eef(blob).wrapping_mul(size_of::<i8>()),
    )
}

pub unsafe fn AsByteSpan_string_view(blob: basic_string_view<i8, char_traits_i8>) -> Span<u8, *const u8> {
    Span::<u8, *const u8>::new_T_usize(blob.data() as *const u8, blob.size().wrapping_mul(size_of::<i8>()))
}

/// Reinterprets a `ByteSpan` as a string_view pointing at the same data. The
/// lifetime of `str` should be >= that of the returned object.
#[inline]
pub unsafe fn AsStringView(str_: Span<u8, *const u8>) -> basic_string_view<i8, char_traits_i8> {
    basic_string_view::<i8, char_traits_i8>::new_T(str_.data() as *const i8, str_.size())
}
