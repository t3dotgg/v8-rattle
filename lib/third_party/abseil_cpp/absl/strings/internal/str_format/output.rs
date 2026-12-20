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

use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatSink;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FILESink;

// Provide RawSink integration with common types from the STL.
#[inline]
pub unsafe fn AbslFormatFlush(out: *mut string, s: string_view) {
    string::append_i8_ptr_usize(out, s.__Cr_data_const_6cc5d(), s.__Cr_size_const_ed89c());
}

#[inline]
pub unsafe fn AbslFormatFlush_ostream_ptr(out: *mut ostream, s: string_view) {
    ostream::write(out, s.__Cr_data_const_6cc5d(), s.__Cr_size_const_ed89c() as isize);
}

// This is a SFINAE to get a better compiler error message when the type
// is not supported.
pub unsafe fn InvokeFlush_FormatSink(out: *mut FormatSink, s: string_view) {
    crate::lib::third_party::abseil_cpp::absl::strings::str_format::AbslFormatFlush(out, s);
}

pub unsafe fn InvokeFlush_FILESink(out: *mut FILESink, s: string_view) {
    crate::third_party::fuzztest::src::fuzztest::internal::runtime::AbslFormatFlush(out, s);
}

pub unsafe fn InvokeFlush_ostream(out: *mut ostream, s: string_view) { AbslFormatFlush_ostream_ptr(out, s); }

pub unsafe fn InvokeFlush_string(out: *mut string, s: string_view) { AbslFormatFlush(out, s); }
