//
// Copyright 2018 The Abseil Authors.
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
// -----------------------------------------------------------------------------
// File: str_format.h
// -----------------------------------------------------------------------------
//
// The `str_format` library is a typesafe replacement for the family of
// `printf()` string formatting routines within the `<cstdio>` standard library
// header. Like the `printf` family, `str_format` uses a "format string" to
// perform argument substitutions based on types. See the `FormatSpec` section
// below for format string documentation.
//
// Example:
//
//   std::string s = absl::StrFormat(
//                      "%s %s You have $%d!", "Hello", name, dollars);
//
// The library consists of the following basic utilities:
//
//   * `absl::StrFormat()`, a type-safe replacement for `std::sprintf()`, to
//     write a format string to a `string` value.
//   * `absl::StrAppendFormat()` to append a format string to a `string`
//   * `absl::StreamFormat()` to more efficiently write a format string to a
//     stream, such as`std::cout`.
//   * `absl::PrintF()`, `absl::FPrintF()` and `absl::SNPrintF()` as
//     drop-in replacements for `std::printf()`, `std::fprintf()` and
//     `std::snprintf()`.
//
//     Note: An `absl::SPrintF()` drop-in replacement is not supported as it
//     is generally unsafe due to buffer overflows. Use `absl::StrFormat` which
//     returns the string as output instead of expecting a pre-allocated buffer.
//
// Additionally, you can provide a format string (and its associated arguments)
// using one of the following abstractions:
//
//   * A `FormatSpec` class template fully encapsulates a format string and its
//     type arguments and is usually provided to `str_format` functions as a
//     variadic argument of type `FormatSpec<Arg...>`. The `FormatSpec<Args...>`
//     template is evaluated at compile-time, providing type safety (supported
//     on GCC and Clang; on MSVC, these checks are deferred to runtime).
//   * A `ParsedFormat` instance, which encapsulates a specific, pre-compiled
//     format string for a specific set of type(s), and which can be passed
//     between API boundaries. (The `FormatSpec` type should not be used
//     directly except as an argument type for wrapper functions.)
//
// The `str_format` library provides the ability to output its format strings to
// arbitrary sink types:
//
//   * A generic `Format()` function to write outputs to arbitrary sink types,
//     which must implement a `FormatRawSink` interface.
//
//   * A `FormatUntyped()` function that is similar to `Format()` except it is
//     loosely typed. `FormatUntyped()` is not a template and does not perform
//     any compile-time checking of the format string; instead, it returns a
//     boolean from a runtime check.
//
// In addition, the `str_format` library provides extension points for
// augmenting formatting to new types.  See "StrFormat Extensions" below.
//
// From third_party/abseil-cpp/absl/strings/str_format.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, SourceModuleSpec, StmtSpec, ThenExportSpec,
};
use crate::imports::{AppendPack, FormatPack, FormatUntyped, FprintF};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{int128, uint128};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_524288_524288, FormatSpecTemplate_262148_524288_524288_524288,
    FormatSpecTemplate_262148_655355_a093, FormatSpecTemplate_262148_655355_c9f9,
    FormatSpecTemplate_524288_524288_524288_524288, FormatSpecTemplate_524292_262148_524292,
    FormatSpecTemplate_524292_524292_524292_524292, FormatSpecTemplate_524292_524292_655355_655355,
    FormatSpecTemplate_524292_524292_692d, FormatSpecTemplate_524292_655355_374b,
    FormatSpecTemplate_524292_655355_524292_524292, FormatSpecTemplate_524292_655355_777d,
    FormatSpecTemplate_655355_262148_262148, FormatSpecTemplate_655355_524292_524292,
    FormatSpecTemplate_655355_655355_4a7f, FormatSpecTemplate_655355_655355_524292,
    FormatSpecTemplate_655355_655355_655355, FormatSpecTemplate_655355_655355_655355_655355,
    FormatSpecTemplate_655355_655355_7cc7, UntypedFormatSpecImpl, str_format_internal_FormatSpecTemplate_19611,
    str_format_internal_FormatSpecTemplate_9b98b, str_format_internal_FormatSpecTemplate_fdbf1,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::FormatRawSinkImpl;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{FormatRawSink, FormatSink};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate_262148_262148_1a65, FormatSpecTemplate_654848_654848_7df9,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FILESink;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::prefilter::Prefilter_Op;
use crate::third_party::re2::src::re2::prog::Prog_MatchKind;

/// StrFormat()
///
/// Returns a `string` given a `printf()`-style format string and zero or more
/// additional arguments. Use it as you would `sprintf()`. `StrFormat()` is the
/// primary formatting function within the `str_format` library, and should be
/// used in most cases where you need type-safe conversion of types into
/// formatted strings.
///
/// The format string generally consists of ordinary character data along with
/// one or more format conversion specifiers (denoted by the `%` character).
/// Ordinary character data is returned unchanged into the result string, while
/// each conversion specification performs a type substitution from
/// `StrFormat()`'s other arguments. See the comments for `FormatSpec` for full
/// information on the makeup of this format string.
///
/// Example:
///
///   std::string s = absl::StrFormat(
///       "Welcome to %s, Number %d!", "The Village", 6);
///   EXPECT_EQ("Welcome to The Village, Number 6!", s);
///
/// Returns an empty string in case of error.
pub unsafe fn StrFormat(ret: *mut string, format: *const FormatSpecTemplate) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::Extract_FormatSpecTemplate(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::absl_new_a6873(),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_96bf(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_fdbf1<262148, 524288>,
    args: *const i8,
    args_3: *const i8,
    args_4: *const i8,
    args_5: *const i8,
    args_6: *const i32,
    args_7: *const u8,
    args_8: *const Simd128,
    args_9: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_9b105::<262148, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_const_i8_ptr(args_3),
                FormatArgImpl::new_const_i8_ptr(args_4),
                FormatArgImpl::new_const_i8_ptr(args_5),
                FormatArgImpl::new_i32(args_6),
                FormatArgImpl::new_u8(args_7),
                FormatArgImpl::new_Simd128(args_8),
                FormatArgImpl::new_Simd128(args_9),
            ] as *const [FormatArgImpl; 8] as *const FormatArgImpl,
            __size_: 8,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_54f0(
    ret: *mut string,
    format: *const FormatSpecTemplate_262148_262148_1a65,
    args: *const i8,
    args_3: *const i8,
    args_4: *const i8,
    args_5: *const Simd128,
    args_6: *const Simd128,
    args_7: *const Simd128,
    args_8: *const Simd128,
    args_9: *const Simd128,
    args_10: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::Extract_ccac(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_const_i8_ptr(args_3),
                FormatArgImpl::new_const_i8_ptr(args_4),
                FormatArgImpl::new_Simd128(args_5),
                FormatArgImpl::new_Simd128(args_6),
                FormatArgImpl::new_Simd128(args_7),
                FormatArgImpl::new_Simd128(args_8),
                FormatArgImpl::new_Simd128(args_9),
                FormatArgImpl::new_Simd128(args_10),
            ] as *const [FormatArgImpl; 9] as *const FormatArgImpl,
            __size_: 9,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_i32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<262148, 655355>,
    args: *const i8,
    args_3: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<262148, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args), FormatArgImpl::new_i32(args_3)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_u8_u8_i32_i32(
    ret: *mut string,
    format: *const FormatSpecTemplate_262148_655355_a093,
    args: *const i8,
    args_3: *const u8,
    args_4: *const u8,
    args_5: *const i32,
    args_6: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<262148, 655355, 655355, 655355, 655355>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_u8(args_3),
                FormatArgImpl::new_u8(args_4),
                FormatArgImpl::new_i32(args_5),
                FormatArgImpl::new_i32(args_6),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_Float32_Float32(
    ret: *mut string,
    format: *const FormatSpecTemplate_262148_524288_524288,
    args: *const i8,
    args_3: *const Float32,
    args_4: *const Float32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 524288, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_Float32(args_3),
                FormatArgImpl::new_Float32(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_Float32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<262148, 524288>,
    args: *const i8,
    args_3: *const Float32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<262148, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args), FormatArgImpl::new_Float32(args_3)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_c4fc(
    ret: *mut string,
    format: *const FormatSpecTemplate_262148_524288_524288_524288,
    args: *const i8,
    args_3: *const Simd128,
    args_4: *const Simd128,
    args_5: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<262148, 524288, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_Simd128(args_3),
                FormatArgImpl::new_Simd128(args_4),
                FormatArgImpl::new_Simd128(args_5),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    );
}

pub unsafe fn StrFormat_const_i8_ptr_Simd128(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<262148, 524288>,
    args: *const i8,
    args_3: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<262148, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args), FormatArgImpl::new_Simd128(args_3)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_f64(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<0x9fe00>,
    args: *const f64,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<0x9fe00>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_f64(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_i32_f64(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 0x9fe00>,
    args: *const i32,
    args_3: *const f64,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 0x9fe00>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_f64(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32_f32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 0x9fe00>,
    args: *const i32,
    args_3: *const f32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 0x9fe00>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_f32(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32_i32_i32(
    ret: *mut string,
    format: *const FormatSpecTemplate_655355_655355_655355,
    args: *const i32,
    args_3: *const i32,
    args_4: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_i32(args_3), FormatArgImpl::new_i32(args_4)]
                as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StrFormat_i32_i32_u32(
    ret: *mut string,
    format: *const FormatSpecTemplate_655355_655355_655355,
    args: *const i32,
    args_3: *const i32,
    args_4: *const u32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_i32(args_3), FormatArgImpl::new_u32(args_4)]
                as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StrFormat_i32_i32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const i32,
    args_3: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_i32(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32_rtf80(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 0x9fe00>,
    args: *const i32,
    args_3: *const rt::f80,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 0x9fe00>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_rtf80(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32_string(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>,
    args: *const i32,
    args_3: *const string,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_string(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32_u32_u32_i32(
    ret: *mut string,
    format: *const FormatSpecTemplate_655355_655355_655355_655355,
    args: *const i32,
    args_3: *const u32,
    args_4: *const u32,
    args_5: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<655355, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_i32(args),
                FormatArgImpl::new_u32(args_3),
                FormatArgImpl::new_u32(args_4),
                FormatArgImpl::new_i32(args_5),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    );
}

pub unsafe fn StrFormat_i32_u32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const i32,
    args_3: *const u32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_u32(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_i32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const i32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_isize_isize(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const isize,
    args_3: *const isize,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_isize(args), FormatArgImpl::new_isize(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_isize(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const isize,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_isize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_State_ptr(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<262144>,
    args: *mut DFA_State,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<262144>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_State_ptr(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_Op(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: Prefilter_Op,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_string_view_string_view(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 524292>,
    args: *const basic_string_view<i8, char_traits_i8>,
    args_3: *const basic_string_view<i8, char_traits_i8>,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string_view(args), FormatArgImpl::new_string_view(args_3)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_string_view(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<524292>,
    args: *const basic_string_view<i8, char_traits_i8>,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string_view(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_u32(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const u32,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_u32(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_usize_usize(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const usize,
    args_3: *const usize,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args), FormatArgImpl::new_usize(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    );
}

pub unsafe fn StrFormat_usize(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const usize,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

pub unsafe fn StrFormat_Simd128_Simd128_Simd128_Simd128(
    ret: *mut string,
    format: *const FormatSpecTemplate_524288_524288_524288_524288,
    args: *const Simd128,
    args_3: *const Simd128,
    args_4: *const Simd128,
    args_5: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<524288, 524288, 524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_Simd128(args),
                FormatArgImpl::new_Simd128(args_3),
                FormatArgImpl::new_Simd128(args_4),
                FormatArgImpl::new_Simd128(args_5),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    );
}

pub unsafe fn StrFormat_Simd128(
    ret: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const Simd128,
) {
    FormatPack(
        ret,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_Simd128(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

/// StrAppendFormat()
///
/// Appends to a `dst` string given a format string, and zero or more additional
/// arguments, returning `*dst` as a convenience for chaining purposes. Appends
/// nothing in case of error (but possibly alters its capacity).
///
/// Example:
///
///   std::string orig("For example PI is approximately ");
///   std::cout << StrAppendFormat(&orig, "%12.6f", 3.14);
pub unsafe fn StrAppendFormat_i8(
    dst: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<0x1fffb>,
    args: *const i8,
) -> *mut string {
    AppendPack(
        dst,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<0x1fffb>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::str_format_internal_new_i8_i8_ref_490_e1bfe(args)] as *const [FormatArgImpl; 1]
                as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn StrAppendFormat_i32_i8_array_i8_array(
    dst: *mut string,
    format: *const FormatSpecTemplate_655355_262148_262148,
    args: *const i32,
    args_4: *const [i8; 1],
    args_5: *const [i8; 2],
) -> *mut string {
    AppendPack(
        dst,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 262148, 262148>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_i32(args),
                FormatArgImpl::new_i8_array_ref::<1>(args_4),
                FormatArgImpl::new_i8_array_ref::<2>(args_5),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    )
}

pub unsafe fn StrAppendFormat_i32_const_i8_ptr(
    dst: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 262148>,
    args: *const i32,
    args_4: *const i8,
) -> *mut string {
    AppendPack(
        dst,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 262148>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_const_i8_ptr(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn StrAppendFormat_i32_f64(
    dst: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 0x9fe00>,
    args: *const i32,
    args_4: *const f64,
) -> *mut string {
    AppendPack(
        dst,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 0x9fe00>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_f64(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn StrAppendFormat_usize(
    dst: *mut string,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const usize,
) -> *mut string {
    AppendPack(
        dst,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

/// FPrintF()
///
/// Writes to a file given a format string and zero or more arguments. This
/// function is functionally equivalent to `std::fprintf()` (and type-safe);
/// prefer `absl::FPrintF()` over `std::fprintf()`.
///
/// Example:
///
///   std::string_view s = "Ulaanbaatar";
///   absl::FPrintF(stdout, "The capital of Mongolia is %s", s);
///
///   Outputs: "The capital of Mongolia is Ulaanbaatar"
///
pub unsafe fn FPrintF(output: *mut _IO_FILE, format: *const FormatSpecTemplate) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::Extract_FormatSpecTemplate(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::absl_new_a6873(),
    )
}

pub unsafe fn FPrintF_bool_bool_u32_string_bool(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_655355_655355_4a7f,
    args: *const bool,
    args_4: *const bool,
    args_5: *const u32,
    args_6: *const string,
    args_7: *const bool,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<655355, 655355, 655355, 524292, 655355>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_bool(args),
                FormatArgImpl::new_bool(args_4),
                FormatArgImpl::new_u32(args_5),
                FormatArgImpl::new_string(args_6),
                FormatArgImpl::new_bool(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    )
}

pub unsafe fn FPrintF_i8_array_i32_39d4(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_262148_655355_c9f9,
    args: *const [i8; 55],
    args_4: *const i32,
    args_5: *const basic_string_view<i8, char_traits_i8>,
    args_6: *const i32,
    args_7: *mut i8,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<262148, 655355, 524292, 655355, 262148>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_i8_array_ref::<55>(args),
                FormatArgImpl::new_i32(args_4),
                FormatArgImpl::new_string_view(args_5),
                FormatArgImpl::new_i32(args_6),
                FormatArgImpl::new_i8_ptr(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    )
}

pub unsafe fn FPrintF_const_i8_ptr(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_19611<262148>,
    args: *const i8,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<262148>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn FPrintF_i32_i32_string(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_655355_655355_524292,
    args: *const i32,
    args_4: *const i32,
    args_5: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_i32(args_4), FormatArgImpl::new_string(args_5)]
                as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    )
}

pub unsafe fn FPrintF_i32_i32(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const i32,
    args_4: *const i32,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_i32(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_i32_string_string_view(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_655355_524292_524292,
    args: *const i32,
    args_4: *const string,
    args_5: *const basic_string_view<i8, char_traits_i8>,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_i32(args),
                FormatArgImpl::new_string(args_4),
                FormatArgImpl::new_string_view(args_5),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    )
}

pub unsafe fn FPrintF_i32_string(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>,
    args: *const i32,
    args_4: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_string(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_i32_string_view(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>,
    args: *const i32,
    args_4: *const basic_string_view<i8, char_traits_i8>,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_string_view(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_i32(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const i32,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn FPrintF_isize_isize(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const isize,
    args_4: *const isize,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_isize(args), FormatArgImpl::new_isize(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_isize_string(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>,
    args: *const isize,
    args_4: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_isize(args), FormatArgImpl::new_string(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_isize_usize(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const isize,
    args_4: *const usize,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_isize(args), FormatArgImpl::new_usize(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_MatchKind_string(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 524292>,
    args: Prog_MatchKind,
    args_4: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new(args), FormatArgImpl::new_string(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_string_i32_u32_string_bool(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_524292_655355_777d,
    args: *const string,
    args_4: *const i32,
    args_5: *const u32,
    args_6: *const string,
    args_7: *const bool,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<524292, 655355, 655355, 524292, 655355>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string(args),
                FormatArgImpl::new_i32(args_4),
                FormatArgImpl::new_u32(args_5),
                FormatArgImpl::new_string(args_6),
                FormatArgImpl::new_bool(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    )
}

pub unsafe fn FPrintF_string_string_string_i32_string(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_524292_524292_692d,
    args: *const string,
    args_4: *const string,
    args_5: *const string,
    args_6: *const i32,
    args_7: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<524292, 524292, 524292, 655355, 524292>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string(args),
                FormatArgImpl::new_string(args_4),
                FormatArgImpl::new_string(args_5),
                FormatArgImpl::new_i32(args_6),
                FormatArgImpl::new_string(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    )
}

pub unsafe fn FPrintF_string_string(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 524292>,
    args: *const string,
    args_4: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args), FormatArgImpl::new_string(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_string_string_view(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 524292>,
    args: *const string,
    args_4: *const basic_string_view<i8, char_traits_i8>,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args), FormatArgImpl::new_string_view(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_string_u32(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 655355>,
    args: *const string,
    args_4: *const u32,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args), FormatArgImpl::new_u32(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_string(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_19611<524292>,
    args: *const string,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn FPrintF_string_view_bool_e38c(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_524292_655355_374b,
    args: *const basic_string_view<i8, char_traits_i8>,
    args_4: *const bool,
    args_5: *const bool,
    args_6: *const bool,
    args_7: Prog_MatchKind,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_863f5::<524292, 655355, 655355, 655355, 655355>(
            format,
        ),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string_view(args),
                FormatArgImpl::new_bool(args_4),
                FormatArgImpl::new_bool(args_5),
                FormatArgImpl::new_bool(args_6),
                FormatArgImpl::new(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size_: 5,
        }),
    )
}

pub unsafe fn FPrintF_string_view_f70d(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_524292_524292_655355_655355,
    args: *const basic_string_view<i8, char_traits_i8>,
    args_4: *const basic_string_view<i8, char_traits_i8>,
    args_5: *const bool,
    args_6: *const bool,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<524292, 524292, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string_view(args),
                FormatArgImpl::new_string_view(args_4),
                FormatArgImpl::new_bool(args_5),
                FormatArgImpl::new_bool(args_6),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    )
}

pub unsafe fn FPrintF_string_view(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_19611<524292>,
    args: *const basic_string_view<i8, char_traits_i8>,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string_view(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn FPrintF_usize_usize_3eb7(
    output: *mut _IO_FILE,
    format: *const FormatSpecTemplate_655355_655355_7cc7,
    args: *const usize,
    args_4: *const usize,
    args_5: *const string,
    args_6: *const usize,
    args_7: *const i32,
    args_8: *const usize,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_6767f::<655355, 524292, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_usize(args),
                FormatArgImpl::new_usize(args_4),
                FormatArgImpl::new_string(args_5),
                FormatArgImpl::new_usize(args_6),
                FormatArgImpl::new_i32(args_7),
                FormatArgImpl::new_usize(args_8),
            ] as *const [FormatArgImpl; 6] as *const FormatArgImpl,
            __size_: 6,
        }),
    )
}

pub unsafe fn FPrintF_usize_usize(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const usize,
    args_4: *const usize,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args), FormatArgImpl::new_usize(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn FPrintF_usize(
    output: *mut _IO_FILE,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const usize,
) -> i32 {
    FprintF(
        output,
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

impl FormatRawSink {
    /// Implicitly convert from any type that provides the hook function as
    /// described above.
    #[inline]
    pub unsafe fn new_FormatSink_void(raw: *mut FormatSink) -> Self {
        Self { sink_: FormatRawSinkImpl::new_FormatSink(raw) }
    }

    #[inline]
    pub unsafe fn new_FILESink_void(raw: *mut FILESink) -> Self { Self { sink_: FormatRawSinkImpl::new_FILESink(raw) } }

    #[inline]
    pub unsafe fn new_ostream_void(raw: *mut ostream) -> Self { Self { sink_: FormatRawSinkImpl::new_ostream(raw) } }

    #[inline]
    pub unsafe fn new_string_void(raw: *mut string) -> Self { Self { sink_: FormatRawSinkImpl::new_string(raw) } }
}

/// Format()
///
/// Writes a formatted string to an arbitrary sink object (implementing the
/// `absl::FormatRawSink` interface), using a format string and zero or more
/// additional arguments.
///
/// By default, `std::string`, `std::ostream`, and `absl::Cord` are supported as
/// destination objects. If a `std::string` is used the formatted string is
/// appended to it.
///
/// `absl::Format()` is a generic version of `absl::StrAppendFormat()`, for
/// custom sinks. The format string, like format strings for `StrFormat()`, is
/// checked at compile-time.
///
/// On failure, this function returns `false` and the state of the sink is
/// unspecified.
pub unsafe fn Format(raw_sink: FormatRawSink, format: *const FormatSpecTemplate) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::Extract_FormatSpecTemplate(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::absl_new_a6873(),
    )
}

pub unsafe fn Format_int128(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const int128,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_int128(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_uint128(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const uint128,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_uint128(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_i8_i8(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<0x1fffb, 0x1fffb>,
    args: *const i8,
    args_4: *const i8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<0x1fffb, 0x1fffb>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_e1bfe(args),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_e1bfe(args_4),
            ] as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_i8(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<0x1fffb>,
    args: *const i8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<0x1fffb>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::str_format_internal_new_i8_i8_ref_490_e1bfe(args)] as *const [FormatArgImpl; 1]
                as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_const_i8_ptr_string_view(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<262148, 524292>,
    args: *const i8,
    args_4: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<262148, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args), FormatArgImpl::new_string_view(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_const_i8_ptr(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<262148>,
    args: *const i8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<262148>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_const_i8_ptr(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_f64_f64_f32_f32_9a24(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_654848_654848_7df9,
    args: *const f64,
    args_4: *const f64,
    args_5: *const f32,
    args_6: *const f32,
    args_7: *const f32,
    args_8: *const f32,
    args_9: *const isize,
    args_10: *const isize,
    args_11: *const isize,
    args_12: *const isize,
    args_13: *const i32,
    args_14: *const i32,
    args_15: *const i32,
    args_16: *const i32,
    args_17: *const i32,
    args_18: *const i32,
    args_19: *const i32,
    args_20: *const i32,
    args_21: *const i16,
    args_22: *const i16,
    args_23: *const i16,
    args_24: *const i16,
    args_25: *const i16,
    args_26: *const i16,
    args_27: *const i16,
    args_28: *const i16,
    args_29: *const i16,
    args_30: *const i16,
    args_31: *const i16,
    args_32: *const i16,
    args_33: *const i16,
    args_34: *const i16,
    args_35: *const i16,
    args_36: *const i16,
    args_37: *const i8,
    args_38: *const i8,
    args_39: *const i8,
    args_40: *const i8,
    args_41: *const i8,
    args_42: *const i8,
    args_43: *const i8,
    args_44: *const i8,
    args_45: *const i8,
    args_46: *const i8,
    args_47: *const i8,
    args_48: *const i8,
    args_49: *const i8,
    args_50: *const i8,
    args_51: *const i8,
    args_52: *const i8,
    args_53: *const i8,
    args_54: *const i8,
    args_55: *const i8,
    args_56: *const i8,
    args_57: *const i8,
    args_58: *const i8,
    args_59: *const i8,
    args_60: *const i8,
    args_61: *const i8,
    args_62: *const i8,
    args_63: *const i8,
    args_64: *const i8,
    args_65: *const i8,
    args_66: *const i8,
    args_67: *const i8,
    args_68: *const i8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::Extract_f8eb(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_f64(args),
                FormatArgImpl::new_f64(args_4),
                FormatArgImpl::new_f32(args_5),
                FormatArgImpl::new_f32(args_6),
                FormatArgImpl::new_f32(args_7),
                FormatArgImpl::new_f32(args_8),
                FormatArgImpl::new_isize(args_9),
                FormatArgImpl::new_isize(args_10),
                FormatArgImpl::new_isize(args_11),
                FormatArgImpl::new_isize(args_12),
                FormatArgImpl::new_i32(args_13),
                FormatArgImpl::new_i32(args_14),
                FormatArgImpl::new_i32(args_15),
                FormatArgImpl::new_i32(args_16),
                FormatArgImpl::new_i32(args_17),
                FormatArgImpl::new_i32(args_18),
                FormatArgImpl::new_i32(args_19),
                FormatArgImpl::new_i32(args_20),
                FormatArgImpl::new_i16(args_21),
                FormatArgImpl::new_i16(args_22),
                FormatArgImpl::new_i16(args_23),
                FormatArgImpl::new_i16(args_24),
                FormatArgImpl::new_i16(args_25),
                FormatArgImpl::new_i16(args_26),
                FormatArgImpl::new_i16(args_27),
                FormatArgImpl::new_i16(args_28),
                FormatArgImpl::new_i16(args_29),
                FormatArgImpl::new_i16(args_30),
                FormatArgImpl::new_i16(args_31),
                FormatArgImpl::new_i16(args_32),
                FormatArgImpl::new_i16(args_33),
                FormatArgImpl::new_i16(args_34),
                FormatArgImpl::new_i16(args_35),
                FormatArgImpl::new_i16(args_36),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_37),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_38),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_39),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_40),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_41),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_42),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_43),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_44),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_45),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_46),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_47),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_48),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_49),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_50),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_51),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_52),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_53),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_54),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_55),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_56),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_57),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_58),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_59),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_60),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_61),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_62),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_63),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_64),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_65),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_66),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_67),
                FormatArgImpl::str_format_internal_new_i8_i8_ref_490_96afc(args_68),
            ] as *const [FormatArgImpl; 66] as *const FormatArgImpl,
            __size_: 66,
        }),
    )
}

pub unsafe fn Format_f32_u32(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<0x9fe00, 655355>,
    args: *const f32,
    args_4: *const u32,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<0x9fe00, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_f32(args), FormatArgImpl::new_u32(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_i32_const_i8_ptr(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 262148>,
    args: *const i32,
    args_4: *const i8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 262148>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args), FormatArgImpl::new_const_i8_ptr(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_i32(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const i32,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_i32(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_string_const_i8_ptr_string_view(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_524292_262148_524292,
    args: *const string,
    args_4: *const i8,
    args_5: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<524292, 262148, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string(args),
                FormatArgImpl::new_const_i8_ptr(args_4),
                FormatArgImpl::new_string_view(args_5),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    )
}

pub unsafe fn Format_string_i32_string_string(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_524292_655355_524292_524292,
    args: *const string,
    args_4: *const i32,
    args_5: *const string,
    args_6: *const string,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<524292, 655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string(args),
                FormatArgImpl::new_i32(args_4),
                FormatArgImpl::new_string(args_5),
                FormatArgImpl::new_string(args_6),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    )
}

pub unsafe fn Format_string_string(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 524292>,
    args: *const string,
    args_4: *const string,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args), FormatArgImpl::new_string(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_string_usize(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 655355>,
    args: *const string,
    args_4: *const usize,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args), FormatArgImpl::new_usize(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_string(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524292>,
    args: *const string,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_string_view_401c(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_524292_524292_524292_524292,
    args: *const basic_string_view<i8, char_traits_i8>,
    args_4: *const basic_string_view<i8, char_traits_i8>,
    args_5: *const basic_string_view<i8, char_traits_i8>,
    args_6: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_71a93::<524292, 524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_string_view(args),
                FormatArgImpl::new_string_view(args_4),
                FormatArgImpl::new_string_view(args_5),
                FormatArgImpl::new_string_view(args_6),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size_: 4,
        }),
    )
}

pub unsafe fn Format_string_view_string_view(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<524292, 524292>,
    args: *const basic_string_view<i8, char_traits_i8>,
    args_4: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string_view(args), FormatArgImpl::new_string_view(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_string_view(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524292>,
    args: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_string_view(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_u8_u8(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_9b98b<655355, 655355>,
    args: *const u8,
    args_4: *const u8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_a6987::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_u8(args), FormatArgImpl::new_u8(args_4)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size_: 2,
        }),
    )
}

pub unsafe fn Format_u8(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const u8,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_u8(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_usize_string_view_string_view(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_655355_524292_524292,
    args: *const usize,
    args_4: *const basic_string_view<i8, char_traits_i8>,
    args_5: *const basic_string_view<i8, char_traits_i8>,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<655355, 524292, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_usize(args),
                FormatArgImpl::new_string_view(args_4),
                FormatArgImpl::new_string_view(args_5),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    )
}

pub unsafe fn Format_usize(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const usize,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_DriverActionSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const DriverActionSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_DriverActionSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_EdgeSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const EdgeSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_EdgeSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_ModuleGraphSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const ModuleGraphSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_ModuleGraphSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_SourceModuleSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const SourceModuleSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_SourceModuleSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_StmtSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const StmtSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_StmtSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_ThenExportSpec(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const ThenExportSpec,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_ThenExportSpec(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_Float32(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const Float32,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_Float32(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}

pub unsafe fn Format_Simd128(
    raw_sink: FormatRawSink,
    format: *const str_format_internal_FormatSpecTemplate_19611<524288>,
    args: *const Simd128,
) -> bool {
    FormatUntyped(
        FormatRawSinkImpl::Extract_FormatRawSink(raw_sink),
        *UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<524288>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_Simd128(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    )
}
