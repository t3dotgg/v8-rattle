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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_654848_655355, FormatSpecTemplate_262148_655355_2d9d,
    FormatSpecTemplate_262148_655355_655355, FormatSpecTemplate_262148_655355_a496, Streamable, UntypedFormatSpecImpl,
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_fdbf1,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::extension::{
    FormatRawSinkImpl, FormatSinkImpl,
};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;

// UntypedFormatSpec
//
// A type-erased class that can be used directly within untyped API entry
// points. An `UntypedFormatSpec` is specifically used as an argument to
// `FormatUntyped()`.
//
// Example:
//
//   absl::UntypedFormatSpec format("%d");
//   std::string out;
//   CHECK(absl::FormatUntyped(&out, format, {absl::FormatArg(1)}));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedFormatSpec {
    pub spec_: UntypedFormatSpecImpl,
}

impl UntypedFormatSpec {
    #[inline]
    pub unsafe fn new(s: basic_string_view<i8, char_traits_i8>) -> Self {
        Self { spec_: UntypedFormatSpecImpl::new(s) }
    }
}

// StreamFormat()
//
// Writes to an output stream given a format string and zero or more arguments,
// generally in a manner that is more efficient than streaming the result of
// `absl::StrFormat()`. The returned object must be streamed before the full
// expression ends.
//
// Example:
//
//   std::cout << StreamFormat("%12.6f", 3.14);
pub unsafe fn StreamFormat_const_i8_ptr_f64_usize(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_654848_655355,
    args: *const i8,
    args_3: *const f64,
    args_4: *const usize,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 0x9fe00, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_f64(args_3),
                FormatArgImpl::new_usize(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_f32_u32(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_654848_655355,
    args: *const i8,
    args_3: *const f32,
    args_4: *const u32,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 0x9fe00, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_f32(args_3),
                FormatArgImpl::new_u32(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_i32_e5df(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_a496,
    args: *const i8,
    args_3: *const i32,
    args_4: *const i32,
    args_5: *const i8,
    args_6: *const u32,
    args_7: *const string,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_6767f::<262148, 655355, 524292>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_i32(args_3),
                FormatArgImpl::new_i32(args_4),
                FormatArgImpl::new_const_i8_ptr(args_5),
                FormatArgImpl::new_u32(args_6),
                FormatArgImpl::new_string(args_7),
            ] as *const [FormatArgImpl; 6] as *const FormatArgImpl,
            __size_: 6,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_i32_db46(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_2d9d,
    args: *const i8,
    args_3: *const i32,
    args_4: *const i32,
    args_5: *const u32,
    args_6: *const i8,
    args_7: *const [i8; 5],
    args_8: *const usize,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::Extract_92d8(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_i32(args_3),
                FormatArgImpl::new_i32(args_4),
                FormatArgImpl::new_u32(args_5),
                FormatArgImpl::new_const_i8_ptr(args_6),
                FormatArgImpl::new_i8_array_ref::<5>(args_7),
                FormatArgImpl::new_usize(args_8),
            ] as *const [FormatArgImpl; 7] as *const FormatArgImpl,
            __size_: 7,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_u8_u8(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_655355,
    args: *const i8,
    args_3: *const u8,
    args_4: *const u8,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_u8(args_3),
                FormatArgImpl::new_u8(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_u32_u32(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_655355,
    args: *const i8,
    args_3: *const u32,
    args_4: *const u32,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_u32(args_3),
                FormatArgImpl::new_u32(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_usize_usize(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_655355,
    args: *const i8,
    args_3: *const usize,
    args_4: *const usize,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_usize(args_3),
                FormatArgImpl::new_usize(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_const_i8_ptr_u16_u16(
    ret: *mut Streamable,
    format: *const FormatSpecTemplate_262148_655355_655355,
    args: *const i8,
    args_3: *const u16,
    args_4: *const u16,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_8927f::<262148, 655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_const_i8_ptr(args),
                FormatArgImpl::new_u16(args_3),
                FormatArgImpl::new_u16(args_4),
            ] as *const [FormatArgImpl; 3] as *const FormatArgImpl,
            __size_: 3,
        }),
    );
}

pub unsafe fn StreamFormat_u32_u32_u32_u32_u32_u32_u32_u32(
    ret: *mut Streamable,
    format: *const str_format_internal_FormatSpecTemplate_fdbf1<655355, 655355>,
    args: *const u32,
    args_3: *const u32,
    args_4: *const u32,
    args_5: *const u32,
    args_6: *const u32,
    args_7: *const u32,
    args_8: *const u32,
    args_9: *const u32,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_9b105::<655355, 655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[
                FormatArgImpl::new_u32(args),
                FormatArgImpl::new_u32(args_3),
                FormatArgImpl::new_u32(args_4),
                FormatArgImpl::new_u32(args_5),
                FormatArgImpl::new_u32(args_6),
                FormatArgImpl::new_u32(args_7),
                FormatArgImpl::new_u32(args_8),
                FormatArgImpl::new_u32(args_9),
            ] as *const [FormatArgImpl; 8] as *const FormatArgImpl,
            __size_: 8,
        }),
    );
}

pub unsafe fn StreamFormat_usize(
    ret: *mut Streamable,
    format: *const str_format_internal_FormatSpecTemplate_19611<655355>,
    args: *const usize,
) {
    Streamable::ctor(
        ret,
        UntypedFormatSpecImpl::str_format_internal_Extract_T_75_82e77::<655355>(format),
        Span::<FormatArgImpl, *const FormatArgImpl>::new_T_302(initializer_list::<FormatArgImpl> {
            __begin_: &[FormatArgImpl::new_usize(args)] as *const [FormatArgImpl; 1] as *const FormatArgImpl,
            __size_: 1,
        }),
    );
}

// FormatRawSink
//
// FormatRawSink is a type erased wrapper around arbitrary sink objects
// specifically used as an argument to `Format()`.
//
// All the object has to do define an overload of `AbslFormatFlush()` for the
// sink, usually by adding a ADL-based free function in the same namespace as
// the sink:
//
//   void AbslFormatFlush(MySink* dest, absl::string_view part);
//
// where `dest` is the pointer passed to `absl::Format()`. The function should
// append `part` to `dest`.
//
// FormatRawSink does not own the passed sink object. The passed object must
// outlive the FormatRawSink.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatRawSink {
    pub sink_: FormatRawSinkImpl,
}

// FormatConversionChar
//
// Specifies the formatting character provided in the format string
// passed to `StrFormat()`.
pub type FormatConversionChar = u8;
pub mod format_conversion_char {
    pub const c: u8 = 0;
    pub const s: u8 = 1;
    pub const d: u8 = 2;
    pub const i: u8 = 3;
    pub const o: u8 = 4;
    pub const u: u8 = 5;
    pub const x: u8 = 6;
    pub const X: u8 = 7;
    pub const f: u8 = 8;
    pub const F: u8 = 9;
    pub const e: u8 = 10;
    pub const E: u8 = 11;
    pub const g: u8 = 12;
    pub const G: u8 = 13;
    pub const a: u8 = 14;
    pub const A: u8 = 15;
    pub const n: u8 = 16;
    pub const p: u8 = 17;
    pub const v: u8 = 18;
}

// FormatConversionCharSet
//
// Specifies the _accepted_ conversion types as a template parameter to
// FormatConvertResult for custom implementations of `AbslFormatConvert`.
// Note the helper predefined alias definitions (kIntegral, etc.) below.
pub type FormatConversionCharSet = usize;
pub mod format_conversion_char_set {
    pub const c: usize = 2;
    pub const s: usize = 4;
    pub const d: usize = 8;
    pub const i: usize = 16;
    pub const o: usize = 32;
    pub const u: usize = 64;
    pub const x: usize = 128;
    pub const X: usize = 256;
    pub const f: usize = 512;
    pub const F: usize = 1024;
    pub const e: usize = 2048;
    pub const E: usize = 4096;
    pub const g: usize = 8192;
    pub const G: usize = 16384;
    pub const a: usize = 32768;
    pub const A: usize = 65536;
    pub const n: usize = 131072;
    pub const p: usize = 262144;
    pub const v: usize = 524288;
    pub const kStar: usize = 1;
    pub const kIntegral: usize = d | i | u | o | x | X;
    pub const kFloating: usize = a | e | f | g | A | E | F | G;
    pub const kNumeric: usize = kIntegral | kFloating;
    pub const kString: usize = s;
    pub const kPointer: usize = p;
}

// FormatSink
//
// A format sink is a generic abstraction to which conversions may write their
// formatted string data. `absl::FormatConvert()` uses this sink to write its
// formatted string.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSink {
    pub sink_: *mut FormatSinkImpl,
}

impl FormatSink {
    // Overload of FormatSink::Append() for appending the characters of a string
    // view to a format sink.
    #[inline]
    pub unsafe fn Append(this: *mut Self, v: basic_string_view<i8, char_traits_i8>) {
        FormatSinkImpl::Append((*this).sink_, v);
    }
}

// Support `absl::Format(&sink, format, args...)`.
#[inline]
pub unsafe fn AbslFormatFlush(sink: *mut FormatSink, v: basic_string_view<i8, char_traits_i8>) {
    FormatSink::Append(sink, v);
}

impl FormatSink {
    #[inline]
    pub unsafe fn new(s: *mut FormatSinkImpl) -> Self { Self { sink_: s } }
}
