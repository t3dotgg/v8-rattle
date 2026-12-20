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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::Print;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::UntypedFormatSpec;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_FormatArgImpl_4;

/// This is the type-erased class that the implementation uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpecImpl {
    pub data_: *const rt::c_void,
    pub size_: usize,
}

impl UntypedFormatSpecImpl {
    #[inline]
    pub unsafe fn new(s: basic_string_view<i8, char_traits_i8>) -> Self {
        Self { data_: s.data() as *const rt::c_void, size_: s.size() }
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_a6987<const N: usize, const M: usize>(
        s: *const str_format_internal_FormatSpecTemplate_9b98b<N, M>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_82e77<const N: usize>(
        s: *const str_format_internal_FormatSpecTemplate_19611<N>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_9b105<const N: usize, const M: usize>(
        s: *const str_format_internal_FormatSpecTemplate_fdbf1<N, M>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_8927f<const N: usize, const M: usize, const K: usize>(
        s: *const str_format_internal_FormatSpecTemplate_867bb<N, M, K>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_863f5<
        const N: usize,
        const M: usize,
        const K: usize,
        const L: usize,
        const N2: usize,
    >(
        s: *const str_format_internal_FormatSpecTemplate_1cb2f<N, M, K, L, N2>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_6767f<const N: usize, const M: usize, const K: usize>(
        s: *const str_format_internal_FormatSpecTemplate_c4b61<N, M, K>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn str_format_internal_Extract_T_75_71a93<const N: usize, const M: usize, const K: usize>(
        s: *const str_format_internal_FormatSpecTemplate_1ab2f<N, M, K>,
    ) -> *const Self {
        &raw const (*s).base.spec_
    }

    #[inline]
    pub unsafe fn Extract_92d8(s: *const FormatSpecTemplate_262148_655355_2d9d) -> *const Self {
        &raw const (*s).base.spec_
    }
}

/// Implicitly convertible from `const char*`, `string_view`, and the
/// `ExtendedParsedFormat` type. This abstraction allows all format functions to
/// operate on any without providing too many overloads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_9b98b<const Args0: usize, const Args1: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_19611<const Args0: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_fdbf1<const Args0: usize, const Args6: usize> {
    pub base: UntypedFormatSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_867bb<const Args0: usize, const Args1: usize, const Args2: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate_262148_654848_655355 =
    str_format_internal_FormatSpecTemplate_867bb<262148, 0x9fe00, 655355>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_1cb2f<
    const Args0: usize,
    const Args1: usize,
    const Args2: usize,
    const Args3: usize,
    const Args4: usize,
> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate_262148_655355_c9f9 =
    str_format_internal_FormatSpecTemplate_1cb2f<262148, 655355, 524292, 655355, 262148>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_c4b61<const Args0: usize, const Args2: usize, const Args5: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate_262148_655355_a496 = str_format_internal_FormatSpecTemplate_c4b61<262148, 655355, 524292>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSpecTemplate_262148_655355_2d9d {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate_262148_655355_a093 =
    str_format_internal_FormatSpecTemplate_1cb2f<262148, 655355, 655355, 655355, 655355>;

pub type FormatSpecTemplate_262148_655355_655355 = str_format_internal_FormatSpecTemplate_867bb<262148, 655355, 655355>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct str_format_internal_FormatSpecTemplate_1ab2f<const Args0: usize, const Args1: usize, const Args2: usize> {
    pub base: UntypedFormatSpec,
}

pub type FormatSpecTemplate_262148_524288_524288_524288 =
    str_format_internal_FormatSpecTemplate_1ab2f<262148, 524288, 524288>;

pub type FormatSpecTemplate_262148_524288_524288 = str_format_internal_FormatSpecTemplate_867bb<262148, 524288, 524288>;

pub type FormatSpecTemplate_524292_262148_524292 = str_format_internal_FormatSpecTemplate_867bb<524292, 262148, 524292>;

pub type FormatSpecTemplate_524292_524292_524292_524292 =
    str_format_internal_FormatSpecTemplate_1ab2f<524292, 524292, 524292>;

pub type FormatSpecTemplate_524292_524292_692d =
    str_format_internal_FormatSpecTemplate_1cb2f<524292, 524292, 524292, 655355, 524292>;

pub type FormatSpecTemplate_524292_524292_655355_655355 =
    str_format_internal_FormatSpecTemplate_1ab2f<524292, 524292, 655355>;

pub type FormatSpecTemplate_524292_655355_524292_524292 =
    str_format_internal_FormatSpecTemplate_1ab2f<524292, 655355, 524292>;

pub type FormatSpecTemplate_524292_655355_777d =
    str_format_internal_FormatSpecTemplate_1cb2f<524292, 655355, 655355, 524292, 655355>;

pub type FormatSpecTemplate_524292_655355_374b =
    str_format_internal_FormatSpecTemplate_1cb2f<524292, 655355, 655355, 655355, 655355>;

pub type FormatSpecTemplate_655355_262148_262148 = str_format_internal_FormatSpecTemplate_867bb<655355, 262148, 262148>;

pub type FormatSpecTemplate_655355_524292_524292 = str_format_internal_FormatSpecTemplate_867bb<655355, 524292, 524292>;

pub type FormatSpecTemplate_655355_655355_7cc7 = str_format_internal_FormatSpecTemplate_c4b61<655355, 524292, 655355>;

pub type FormatSpecTemplate_655355_655355_524292 = str_format_internal_FormatSpecTemplate_867bb<655355, 655355, 524292>;

pub type FormatSpecTemplate_655355_655355_4a7f =
    str_format_internal_FormatSpecTemplate_1cb2f<655355, 655355, 655355, 524292, 655355>;

pub type FormatSpecTemplate_655355_655355_655355_655355 =
    str_format_internal_FormatSpecTemplate_1ab2f<655355, 655355, 655355>;

pub type FormatSpecTemplate_655355_655355_655355 = str_format_internal_FormatSpecTemplate_867bb<655355, 655355, 655355>;

pub type FormatSpecTemplate_524288_524288_524288_524288 =
    str_format_internal_FormatSpecTemplate_1ab2f<524288, 524288, 524288>;

impl<const Args0: usize, const Args1: usize> str_format_internal_FormatSpecTemplate_9b98b<Args0, Args1> {
    /// Good format overload.
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize> str_format_internal_FormatSpecTemplate_19611<Args0> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize, const Args6: usize> str_format_internal_FormatSpecTemplate_fdbf1<Args0, Args6> {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize, const Args1: usize, const Args2: usize>
    str_format_internal_FormatSpecTemplate_867bb<Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize, const Args1: usize, const Args2: usize, const Args3: usize, const Args4: usize>
    str_format_internal_FormatSpecTemplate_1cb2f<Args0, Args1, Args2, Args3, Args4>
{
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize, const Args2: usize, const Args5: usize>
    str_format_internal_FormatSpecTemplate_c4b61<Args0, Args2, Args5>
{
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl FormatSpecTemplate_262148_655355_2d9d {
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
    }
}

impl<const Args0: usize, const Args1: usize, const Args2: usize>
    str_format_internal_FormatSpecTemplate_1ab2f<Args0, Args1, Args2>
{
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self { base: UntypedFormatSpec::new(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(s)) }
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
    pub unsafe fn dtor(this: *mut Self) { InlinedVector_FormatArgImpl_4::absl_dtor_9d215(&raw mut (*this).args_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        format: *const UntypedFormatSpecImpl,
        args: Span<FormatArgImpl, *const FormatArgImpl>,
    ) {
        (*this).format_ = format;
        InlinedVector_FormatArgImpl_4::ctor_const_FormatArgImpl_ptr_0(
            &raw mut (*this).args_,
            args.begin(),
            args.end(),
            rt::zeroed!(allocator<FormatArgImpl>),
        );
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, l: *const Streamable) -> *mut ostream { Print(l, os) }
