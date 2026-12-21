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

use crate::lib::absl::strings::internal::str_format::bind::UntypedFormatSpecImpl;
use crate::lib::absl::strings::str_format::UntypedFormatSpec;
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn extract_8(s: Ptr<FormatSpecTemplate262148>) -> Ptr<Self> { s.spec_.p() }

    #[inline]
    pub unsafe fn extract_10(s: Ptr<FormatSpecTemplate654848>) -> Ptr<Self> { s.spec_.p() }

    #[inline]
    pub unsafe fn extract_11(s: Ptr<FormatSpecTemplate0>) -> Ptr<Self> { s.spec_.p() }
}

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate262148 {
    pub base: UntypedFormatSpec,
}

rt::derives!(FormatSpecTemplate262148, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate654848 {
    pub base: UntypedFormatSpec,
}

rt::derives!(FormatSpecTemplate654848, base: UntypedFormatSpec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate0 {
    pub base: UntypedFormatSpec,
}

rt::derives!(FormatSpecTemplate0, base: UntypedFormatSpec);

impl FormatSpecTemplate262148 {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl FormatSpecTemplate654848 {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}

impl FormatSpecTemplate0 {
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self { Self { base: UntypedFormatSpec::new(string_view::from_value(s)) } }
}
