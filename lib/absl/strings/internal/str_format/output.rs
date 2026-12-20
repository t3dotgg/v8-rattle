// Copyright 2017 The Abseil Authors.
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
// Output extension hooks for the Format library.
// `internal::InvokeFlush` calls the appropriate flush function for the
// specified output argument.
// `BufferRawSink` is a simple output sink for a char buffer. Used by SnprintF.
// `FILERawSink` is a std::FILE* based sink. Used by PrintF and FprintF.
//
// From third_party/abseil-cpp/absl/strings/internal/str_format/output.h

use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::AbslFormatFlush;

/// Provide RawSink integration with common types from the STL.
#[inline]
pub unsafe fn absl_format_flush(out: *mut basic_string<i8>, s: basic_string_view<i8, CharTraitsI8>) {
    <basic_string<i8>>::append_with_n(out, s.data(), s.size());
}

impl AbslFormatFlush for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn absl_format_flush(out: Self, s: basic_string_view<i8, CharTraitsI8>) { absl_format_flush(out, s) }
}

#[inline]
pub unsafe fn absl_format_flush_ostream(out: *mut basic_ostream, s: basic_string_view<i8, CharTraitsI8>) {
    basic_ostream::write(out, s.data(), s.size() as isize);
}

impl AbslFormatFlush for *mut basic_ostream {
    #[inline(always)]
    unsafe fn absl_format_flush(out: Self, s: basic_string_view<i8, CharTraitsI8>) { absl_format_flush_ostream(out, s) }
}

/// This is a SFINAE to get a better compiler error message when the type
/// is not supported.
pub unsafe fn invoke_flush<T: Copy>(out: *mut T, s: basic_string_view<i8, CharTraitsI8>)
where
    *mut T: AbslFormatFlush,
{
    <*mut T as AbslFormatFlush>::absl_format_flush(out, s);
}
