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

use crate::imports::print;
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::absl::strings::str_format::UntypedFormatSpec;
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::ostream::basic_ostream;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVectorFormatArgImpl;

/// This is the type-erased class that the implementation uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpecImpl {
    pub data: *const rt::c_void,
    pub size: usize,
}

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn new(s: basic_string_view<i8, CharTraitsI8>) -> Self {
        Self { data: s.data() as *const rt::c_void, size: s.size() }
    }

    #[inline]
    pub unsafe fn extract<T: Copy>(s: *const T) -> *const Self { &raw const (*(s as *const UntypedFormatSpec)).spec_ }
}

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_2<const ARGS0: usize, const ARGS1: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate<const ARGS0: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate655355_2<const ARGS0: usize, const ARGS6: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_3<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate262148_654848 = FormatSpecTemplate_3<262148, 0x9fe00, 655355>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_5<
    const ARGS0: usize,
    const ARGS1: usize,
    const ARGS2: usize,
    const ARGS3: usize,
    const ARGS4: usize,
> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate262148_655355_655355_2 = FormatSpecTemplate_5<262148, 655355, 524292, 655355, 262148>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate655355<const ARGS0: usize, const ARGS2: usize, const ARGS5: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate262148_655355_262148 = FormatSpecTemplate655355<262148, 655355, 524292>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate262148_655355_655355 {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate262148_655355_655355_3 = FormatSpecTemplate_5<262148, 655355, 655355, 655355, 655355>;

pub type FormatSpecTemplate262148_655355 = FormatSpecTemplate_3<262148, 655355, 655355>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_4<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate262148VV = FormatSpecTemplate_4<262148, 524288, 524288>;

pub type FormatSpecTemplate262148V = FormatSpecTemplate_3<262148, 524288, 524288>;

pub type FormatSpecTemplate524292_262148 = FormatSpecTemplate_3<524292, 262148, 524292>;

pub type FormatSpecTemplate524292_524292_524292 = FormatSpecTemplate_4<524292, 524292, 524292>;

pub type FormatSpecTemplate524292_524292_524292_2 = FormatSpecTemplate_5<524292, 524292, 524292, 655355, 524292>;

pub type FormatSpecTemplate524292_524292_655355 = FormatSpecTemplate_4<524292, 524292, 655355>;

pub type FormatSpecTemplate524292_655355_524292 = FormatSpecTemplate_4<524292, 655355, 524292>;

pub type FormatSpecTemplate524292_655355_655355 = FormatSpecTemplate_5<524292, 655355, 655355, 524292, 655355>;

pub type FormatSpecTemplate524292_655355_655355_2 = FormatSpecTemplate_5<524292, 655355, 655355, 655355, 655355>;

pub type FormatSpecTemplate655355_262148 = FormatSpecTemplate_3<655355, 262148, 262148>;

pub type FormatSpecTemplate655355_524292 = FormatSpecTemplate_3<655355, 524292, 524292>;

pub type FormatSpecTemplate655355_655355_655355 = FormatSpecTemplate655355<655355, 524292, 655355>;

pub type FormatSpecTemplate655355_655355 = FormatSpecTemplate_3<655355, 655355, 524292>;

pub type FormatSpecTemplate655355_655355_524292 = FormatSpecTemplate_5<655355, 655355, 655355, 524292, 655355>;

pub type FormatSpecTemplate655355_655355_655355_2 = FormatSpecTemplate_4<655355, 655355, 655355>;

pub type FormatSpecTemplate655355_655355_2 = FormatSpecTemplate_3<655355, 655355, 655355>;

pub type FormatSpecTemplateV = FormatSpecTemplate_4<524288, 524288, 524288>;

impl<const ARGS0: usize, const ARGS1: usize> FormatSpecTemplate_2<ARGS0, ARGS1> {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize> FormatSpecTemplate<ARGS0> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize, const ARGS6: usize> FormatSpecTemplate655355_2<ARGS0, ARGS6> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> FormatSpecTemplate_3<ARGS0, ARGS1, ARGS2> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize, const ARGS3: usize, const ARGS4: usize>
    FormatSpecTemplate_5<ARGS0, ARGS1, ARGS2, ARGS3, ARGS4>
{
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize, const ARGS2: usize, const ARGS5: usize> FormatSpecTemplate655355<ARGS0, ARGS2, ARGS5> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl FormatSpecTemplate262148_655355_655355 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

impl<const ARGS0: usize, const ARGS1: usize, const ARGS2: usize> FormatSpecTemplate_4<ARGS0, ARGS1, ARGS2> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, CharTraitsI8>::from_s(s)) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Streamable {
    pub format: *const UntypedFormatSpecImpl,
    pub args: InlinedVectorFormatArgImpl,
}

impl Streamable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InlinedVectorFormatArgImpl::destroy(&raw mut (*this).args); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, format: *const UntypedFormatSpecImpl, args: Span<FormatArgImpl>) {
        (*this).format = format;
        InlinedVectorFormatArgImpl::construct_with_first(
            &raw mut (*this).args,
            args.begin(),
            args.end(),
            rt::zeroed!(allocator<FormatArgImpl>),
        );
    }
}

#[inline]
pub unsafe fn print_streamable(os: *mut basic_ostream, l: *const Streamable) -> *mut basic_ostream { print(l, os) }

impl rt::Destroy for Streamable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Streamable) { Streamable::destroy(this) }
}
