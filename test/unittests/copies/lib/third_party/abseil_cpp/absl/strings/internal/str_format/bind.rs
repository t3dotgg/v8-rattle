// Copyright 2020 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/str_format/bind.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::UntypedFormatSpecImpl;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::UntypedFormatSpec;

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn Extract_ccac(s: *const FormatSpecTemplate_262148_262148_1a65) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_f8eb(s: *const FormatSpecTemplate_654848_654848_7df9) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_FormatSpecTemplate(s: *const FormatSpecTemplate) -> *const Self { &raw const (*s).base.spec_ }
}

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_262148_1a65 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_654848_654848_7df9 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate {
    pub base: UntypedFormatSpec,
}

impl FormatSpecTemplate_262148_262148_1a65 {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_654848_654848_7df9 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}
