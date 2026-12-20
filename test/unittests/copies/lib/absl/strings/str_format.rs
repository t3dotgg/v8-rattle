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

use crate::imports::{append_pack, format_pack, format_untyped, fprint_f};
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3, FormatSpecTemplate4, FormatSpecTemplate655355,
    FormatSpecTemplate655355_262148_524292, FormatSpecTemplate655355_262148_655355_2, FormatSpecTemplate_2,
    UntypedFormatSpecImpl,
};
use crate::lib::absl::strings::internal::str_format::extension::FormatRawSinkImpl;
use crate::lib::absl::strings::str_format::{FormatRawSink, format_conversion_char_set};
use crate::lib::absl::types::span::Span;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate0, FormatSpecTemplate262148, FormatSpecTemplate654848,
};

/// str_format()
///
/// Returns a `string` given a `printf()`-style format string and zero or more
/// additional arguments. Use it as you would `sprintf()`. `str_format()` is the
/// primary formatting function within the `str_format` library, and should be
/// used in most cases where you need type-safe conversion of types into
/// formatted strings.
///
/// The format string generally consists of ordinary character data along with
/// one or more format conversion specifiers (denoted by the `%` character).
/// Ordinary character data is returned unchanged into the result string, while
/// each conversion specification performs a type substitution from
/// `str_format()`'s other arguments. See the comments for `FormatSpec` for full
/// information on the makeup of this format string.
///
/// Example:
///
///   std::string s = absl::str_format(
///       "Welcome to %s, Number %d!", "The Village", 6);
///   EXPECT_EQ("Welcome to The Village, Number 6!", s);
///
/// Returns an empty string in case of error.
pub unsafe fn str_format(ret: *mut string, format: *const FormatSpecTemplate0) {
    format_pack(ret, *UntypedFormatSpecImpl::extract::<FormatSpecTemplate0>(format), <Span<FormatArgImpl>>::new());
}

pub unsafe fn str_format_u8(
    ret: *mut string,
    format: *const FormatSpecTemplate_2<262148, { format_conversion_char_set::V }>,
    args: *const i8,
    args_2: *const i8,
    args_3: *const i8,
    args_4: *const i8,
    args_5: *const i32,
    args_6: *const u8,
    args_7: *const Simd128,
    args_8: *const Simd128,
) {
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_2<262148, { format_conversion_char_set::V }>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::from_str(args_2),
            FormatArgImpl::from_str(args_3),
            FormatArgImpl::from_str(args_4),
            FormatArgImpl::new::<i32>(args_5),
            FormatArgImpl::new::<u8>(args_6),
            FormatArgImpl::new::<Simd128>(args_7),
            FormatArgImpl::new::<Simd128>(args_8),
        ])),
    );
}

pub unsafe fn str_format_simd128(
    ret: *mut string,
    format: *const FormatSpecTemplate262148,
    args: *const i8,
    args_2: *const i8,
    args_3: *const i8,
    args_4: *const Simd128,
    args_5: *const Simd128,
    args_6: *const Simd128,
    args_7: *const Simd128,
    args_8: *const Simd128,
    args_9: *const Simd128,
) {
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate262148>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::from_str(args_2),
            FormatArgImpl::from_str(args_3),
            FormatArgImpl::new::<Simd128>(args_4),
            FormatArgImpl::new::<Simd128>(args_5),
            FormatArgImpl::new::<Simd128>(args_6),
            FormatArgImpl::new::<Simd128>(args_7),
            FormatArgImpl::new::<Simd128>(args_8),
            FormatArgImpl::new::<Simd128>(args_9),
        ])),
    );
}

pub unsafe fn str_format_format_spec_template(
    ret: *mut string,
    format: *const FormatSpecTemplate655355_262148_655355_2,
    args: *const i8,
    args_2: *const u8,
    args_3: *const u8,
    args_4: *const i32,
    args_5: *const i32,
) {
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate655355_262148_655355_2>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::new::<u8>(args_2),
            FormatArgImpl::new::<u8>(args_3),
            FormatArgImpl::new::<i32>(args_4),
            FormatArgImpl::new::<i32>(args_5),
        ])),
    );
}

pub unsafe fn str_format_float32(
    ret: *mut string,
    format: *const FormatSpecTemplate3<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>,
    args: *const i8,
    args_2: *const Float32,
    args_3: *const Float32,
) {
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<
            FormatSpecTemplate3<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>,
        >(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::new::<Float32>(args_2),
            FormatArgImpl::new::<Float32>(args_3),
        ])),
    );
}

pub unsafe fn str_format_str(
    ret: *mut string,
    format: *const FormatSpecTemplate4<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>,
    args: *const i8,
    args_2: *const Simd128,
    args_3: *const Simd128,
    args_4: *const Simd128,
) {
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<
            FormatSpecTemplate4<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>,
        >(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::new::<Simd128>(args_2),
            FormatArgImpl::new::<Simd128>(args_3),
            FormatArgImpl::new::<Simd128>(args_4),
        ])),
    );
}

/// str_append_format()
///
/// Appends to a `dst` string given a format string, and zero or more additional
/// arguments, returning `*dst` as a convenience for chaining purposes. Appends
/// nothing in case of error (but possibly alters its capacity).
///
/// Example:
///
///   std::string orig("For example PI is approximately ");
///   std::cout << str_append_format(&orig, "%12.6f", 3.14);
pub unsafe fn str_append_format_i8(
    dst: *mut string,
    format: *const FormatSpecTemplate3<655355, 262148, 262148>,
    args: *const i32,
    args_2: *const [i8; 1],
    args_3: *const [i8; 2],
) -> *mut string {
    append_pack(
        dst,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate3<655355, 262148, 262148>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<i32>(args),
            FormatArgImpl::from_i8_array::<1>(args_2),
            FormatArgImpl::from_i8_array::<2>(args_3),
        ])),
    )
}

pub unsafe fn str_append_format_str(
    dst: *mut string,
    format: *const FormatSpecTemplate2<655355, 262148>,
    args: *const i32,
    args_2: *const i8,
) -> *mut string {
    append_pack(
        dst,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate2<655355, 262148>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<i32>(args),
            FormatArgImpl::from_str(args_2),
        ])),
    )
}

pub unsafe fn str_append_format_f64(
    dst: *mut string,
    format: *const FormatSpecTemplate2<655355, 0x9fe00>,
    args: *const i32,
    args_2: *const f64,
) -> *mut string {
    append_pack(
        dst,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate2<655355, 0x9fe00>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<i32>(args),
            FormatArgImpl::new::<f64>(args_2),
        ])),
    )
}

/// f_print_f()
///
/// Writes to a file given a format string and zero or more arguments. This
/// function is functionally equivalent to `std::fprintf()` (and type-safe);
/// prefer `absl::f_print_f()` over `std::fprintf()`.
///
/// Example:
///
///   std::string_view s = "Ulaanbaatar";
///   absl::f_print_f(stdout, "The capital of Mongolia is %s", s);
///
///   Outputs: "The capital of Mongolia is Ulaanbaatar"
pub unsafe fn f_print_f_io_file(output: *mut IOFILE, format: *const FormatSpecTemplate0) -> i32 {
    fprint_f(output, *UntypedFormatSpecImpl::extract::<FormatSpecTemplate0>(format), <Span<FormatArgImpl>>::new())
}

pub unsafe fn f_print_f_i8(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate655355_262148_524292,
    args: *const [i8; 55],
    args_2: *const i32,
    args_3: *const string_view,
    args_4: *const i32,
    args_5: *mut i8,
) -> i32 {
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate655355_262148_524292>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_i8_array::<55>(args),
            FormatArgImpl::new::<i32>(args_2),
            FormatArgImpl::new::<string_view>(args_3),
            FormatArgImpl::new::<i32>(args_4),
            FormatArgImpl::from_i8_ptr(args_5),
        ])),
    )
}

pub unsafe fn f_print_f_str(output: *mut IOFILE, format: *const FormatSpecTemplate<262148>, args: *const i8) -> i32 {
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<262148>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[FormatArgImpl::from_str(args)])),
    )
}

pub unsafe fn f_print_f_string_view(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate4<524292, 524292, 655355>,
    args: *const string_view,
    args_2: *const string_view,
    args_3: *const bool,
    args_4: *const bool,
) -> i32 {
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate4<524292, 524292, 655355>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<string_view>(args),
            FormatArgImpl::new::<string_view>(args_2),
            FormatArgImpl::new::<bool>(args_3),
            FormatArgImpl::new::<bool>(args_4),
        ])),
    )
}

pub unsafe fn f_print_f_usize(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate655355<655355, 524292, 655355>,
    args: *const usize,
    args_2: *const usize,
    args_3: *const string,
    args_4: *const usize,
    args_5: *const i32,
    args_6: *const usize,
) -> i32 {
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate655355<655355, 524292, 655355>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<usize>(args),
            FormatArgImpl::new::<usize>(args_2),
            FormatArgImpl::new::<string>(args_3),
            FormatArgImpl::new::<usize>(args_4),
            FormatArgImpl::new::<i32>(args_5),
            FormatArgImpl::new::<usize>(args_6),
        ])),
    )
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
/// `absl::Format()` is a generic version of `absl::str_append_format()`, for
/// custom sinks. The format string, like format strings for `str_format()`, is
/// checked at compile-time.
///
/// On failure, this function returns `false` and the state of the sink is
/// unspecified.
pub unsafe fn format_format_raw_sink(raw_sink: FormatRawSink, format: *const FormatSpecTemplate0) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate0>(format),
        <Span<FormatArgImpl>>::new(),
    )
}

pub unsafe fn format_str_string_view(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate2<262148, 524292>,
    args: *const i8,
    args_2: *const string_view,
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate2<262148, 524292>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_str(args),
            FormatArgImpl::new::<string_view>(args_2),
        ])),
    )
}

pub unsafe fn format_str_format_raw_sink(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate<262148>,
    args: *const i8,
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<262148>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[FormatArgImpl::from_str(args)])),
    )
}

pub unsafe fn format_f64(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate654848,
    args: *const f64,
    args_2: *const f64,
    args_3: *const f32,
    args_4: *const f32,
    args_5: *const f32,
    args_6: *const f32,
    args_7: *const isize,
    args_8: *const isize,
    args_9: *const isize,
    args_10: *const isize,
    args_11: *const i32,
    args_12: *const i32,
    args_13: *const i32,
    args_14: *const i32,
    args_15: *const i32,
    args_16: *const i32,
    args_17: *const i32,
    args_18: *const i32,
    args_19: *const i16,
    args_20: *const i16,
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
    args_35: *const i8,
    args_36: *const i8,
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
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate654848>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<f64>(args),
            FormatArgImpl::new::<f64>(args_2),
            FormatArgImpl::new::<f32>(args_3),
            FormatArgImpl::new::<f32>(args_4),
            FormatArgImpl::new::<f32>(args_5),
            FormatArgImpl::new::<f32>(args_6),
            FormatArgImpl::new::<isize>(args_7),
            FormatArgImpl::new::<isize>(args_8),
            FormatArgImpl::new::<isize>(args_9),
            FormatArgImpl::new::<isize>(args_10),
            FormatArgImpl::new::<i32>(args_11),
            FormatArgImpl::new::<i32>(args_12),
            FormatArgImpl::new::<i32>(args_13),
            FormatArgImpl::new::<i32>(args_14),
            FormatArgImpl::new::<i32>(args_15),
            FormatArgImpl::new::<i32>(args_16),
            FormatArgImpl::new::<i32>(args_17),
            FormatArgImpl::new::<i32>(args_18),
            FormatArgImpl::new::<i16>(args_19),
            FormatArgImpl::new::<i16>(args_20),
            FormatArgImpl::new::<i16>(args_21),
            FormatArgImpl::new::<i16>(args_22),
            FormatArgImpl::new::<i16>(args_23),
            FormatArgImpl::new::<i16>(args_24),
            FormatArgImpl::new::<i16>(args_25),
            FormatArgImpl::new::<i16>(args_26),
            FormatArgImpl::new::<i16>(args_27),
            FormatArgImpl::new::<i16>(args_28),
            FormatArgImpl::new::<i16>(args_29),
            FormatArgImpl::new::<i16>(args_30),
            FormatArgImpl::new::<i16>(args_31),
            FormatArgImpl::new::<i16>(args_32),
            FormatArgImpl::new::<i16>(args_33),
            FormatArgImpl::new::<i16>(args_34),
            FormatArgImpl::from_i8(args_35),
            FormatArgImpl::from_i8(args_36),
            FormatArgImpl::from_i8(args_37),
            FormatArgImpl::from_i8(args_38),
            FormatArgImpl::from_i8(args_39),
            FormatArgImpl::from_i8(args_40),
            FormatArgImpl::from_i8(args_41),
            FormatArgImpl::from_i8(args_42),
            FormatArgImpl::from_i8(args_43),
            FormatArgImpl::from_i8(args_44),
            FormatArgImpl::from_i8(args_45),
            FormatArgImpl::from_i8(args_46),
            FormatArgImpl::from_i8(args_47),
            FormatArgImpl::from_i8(args_48),
            FormatArgImpl::from_i8(args_49),
            FormatArgImpl::from_i8(args_50),
            FormatArgImpl::from_i8(args_51),
            FormatArgImpl::from_i8(args_52),
            FormatArgImpl::from_i8(args_53),
            FormatArgImpl::from_i8(args_54),
            FormatArgImpl::from_i8(args_55),
            FormatArgImpl::from_i8(args_56),
            FormatArgImpl::from_i8(args_57),
            FormatArgImpl::from_i8(args_58),
            FormatArgImpl::from_i8(args_59),
            FormatArgImpl::from_i8(args_60),
            FormatArgImpl::from_i8(args_61),
            FormatArgImpl::from_i8(args_62),
            FormatArgImpl::from_i8(args_63),
            FormatArgImpl::from_i8(args_64),
            FormatArgImpl::from_i8(args_65),
            FormatArgImpl::from_i8(args_66),
        ])),
    )
}

pub unsafe fn format_i32(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate2<655355, 262148>,
    args: *const i32,
    args_2: *const i8,
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate2<655355, 262148>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<i32>(args),
            FormatArgImpl::from_str(args_2),
        ])),
    )
}

pub unsafe fn format_string(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate3<524292, 262148, 524292>,
    args: *const string,
    args_2: *const i8,
    args_3: *const string_view,
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate3<524292, 262148, 524292>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<string>(args),
            FormatArgImpl::from_str(args_2),
            FormatArgImpl::new::<string_view>(args_3),
        ])),
    )
}

pub unsafe fn format_usize(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate3<655355, 524292, 524292>,
    args: *const usize,
    args_2: *const string_view,
    args_3: *const string_view,
) -> bool {
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate3<655355, 524292, 524292>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new::<usize>(args),
            FormatArgImpl::new::<string_view>(args_2),
            FormatArgImpl::new::<string_view>(args_3),
        ])),
    )
}
