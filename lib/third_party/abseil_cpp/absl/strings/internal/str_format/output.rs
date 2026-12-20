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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatSink;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FILESink;

/// Provide RawSink integration with common types from the STL.
#[inline]
pub unsafe fn AbslFormatFlush(out: *mut basic_string<i8>, s: basic_string_view<i8, char_traits_i8>) {
    <basic_string<i8>>::append_i8_ptr_usize(out, s.data(), s.size());
}

#[inline]
pub unsafe fn AbslFormatFlush_ostream_ptr(out: *mut ostream, s: basic_string_view<i8, char_traits_i8>) {
    ostream::write(out, s.data(), s.size() as isize);
}

/// This is a SFINAE to get a better compiler error message when the type
/// is not supported.
pub unsafe fn InvokeFlush_FormatSink(out: *mut FormatSink, s: basic_string_view<i8, char_traits_i8>) {
    crate::lib::third_party::abseil_cpp::absl::strings::str_format::AbslFormatFlush(out, s);
}

pub unsafe fn InvokeFlush_FILESink(out: *mut FILESink, s: basic_string_view<i8, char_traits_i8>) {
    crate::third_party::fuzztest::src::fuzztest::internal::runtime::AbslFormatFlush(out, s);
}

pub unsafe fn InvokeFlush_ostream(out: *mut ostream, s: basic_string_view<i8, char_traits_i8>) {
    AbslFormatFlush_ostream_ptr(out, s);
}

pub unsafe fn InvokeFlush_string(out: *mut basic_string<i8>, s: basic_string_view<i8, char_traits_i8>) {
    AbslFormatFlush(out, s);
}
