// Copyright 2022 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/strings/internal/stringify_sink.h

use crate::lib::absl::time::time::Duration;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::absl::time::time::absl_stringify_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub buffer: basic_string<i8>,
}

impl StringifySink {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).buffer); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).buffer); }
}

impl rt::Destroy for StringifySink {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringifySink) { StringifySink::destroy(this) }
}

pub unsafe fn extract_stringification(sink: *mut StringifySink, v: Duration) -> basic_string_view<i8, CharTraitsI8> {
    absl_stringify_2(sink, v);
    <basic_string<i8>>::to_string_view(&raw const (*sink).buffer)
}
