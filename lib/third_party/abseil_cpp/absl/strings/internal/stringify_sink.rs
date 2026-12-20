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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_6e41f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringifySink {
    pub buffer_: basic_string<i8>,
}

impl rt::Destroy for StringifySink {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringifySink) { StringifySink::dtor(this) }
}

impl StringifySink {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).buffer_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).buffer_); }
}

pub unsafe fn ExtractStringification_Duration(
    sink: *mut StringifySink,
    v: Duration,
) -> basic_string_view<i8, char_traits_i8> {
    absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_6e41f(sink, v);
    <basic_string<i8>>::to_string_view(&raw const (*sink).buffer_)
}
