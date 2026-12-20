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

use crate::lib::absl::strings::internal::str_format::extension;
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init, New};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate262148_655355_262148, FormatSpecTemplate262148_655355_655355,
    FormatSpecTemplate655355_2, FormatSpecTemplate655355_655355_2, FormatSpecTemplate_2, FormatSpecTemplate_3,
    FormatSpecTemplate_4, FormatSpecTemplate_5, Streamable, UntypedFormatSpecImpl,
};
use crate::lib::absl::strings::internal::str_format::extension::{FormatRawSinkImpl, FormatSinkImpl};
use crate::lib::absl::types::span::Span;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
#[cfg(feature = "unittests")]
use crate::imports::{append_pack, format_pack, format_untyped, fprint_f};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::AbslFormatFlush;

/// UntypedFormatSpec
///
/// A type-erased class that can be used directly within untyped API entry
/// points. An `UntypedFormatSpec` is specifically used as an argument to
/// `format_untyped()`.
///
/// Example:
///
///   absl::UntypedFormatSpec format("%d");
///   std::string out;
///   CHECK(absl::format_untyped(&out, format, {absl::FormatArg(1)}));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpec {
    pub spec_: UntypedFormatSpecImpl,
}

impl UntypedFormatSpec {
    #[inline]
    pub unsafe fn new(s: basic_string_view<i8, CharTraitsI8>) -> Self { Self { spec_: UntypedFormatSpecImpl::new(s) } }
}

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
#[cfg(feature = "unittests")]
pub unsafe fn str_format_str<const N: usize, Args1: Copy>(
    ret: *mut basic_string<i8>,
    format: *const FormatSpecTemplate_2<262148, N>,
    args: *const i8,
    args_3: *const Args1,
) where
    FormatArgImpl: Init<Args1>,
{
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_2<262148, N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::from_str(args), FormatArgImpl::new::<Args1>(args_3)] as *const [FormatArgImpl; 2]
                as *const FormatArgImpl,
            __size: 2,
        }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn str_format<const N: usize, T: Copy, Args0: Copy>(
    ret: *mut basic_string<i8>,
    format: *const FormatSpecTemplate<N>,
    args: T,
) where
    FormatArgImpl: New<T, Args0>,
{
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[<FormatArgImpl as New<T, Args0>>::new(args)] as *const [FormatArgImpl; 1]
                as *const FormatArgImpl,
            __size: 1,
        }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn str_format_3<const N: usize, const M: usize, Args0: Copy, Args1: Copy>(
    ret: *mut basic_string<i8>,
    format: *const FormatSpecTemplate_2<N, M>,
    args: *const Args0,
    args_3: *const Args1,
) where
    FormatArgImpl: Init<Args0> + Init<Args1>,
{
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_2<N, M>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<Args0>(args), FormatArgImpl::new::<Args1>(args_3)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size: 2,
        }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn str_format_format_spec_template<Args2: Copy>(
    ret: *mut basic_string<i8>,
    format: *const FormatSpecTemplate655355_655355_2,
    args: *const i32,
    args_3: *const i32,
    args_4: *const Args2,
) where
    FormatArgImpl: Init<Args2>,
{
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate655355_655355_2>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<i32>(args),
                FormatArgImpl::new::<i32>(args_3),
                FormatArgImpl::new::<Args2>(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size: 3,
        }),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn str_format_2<const N: usize, Args0: Copy, Args1: Copy>(
    ret: *mut basic_string<i8>,
    format: *const FormatSpecTemplate_4<N, N, N>,
    args: *const Args0,
    args_3: *const Args1,
    args_4: *const Args1,
    args_5: *const Args0,
) where
    FormatArgImpl: Init<Args0> + Init<Args1>,
{
    format_pack(
        ret,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_4<N, N, N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<Args0>(args),
                FormatArgImpl::new::<Args1>(args_3),
                FormatArgImpl::new::<Args1>(args_4),
                FormatArgImpl::new::<Args0>(args_5),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size: 4,
        }),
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
#[cfg(feature = "unittests")]
pub unsafe fn str_append_format<const N: usize, Args0: Copy>(
    dst: *mut basic_string<i8>,
    format: *const FormatSpecTemplate<N>,
    args: *const Args0,
) -> *mut basic_string<i8>
where
    FormatArgImpl: Init<Args0>,
{
    append_pack(
        dst,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<Args0>(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size: 1,
        }),
    )
}

/// stream_format()
///
/// Writes to an output stream given a format string and zero or more arguments,
/// generally in a manner that is more efficient than streaming the result of
/// `absl::str_format()`. The returned object must be streamed before the full
/// expression ends.
///
/// Example:
///
///   std::cout << stream_format("%12.6f", 3.14);
pub unsafe fn stream_format<const N: usize, Args1: Copy, Args2: Copy>(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_3<262148, N, 655355>,
    args: *const i8,
    args_3: *const Args1,
    args_4: *const Args2,
) where
    FormatArgImpl: Init<Args1> + Init<Args2>,
{
    Streamable::construct(
        ret,
        UntypedFormatSpecImpl::extract::<FormatSpecTemplate_3<262148, N, 655355>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::from_str(args),
                FormatArgImpl::new::<Args1>(args_3),
                FormatArgImpl::new::<Args2>(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size: 3,
        }),
    );
}

pub unsafe fn stream_format_string(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate262148_655355_262148,
    args: *const i8,
    args_3: *const i32,
    args_4: *const i32,
    args_5: *const i8,
    args_6: *const u32,
    args_7: *const basic_string<i8>,
) {
    Streamable::construct(
        ret,
        UntypedFormatSpecImpl::extract::<FormatSpecTemplate262148_655355_262148>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::from_str(args),
                FormatArgImpl::new::<i32>(args_3),
                FormatArgImpl::new::<i32>(args_4),
                FormatArgImpl::from_str(args_5),
                FormatArgImpl::new::<u32>(args_6),
                FormatArgImpl::new::<basic_string<i8>>(args_7),
            ] as *const [FormatArgImpl; 6] as *const FormatArgImpl,
            __size: 6,
        }),
    );
}

pub unsafe fn stream_format_i8(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate262148_655355_655355,
    args: *const i8,
    args_3: *const i32,
    args_4: *const i32,
    args_5: *const u32,
    args_6: *const i8,
    args_7: *const [i8; 5],
    args_8: *const usize,
) {
    Streamable::construct(
        ret,
        UntypedFormatSpecImpl::extract::<FormatSpecTemplate262148_655355_655355>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::from_str(args),
                FormatArgImpl::new::<i32>(args_3),
                FormatArgImpl::new::<i32>(args_4),
                FormatArgImpl::new::<u32>(args_5),
                FormatArgImpl::from_str(args_6),
                FormatArgImpl::from_i8_array::<5>(args_7),
                FormatArgImpl::new::<usize>(args_8),
            ] as *const [FormatArgImpl; 7] as *const FormatArgImpl,
            __size: 7,
        }),
    );
}

pub unsafe fn stream_format_u32(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate655355_2<655355, 655355>,
    args: *const u32,
    args_3: *const u32,
    args_4: *const u32,
    args_5: *const u32,
    args_6: *const u32,
    args_7: *const u32,
    args_8: *const u32,
    args_9: *const u32,
) {
    Streamable::construct(
        ret,
        UntypedFormatSpecImpl::extract::<FormatSpecTemplate655355_2<655355, 655355>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<u32>(args),
                FormatArgImpl::new::<u32>(args_3),
                FormatArgImpl::new::<u32>(args_4),
                FormatArgImpl::new::<u32>(args_5),
                FormatArgImpl::new::<u32>(args_6),
                FormatArgImpl::new::<u32>(args_7),
                FormatArgImpl::new::<u32>(args_8),
                FormatArgImpl::new::<u32>(args_9),
            ] as *const [FormatArgImpl; 8] as *const FormatArgImpl,
            __size: 8,
        }),
    );
}

pub unsafe fn stream_format_2(ret: *mut Streamable, format: *const FormatSpecTemplate<655355>, args: *const usize) {
    Streamable::construct(
        ret,
        UntypedFormatSpecImpl::extract::<FormatSpecTemplate<655355>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<usize>(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size: 1,
        }),
    );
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
///
#[cfg(feature = "unittests")]
pub unsafe fn f_print_f_2<
    const N: usize,
    const M: usize,
    const K: usize,
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
    Args4: Copy,
>(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate_5<N, M, M, K, M>,
    args: *const Args0,
    args_4: *const Args1,
    args_5: *const Args2,
    args_6: *const Args3,
    args_7: T,
) -> i32
where
    FormatArgImpl: Init<Args0> + Init<Args1> + Init<Args2> + Init<Args3> + New<T, Args4>,
{
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_5<N, M, M, K, M>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<Args0>(args),
                FormatArgImpl::new::<Args1>(args_4),
                FormatArgImpl::new::<Args2>(args_5),
                FormatArgImpl::new::<Args3>(args_6),
                <FormatArgImpl as New<T, Args4>>::new(args_7),
            ] as *const [FormatArgImpl; 5] as *const FormatArgImpl,
            __size: 5,
        }),
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn f_print_f_io_file<const N: usize, Args1: Copy, Args2: Copy>(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate_3<655355, N, 524292>,
    args: *const i32,
    args_4: *const Args1,
    args_5: *const Args2,
) -> i32
where
    FormatArgImpl: Init<Args1> + Init<Args2>,
{
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_3<655355, N, 524292>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<i32>(args),
                FormatArgImpl::new::<Args1>(args_4),
                FormatArgImpl::new::<Args2>(args_5),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size: 3,
        }),
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn f_print_f_format_spec_template<const N: usize, const M: usize, T: Copy, Args1: Copy, Args0: Copy>(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate_2<N, M>,
    args: T,
    args_4: *const Args1,
) -> i32
where
    FormatArgImpl: New<T, Args0> + Init<Args1>,
{
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_2<N, M>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[<FormatArgImpl as New<T, Args0>>::new(args), FormatArgImpl::new::<Args1>(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size: 2,
        }),
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn f_print_f<const N: usize, Args0: Copy>(
    output: *mut IOFILE,
    format: *const FormatSpecTemplate<N>,
    args: *const Args0,
) -> i32
where
    FormatArgImpl: Init<Args0>,
{
    fprint_f(
        output,
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<Args0>(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size: 1,
        }),
    )
}

// -----------------------------------------------------------------------------
// Custom Output Formatting Functions
// -----------------------------------------------------------------------------

/// FormatRawSink
///
/// FormatRawSink is a type erased wrapper around arbitrary sink objects
/// specifically used as an argument to `Format()`.
///
/// All the object has to do define an overload of `AbslFormatFlush()` for the
/// sink, usually by adding a ADL-based free function in the same namespace as
/// the sink:
///
///   void AbslFormatFlush(MySink* dest, absl::string_view part);
///
/// where `dest` is the pointer passed to `absl::Format()`. The function should
/// append `part` to `dest`.
///
/// FormatRawSink does not own the passed sink object. The passed object must
/// outlive the FormatRawSink.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatRawSink {
    pub sink: FormatRawSinkImpl,
}

impl FormatRawSink {
    /// Implicitly convert from any type that provides the hook function as
    /// described above.
    #[inline]
    pub unsafe fn new<T: Copy>(raw: *mut T) -> Self
    where
        FormatRawSinkImpl: extension::New<T>,
    {
        Self { sink: <FormatRawSinkImpl as extension::New<T>>::new(raw) }
    }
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
#[cfg(feature = "unittests")]
pub unsafe fn format<const N: usize, Args0: Copy>(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate<N>,
    args: *const Args0,
) -> bool
where
    FormatArgImpl: Init<Args0>,
{
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate<N>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<Args0>(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size: 1,
        }),
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn format_format_raw_sink<const N: usize, const M: usize, Args0: Copy, Args1: Copy>(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_2<N, M>,
    args: *const Args0,
    args_4: *const Args1,
) -> bool
where
    FormatArgImpl: Init<Args0> + Init<Args1>,
{
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_2<N, M>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[FormatArgImpl::new::<Args0>(args), FormatArgImpl::new::<Args1>(args_4)]
                as *const [FormatArgImpl; 2] as *const FormatArgImpl,
            __size: 2,
        }),
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn format_2<const N: usize, Args0: Copy, Args1: Copy>(
    raw_sink: FormatRawSink,
    format: *const FormatSpecTemplate_4<524292, N, 524292>,
    args: *const Args0,
    args_4: *const Args1,
    args_5: *const Args0,
    args_6: *const Args0,
) -> bool
where
    FormatArgImpl: Init<Args0> + Init<Args1>,
{
    format_untyped(
        FormatRawSinkImpl::extract(raw_sink),
        *UntypedFormatSpecImpl::extract::<FormatSpecTemplate_4<524292, N, 524292>>(format),
        <Span<FormatArgImpl>>::from_initializer_list(initializer_list::<FormatArgImpl> {
            __begin: &[
                FormatArgImpl::new::<Args0>(args),
                FormatArgImpl::new::<Args1>(args_4),
                FormatArgImpl::new::<Args0>(args_5),
                FormatArgImpl::new::<Args0>(args_6),
            ] as *const [FormatArgImpl; 4] as *const FormatArgImpl,
            __size: 4,
        }),
    )
}

// ------------------------------------------------------------------------------
// str_format Extensions
// ------------------------------------------------------------------------------
//
// AbslStringify()
//
// A simpler customization API for formatting user-defined types using
// absl::str_format(). The API relies on detecting an overload in the
// user-defined type's namespace of a free (non-member) `AbslStringify()`
// function as a friend definition with the following signature:
//
// template <typename Sink>
// void AbslStringify(Sink& sink, const X& value);
//
// An `AbslStringify()` overload for a type should only be declared in the same
// file and namespace as said type.
//
// Note that unlike with AbslFormatConvert(), AbslStringify() does not allow
// customization of allowed conversion characters. AbslStringify() uses `%v` as
// the underlying conversion specifier. Additionally, AbslStringify() supports
// use with absl::str_cat while AbslFormatConvert() does not.
//
// Example:
//
// struct Point {
//   // To add formatting support to `Point`, we simply need to add a free
//   // (non-member) function `AbslStringify()`. This method prints in the
//   // request format using the underlying `%v` specifier. You can add such a
//   // free function using a friend declaration within the body of the class.
//   // The sink parameter is a templated type to avoid requiring dependencies.
//   template <typename Sink>
//   friend void AbslStringify(Sink& sink, const Point& p) {
//     absl::Format(&sink, "(%v, %v)", p.x, p.y);
//   }
//
//   int x;
//   int y;
// };
//
// AbslFormatConvert()
//
// The str_format library provides a customization API for formatting
// user-defined types using absl::str_format(). The API relies on detecting an
// overload in the user-defined type's namespace of a free (non-member)
// `AbslFormatConvert()` function, usually as a friend definition with the
// following signature:
//
// absl::FormatConvertResult<...> AbslFormatConvert(
//     const X& value,
//     const absl::FormatConversionSpec& spec,
//     absl::FormatSink *sink);
//
// An `AbslFormatConvert()` overload for a type should only be declared in the
// same file and namespace as said type.
//
// The abstractions within this definition include:
//
// * An `absl::FormatConversionSpec` to specify the fields to pull from a
//   user-defined type's format string
// * An `absl::FormatSink` to hold the converted string data during the
//   conversion process.
// * An `absl::FormatConvertResult` to hold the status of the returned
//   formatting operation
//
// The return type encodes all the conversion characters that your
// AbslFormatConvert() routine accepts.  The return value should be {true}.
// A return value of {false} will result in `str_format()` returning
// an empty string.  This result will be propagated to the result of
// `format_untyped`.
//
// Example:
//
// struct Point {
//   // To add formatting support to `Point`, we simply need to add a free
//   // (non-member) function `AbslFormatConvert()`.  This method interprets
//   // `spec` to print in the request format. The allowed conversion characters
//   // can be restricted via the type of the result, in this example
//   // string and integral formatting are allowed (but not, for instance
//   // floating point characters like "%f").  You can add such a free function
//   // using a friend declaration within the body of the class:
//   friend absl::FormatConvertResult<absl::FormatConversionCharSet::kString |
//                                    absl::FormatConversionCharSet::INTEGRAL>
//   AbslFormatConvert(const Point& p, const absl::FormatConversionSpec& spec,
//                     absl::FormatSink* s) {
//     if (spec.conversion_char() == absl::FormatConversionChar::s) {
//       absl::Format(s, "x=%vy=%v", p.x, p.y);
//     } else {
//       absl::Format(s, "%v,%v", p.x, p.y);
//     }
//     return {true};
//   }
//
//   int x;
//   int y;
// };

// clang-format off

/// FormatConversionChar
///
/// Specifies the formatting character provided in the format string
/// passed to `str_format()`.
pub type FormatConversionChar = u8;
pub mod format_conversion_char {
    pub const C: u8 = 0;
    /// text
    pub const S: u8 = 1;
    pub const D: u8 = 2;
    pub const I: u8 = 3;
    pub const O: u8 = 4;
    pub const U: u8 = 5;
    pub const X: u8 = 6;
    /// int
    pub const X_: u8 = 7;
    pub const F: u8 = 8;
    pub const F_: u8 = 9;
    pub const E: u8 = 10;
    pub const E_: u8 = 11;
    pub const G: u8 = 12;
    pub const G_: u8 = 13;
    pub const A: u8 = 14;
    /// float
    pub const A_: u8 = 15;
    pub const N: u8 = 16;
    pub const P: u8 = 17;
    /// misc
    pub const V: u8 = 18;
}

/// FormatConversionCharSet
///
/// Specifies the _accepted_ conversion types as a template parameter to
/// FormatConvertResult for custom implementations of `AbslFormatConvert`.
/// Note the helper predefined alias definitions (INTEGRAL, etc.) below.
pub type FormatConversionCharSet = usize;
pub mod format_conversion_char_set {
    /// text
    pub const C: usize = 2;
    pub const S: usize = 4;
    /// integer
    pub const D: usize = 8;
    pub const I: usize = 16;
    pub const O: usize = 32;
    pub const U: usize = 64;
    pub const X: usize = 128;
    pub const X_: usize = 256;
    /// Float
    pub const F: usize = 512;
    pub const F_: usize = 1024;
    pub const E: usize = 2048;
    pub const E_: usize = 4096;
    pub const G: usize = 8192;
    pub const G_: usize = 16384;
    pub const A: usize = 32768;
    pub const A_: usize = 65536;
    /// misc
    pub const N: usize = 131072;
    pub const P: usize = 262144;
    pub const V: usize = 524288;
    /// Used for width/precision '*' specification.
    pub const STAR: usize = 1;
    /// Some predefined values:
    pub const INTEGRAL: usize = D | I | U | O | X | X_;
    pub const FLOATING: usize = A | E | F | G | A_ | E_ | F_ | G_;
    pub const NUMERIC: usize = INTEGRAL | FLOATING;
    pub const STRING: usize = S;
    pub const POINTER: usize = P;
}

/// FormatSink
///
/// A format sink is a generic abstraction to which conversions may write their
/// formatted string data. `absl::FormatConvert()` uses this sink to write its
/// formatted string.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSink {
    pub sink: *mut FormatSinkImpl,
}

impl FormatSink {
    /// Overload of FormatSink::Append() for appending the characters of a string
    /// view to a format sink.
    #[inline]
    pub unsafe fn append(this: *mut Self, v: basic_string_view<i8, CharTraitsI8>) {
        FormatSinkImpl::append((*this).sink, v);
    }
}

/// Support `absl::Format(&sink, format, args...)`.
#[inline]
pub unsafe fn absl_format_flush(sink: *mut FormatSink, v: basic_string_view<i8, CharTraitsI8>) {
    FormatSink::append(sink, v);
}

impl FormatSink {
    #[inline]
    pub unsafe fn new(s: *mut FormatSinkImpl) -> Self { Self { sink: s } }
}

#[cfg(feature = "unittests")]
impl AbslFormatFlush for *mut FormatSink {
    #[inline(always)]
    unsafe fn absl_format_flush(sink: Self, v: basic_string_view<i8, CharTraitsI8>) { absl_format_flush(sink, v) }
}
