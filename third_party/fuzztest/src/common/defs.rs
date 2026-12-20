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

use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_u8;

// Wraps a container's data into a `ByteSpan`. The lifetime of `blob` should be
// >= that of the returned object.
pub unsafe fn AsByteSpan_string(blob: *const string) -> Span_const_u8 {
    Span_const_u8::new_u8_ptr(string::data_const(blob) as *const u8, string::size(blob).wrapping_mul(size_of::<i8>()))
}

pub unsafe fn AsByteSpan_string_view(blob: string_view) -> Span_const_u8 {
    Span_const_u8::new_u8_ptr(
        blob.__Cr_data_const_6cc5d() as *const u8,
        blob.__Cr_size_const_ed89c().wrapping_mul(size_of::<i8>()),
    )
}

// Reinterprets a `ByteSpan` as a string_view pointing at the same data. The
// lifetime of `str` should be >= that of the returned object.
#[inline]
pub unsafe fn AsStringView(str_: Span_const_u8) -> string_view {
    string_view::new_i8_ptr_usize(str_.data() as *const i8, str_.size())
}
