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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    FormatRawSinkImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::output::{
    InvokeFlush_FILESink, InvokeFlush_FormatSink, InvokeFlush_ostream, InvokeFlush_string,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FILESink;

impl FormatRawSinkImpl {
    /// Implicitly convert from any type that provides the hook function as
    /// described above.
    #[inline]
    pub unsafe fn new_FormatSink(raw: *mut FormatSink) -> Self {
        Self { sink_: raw as *mut rt::c_void, write_: Some(Self::Flush_FormatSink_c) }
    }

    #[inline]
    pub unsafe fn new_FILESink(raw: *mut FILESink) -> Self {
        Self { sink_: raw as *mut rt::c_void, write_: Some(Self::Flush_FILESink_c) }
    }

    #[inline]
    pub unsafe fn new_ostream(raw: *mut ostream) -> Self {
        Self { sink_: raw as *mut rt::c_void, write_: Some(Self::Flush_ostream_c) }
    }

    #[inline]
    pub unsafe fn new_string(raw: *mut basic_string<i8>) -> Self {
        Self { sink_: raw as *mut rt::c_void, write_: Some(Self::Flush_string_c) }
    }

    #[inline]
    pub unsafe fn Extract_FormatRawSink(s: FormatRawSink) -> Self { s.sink_ }

    #[inline]
    pub unsafe fn Flush_FormatSink(r: *mut rt::c_void, s: basic_string_view<i8, char_traits_i8>) {
        InvokeFlush_FormatSink(r as *mut FormatSink, s);
    }

    pub unsafe extern "C" fn Flush_FormatSink_c(p0: *mut rt::c_void, p1: basic_string_view<i8, char_traits_i8>) {
        Self::Flush_FormatSink(p0, p1)
    }

    #[inline]
    pub unsafe fn Flush_FILESink(r: *mut rt::c_void, s: basic_string_view<i8, char_traits_i8>) {
        InvokeFlush_FILESink(r as *mut FILESink, s);
    }

    pub unsafe extern "C" fn Flush_FILESink_c(p0: *mut rt::c_void, p1: basic_string_view<i8, char_traits_i8>) {
        Self::Flush_FILESink(p0, p1)
    }

    #[inline]
    pub unsafe fn Flush_ostream(r: *mut rt::c_void, s: basic_string_view<i8, char_traits_i8>) {
        InvokeFlush_ostream(r as *mut ostream, s);
    }

    pub unsafe extern "C" fn Flush_ostream_c(p0: *mut rt::c_void, p1: basic_string_view<i8, char_traits_i8>) {
        Self::Flush_ostream(p0, p1)
    }

    #[inline]
    pub unsafe fn Flush_string(r: *mut rt::c_void, s: basic_string_view<i8, char_traits_i8>) {
        InvokeFlush_string(r as *mut basic_string<i8>, s);
    }

    pub unsafe extern "C" fn Flush_string_c(p0: *mut rt::c_void, p1: basic_string_view<i8, char_traits_i8>) {
        Self::Flush_string(p0, p1)
    }
}

impl FormatSinkImpl {
    #[inline]
    pub unsafe fn Wrap_FormatSink(this: *mut Self) -> FormatSink { FormatSink::new(this) }
}
