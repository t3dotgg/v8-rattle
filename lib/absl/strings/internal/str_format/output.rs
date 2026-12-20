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

use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;

/// Provide RawSink integration with common types from the STL.
#[inline]
pub unsafe fn absl_format_flush(out: *mut string, s: string_view) { string::append_with_n(out, s.data(), s.size()); }

rt::forward!(*mut string as AbslFormatFlush: absl_format_flush(out: Self, s: string_view) = absl_format_flush);

#[inline]
pub unsafe fn absl_format_flush_ostream(out: *mut ostream, s: string_view) {
    ostream::write(out, s.data(), s.size() as isize);
}

rt::forward!(*mut ostream as AbslFormatFlush: absl_format_flush(out: Self, s: string_view) = absl_format_flush_ostream);

pub trait AbslFormatFlush: Sized {
    unsafe fn absl_format_flush(p1: Self, v: string_view);
}

/// This is a SFINAE to get a better compiler error message when the type
/// is not supported.
pub unsafe fn invoke_flush<T: Copy>(out: *mut T, s: string_view)
where
    *mut T: AbslFormatFlush,
{
    <*mut T as AbslFormatFlush>::absl_format_flush(out, s);
}
