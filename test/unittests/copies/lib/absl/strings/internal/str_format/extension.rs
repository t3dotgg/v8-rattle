//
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
// From third_party/abseil-cpp/absl/strings/internal/str_format/extension.h

use crate::lib::absl::strings::internal::str_format::extension::{FormatRawSinkImpl, FormatSinkImpl};
use crate::lib::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FILESink;

impl FormatRawSinkImpl {
    /// Implicitly convert from any type that provides the hook function as
    /// described above.
    #[inline]
    pub unsafe fn from_format_sink(raw: *mut FormatSink) -> Self {
        Self { sink: raw as *mut rt::c_void, write: Some(Self::flush_c_format_sink) }
    }

    #[inline]
    pub unsafe fn from_file_sink(raw: *mut FILESink) -> Self {
        Self { sink: raw as *mut rt::c_void, write: Some(Self::flush_c_file_sink) }
    }

    #[inline]
    pub unsafe fn from_ostream(raw: *mut basic_ostream) -> Self {
        Self { sink: raw as *mut rt::c_void, write: Some(Self::flush_c_ostream) }
    }

    #[inline]
    pub unsafe fn from_string(raw: *mut basic_string<i8>) -> Self {
        Self { sink: raw as *mut rt::c_void, write: Some(Self::flush_c_string) }
    }

    #[inline]
    pub unsafe fn extract(s: FormatRawSink) -> Self { s.sink }

    pub unsafe extern "C" fn flush_c_format_sink(p0: *mut rt::c_void, p1: basic_string_view<i8, CharTraitsI8>) {
        Self::flush::<FormatSink>(p0, p1)
    }

    pub unsafe extern "C" fn flush_c_file_sink(p0: *mut rt::c_void, p1: basic_string_view<i8, CharTraitsI8>) {
        Self::flush::<FILESink>(p0, p1)
    }

    pub unsafe extern "C" fn flush_c_ostream(p0: *mut rt::c_void, p1: basic_string_view<i8, CharTraitsI8>) {
        Self::flush::<basic_ostream>(p0, p1)
    }

    pub unsafe extern "C" fn flush_c_string(p0: *mut rt::c_void, p1: basic_string_view<i8, CharTraitsI8>) {
        Self::flush::<basic_string<i8>>(p0, p1)
    }
}

impl FormatSinkImpl {
    #[inline]
    pub unsafe fn wrap(this: *mut Self) -> FormatSink { FormatSink::new(this) }
}
