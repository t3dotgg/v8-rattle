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

use crate::lib::absl::strings::str_format::UntypedFormatSpec;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate262148_262148 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate654848 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate {
    pub base: UntypedFormatSpec,
}

impl FormatSpecTemplate262148_262148 {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl FormatSpecTemplate654848 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl FormatSpecTemplate {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}
