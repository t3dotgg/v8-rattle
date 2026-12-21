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
    FormatSpecTemplate655355_786440, FormatSpecTemplate655355_917503_2, FormatSpecTemplate_2, UntypedFormatSpecImpl,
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
use crate::third_party::re2::src::re2::dfa::DFAState;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn str_format(ret: Ptr<string>, format: Ptr<FormatSpecTemplate0>) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_11(format)),
        rt::same_bytes(Span::<FormatArgImpl>::new()),
    );
}

pub unsafe fn str_format_str_str(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate_2<262148, { format_conversion_char_set::V }>>,
    args: Ptr<i8>,
    args_2: Ptr<i8>,
    args_3: Ptr<i8>,
    args_4: Ptr<i8>,
    args_5: Ptr<i32>,
    args_6: Ptr<u8>,
    args_7: Ptr<Simd128>,
    args_8: Ptr<Simd128>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_6(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new_2(args_2),
            FormatArgImpl::new_2(args_3),
            FormatArgImpl::new_2(args_4),
            FormatArgImpl::new(args_5),
            FormatArgImpl::new(args_6),
            FormatArgImpl::new(args_7),
            FormatArgImpl::new(args_8),
        ]))),
    );
}

pub unsafe fn str_format_str_simd128(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate262148>,
    args: Ptr<i8>,
    args_2: Ptr<i8>,
    args_3: Ptr<i8>,
    args_4: Ptr<Simd128>,
    args_5: Ptr<Simd128>,
    args_6: Ptr<Simd128>,
    args_7: Ptr<Simd128>,
    args_8: Ptr<Simd128>,
    args_9: Ptr<Simd128>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_8(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new_2(args_2),
            FormatArgImpl::new_2(args_3),
            FormatArgImpl::new(args_4),
            FormatArgImpl::new(args_5),
            FormatArgImpl::new(args_6),
            FormatArgImpl::new(args_7),
            FormatArgImpl::new(args_8),
            FormatArgImpl::new(args_9),
        ]))),
    );
}

pub unsafe fn str_format_u8(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate655355_917503_2>,
    args: Ptr<i8>,
    args_2: Ptr<u8>,
    args_3: Ptr<u8>,
    args_4: Ptr<i32>,
    args_5: Ptr<i32>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_5(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
            FormatArgImpl::new(args_5),
        ]))),
    );
}

pub unsafe fn str_format_float32(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate3<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>>,
    args: Ptr<i8>,
    args_2: Ptr<Float32>,
    args_3: Ptr<Float32>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_3(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
        ]))),
    );
}

pub unsafe fn str_format_simd128(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate4<262148, { format_conversion_char_set::V }, { format_conversion_char_set::V }>>,
    args: Ptr<i8>,
    args_2: Ptr<Simd128>,
    args_3: Ptr<Simd128>,
    args_4: Ptr<Simd128>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_4(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
        ]))),
    );
}

pub unsafe fn str_format_format_spec_template(
    ret: Ptr<string>,
    format: Ptr<FormatSpecTemplate<{ format_conversion_char_set::P }>>,
    args: Ptr<DFAState>,
) {
    format_pack(
        ret.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_2(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[FormatArgImpl::from_dfa_state(args)]))),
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
    dst: Ptr<string>,
    format: Ptr<FormatSpecTemplate3<655355, 262148, 262148>>,
    args: Ptr<i32>,
    args_2: Ptr<[i8; 1]>,
    args_3: Ptr<[i8; 2]>,
) -> Ptr<string> {
    Ptr::new(append_pack(
        dst.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_3(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::from_i8_array(args_2),
            FormatArgImpl::from_i8_array(args_3),
        ]))),
    ))
}

pub unsafe fn str_append_format_str(
    dst: Ptr<string>,
    format: Ptr<FormatSpecTemplate2<655355, 262148>>,
    args: Ptr<i32>,
    args_2: Ptr<i8>,
) -> Ptr<string> {
    Ptr::new(append_pack(
        dst.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new_2(args_2),
        ]))),
    ))
}

pub unsafe fn str_append_format_f64(
    dst: Ptr<string>,
    format: Ptr<FormatSpecTemplate2<655355, 0x9fe00>>,
    args: Ptr<i32>,
    args_2: Ptr<f64>,
) -> Ptr<string> {
    Ptr::new(append_pack(
        dst.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new(args_2),
        ]))),
    ))
}

/// fprintf()
///
/// Writes to a file given a format string and zero or more arguments. This
/// function is functionally equivalent to `std::fprintf()` (and type-safe);
/// prefer `absl::fprintf()` over `std::fprintf()`.
///
/// Example:
///
///   std::string_view s = "Ulaanbaatar";
///   absl::fprintf(stdout, "The capital of Mongolia is %s", s);
///
///   Outputs: "The capital of Mongolia is Ulaanbaatar"
pub unsafe fn fprintf_io_file(output: Ptr<IOFILE>, format: Ptr<FormatSpecTemplate0>) -> i32 {
    fprint_f(
        output.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_11(format)),
        rt::same_bytes(Span::<FormatArgImpl>::new()),
    )
}

pub unsafe fn fprintf_i8(
    output: Ptr<IOFILE>,
    format: Ptr<FormatSpecTemplate655355_786440>,
    args: Ptr<[i8; 55]>,
    args_2: Ptr<i32>,
    args_3: Ptr<string_view>,
    args_4: Ptr<i32>,
    args_5: Ptr<i8>,
) -> i32 {
    fprint_f(
        output.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_5(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::from_i8_array(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
            FormatArgImpl::new_2(args_5),
        ]))),
    )
}

pub unsafe fn fprintf_str(output: Ptr<IOFILE>, format: Ptr<FormatSpecTemplate<262148>>, args: Ptr<i8>) -> i32 {
    fprint_f(
        output.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_2(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[FormatArgImpl::new_2(args)]))),
    )
}

pub unsafe fn fprintf_string_view(
    output: Ptr<IOFILE>,
    format: Ptr<FormatSpecTemplate4<524292, 524292, 655355>>,
    args: Ptr<string_view>,
    args_2: Ptr<string_view>,
    args_3: Ptr<bool>,
    args_4: Ptr<bool>,
) -> i32 {
    fprint_f(
        output.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_4(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
        ]))),
    )
}

pub unsafe fn fprintf_usize(
    output: Ptr<IOFILE>,
    format: Ptr<FormatSpecTemplate655355<655355, 524292, 655355>>,
    args: Ptr<usize>,
    args_2: Ptr<usize>,
    args_3: Ptr<string>,
    args_4: Ptr<usize>,
    args_5: Ptr<i32>,
    args_6: Ptr<usize>,
) -> i32 {
    fprint_f(
        output.raw(),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_7(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
            FormatArgImpl::new(args_5),
            FormatArgImpl::new(args_6),
        ]))),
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
pub unsafe fn format_format_raw_sink(raw_sink: FormatRawSink, format: Ptr<FormatSpecTemplate0>) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_11(format)),
        rt::same_bytes(Span::<FormatArgImpl>::new()),
    )
}

pub unsafe fn format_str_string_view(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate2<262148, 524292>>,
    args: Ptr<i8>,
    args_2: Ptr<string_view>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new_2(args),
            FormatArgImpl::new(args_2),
        ]))),
    )
}

pub unsafe fn format_str_format_raw_sink(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate<262148>>,
    args: Ptr<i8>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_2(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[FormatArgImpl::new_2(args)]))),
    )
}

pub unsafe fn format_f64(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate654848>,
    args: Ptr<f64>,
    args_2: Ptr<f64>,
    args_3: Ptr<f32>,
    args_4: Ptr<f32>,
    args_5: Ptr<f32>,
    args_6: Ptr<f32>,
    args_7: Ptr<isize>,
    args_8: Ptr<isize>,
    args_9: Ptr<isize>,
    args_10: Ptr<isize>,
    args_11: Ptr<i32>,
    args_12: Ptr<i32>,
    args_13: Ptr<i32>,
    args_14: Ptr<i32>,
    args_15: Ptr<i32>,
    args_16: Ptr<i32>,
    args_17: Ptr<i32>,
    args_18: Ptr<i32>,
    args_19: Ptr<i16>,
    args_20: Ptr<i16>,
    args_21: Ptr<i16>,
    args_22: Ptr<i16>,
    args_23: Ptr<i16>,
    args_24: Ptr<i16>,
    args_25: Ptr<i16>,
    args_26: Ptr<i16>,
    args_27: Ptr<i16>,
    args_28: Ptr<i16>,
    args_29: Ptr<i16>,
    args_30: Ptr<i16>,
    args_31: Ptr<i16>,
    args_32: Ptr<i16>,
    args_33: Ptr<i16>,
    args_34: Ptr<i16>,
    args_35: Ptr<i8>,
    args_36: Ptr<i8>,
    args_37: Ptr<i8>,
    args_38: Ptr<i8>,
    args_39: Ptr<i8>,
    args_40: Ptr<i8>,
    args_41: Ptr<i8>,
    args_42: Ptr<i8>,
    args_43: Ptr<i8>,
    args_44: Ptr<i8>,
    args_45: Ptr<i8>,
    args_46: Ptr<i8>,
    args_47: Ptr<i8>,
    args_48: Ptr<i8>,
    args_49: Ptr<i8>,
    args_50: Ptr<i8>,
    args_51: Ptr<i8>,
    args_52: Ptr<i8>,
    args_53: Ptr<i8>,
    args_54: Ptr<i8>,
    args_55: Ptr<i8>,
    args_56: Ptr<i8>,
    args_57: Ptr<i8>,
    args_58: Ptr<i8>,
    args_59: Ptr<i8>,
    args_60: Ptr<i8>,
    args_61: Ptr<i8>,
    args_62: Ptr<i8>,
    args_63: Ptr<i8>,
    args_64: Ptr<i8>,
    args_65: Ptr<i8>,
    args_66: Ptr<i8>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_10(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
            FormatArgImpl::new(args_4),
            FormatArgImpl::new(args_5),
            FormatArgImpl::new(args_6),
            FormatArgImpl::new(args_7),
            FormatArgImpl::new(args_8),
            FormatArgImpl::new(args_9),
            FormatArgImpl::new(args_10),
            FormatArgImpl::new(args_11),
            FormatArgImpl::new(args_12),
            FormatArgImpl::new(args_13),
            FormatArgImpl::new(args_14),
            FormatArgImpl::new(args_15),
            FormatArgImpl::new(args_16),
            FormatArgImpl::new(args_17),
            FormatArgImpl::new(args_18),
            FormatArgImpl::new(args_19),
            FormatArgImpl::new(args_20),
            FormatArgImpl::new(args_21),
            FormatArgImpl::new(args_22),
            FormatArgImpl::new(args_23),
            FormatArgImpl::new(args_24),
            FormatArgImpl::new(args_25),
            FormatArgImpl::new(args_26),
            FormatArgImpl::new(args_27),
            FormatArgImpl::new(args_28),
            FormatArgImpl::new(args_29),
            FormatArgImpl::new(args_30),
            FormatArgImpl::new(args_31),
            FormatArgImpl::new(args_32),
            FormatArgImpl::new(args_33),
            FormatArgImpl::new(args_34),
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
        ]))),
    )
}

pub unsafe fn format_i32(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate2<655355, 262148>>,
    args: Ptr<i32>,
    args_2: Ptr<i8>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new_2(args_2),
        ]))),
    )
}

pub unsafe fn format_string(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate3<524292, 262148, 524292>>,
    args: Ptr<string>,
    args_2: Ptr<i8>,
    args_3: Ptr<string_view>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_3(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new_2(args_2),
            FormatArgImpl::new(args_3),
        ]))),
    )
}

pub unsafe fn format_usize(
    raw_sink: FormatRawSink,
    format: Ptr<FormatSpecTemplate3<655355, 524292, 524292>>,
    args: Ptr<usize>,
    args_2: Ptr<string_view>,
    args_3: Ptr<string_view>,
) -> bool {
    format_untyped(
        rt::same_bytes(FormatRawSinkImpl::extract(raw_sink)),
        rt::same_bytes(*UntypedFormatSpecImpl::extract_3(format)),
        rt::same_bytes(Span::from_initializer_list(initializer_list::of(&[
            FormatArgImpl::new(args),
            FormatArgImpl::new(args_2),
            FormatArgImpl::new(args_3),
        ]))),
    )
}
