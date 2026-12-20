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

use crate::imports::Print;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::UntypedFormatSpec;
use crate::src::copies::lib::__memory::allocator::allocator_FormatArgImpl;
use crate::src::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_FormatArgImpl;
use crate::src::copies::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_FormatArgImpl_4;

// This is the type-erased class that the implementation uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpecImpl {
    pub data_: *const rt::c_void,
    pub size_: usize,
}

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn new(s: string_view) -> Self {
        Self { data_: s.__Cr_data_const_6cc5d() as *const rt::c_void, size_: s.__Cr_size_const_ed89c() }
    }

    #[inline]
    pub unsafe fn Extract_bc09(s: *const FormatSpecTemplate_262148_654848_655355) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_25e0(s: *const FormatSpecTemplate_262148_655355_a496) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_92d8(s: *const FormatSpecTemplate_262148_655355_2d9d) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_5443(s: *const FormatSpecTemplate_262148_655355_655355) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_e7b2(s: *const FormatSpecTemplate_655355_655355_00bb) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_FormatSpecTemplate_655355(s: *const FormatSpecTemplate_655355) -> *const Self {
        &raw const (*s).base.spec_
    }
}

// Implicitly convertible from `const char*`, `string_view`, and the
// `ExtendedParsedFormat` type. This abstraction allows all format functions to
// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_654848_655355 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_655355_a496 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_655355_2d9d {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_655355_655355 {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_655355_655355_00bb {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_655355 {
    pub base: UntypedFormatSpec,
}

impl FormatSpecTemplate_262148_654848_655355 {
    // Good format overload.
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_262148_655355_a496 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_262148_655355_2d9d {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_262148_655355_655355 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_655355_655355_00bb {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_655355 {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(string_view::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Streamable {
    pub format_: *const UntypedFormatSpecImpl,
    pub args_: InlinedVector_FormatArgImpl_4,
}

impl rt::Destroy for Streamable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Streamable) { Streamable::dtor(this) }
}

impl Streamable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InlinedVector_FormatArgImpl_4::dtor(&raw mut (*this).args_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, format: *const UntypedFormatSpecImpl, args: Span_const_FormatArgImpl) {
        (*this).format_ = format;
        InlinedVector_FormatArgImpl_4::ctor_const_FormatArgImpl_ptr_0(
            &raw mut (*this).args_,
            args.begin(),
            args.end(),
            rt::zeroed!(allocator_FormatArgImpl),
        );
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, l: *const Streamable) -> *mut ostream { Print(l, os) }
