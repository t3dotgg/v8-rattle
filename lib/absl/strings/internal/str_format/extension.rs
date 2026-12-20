//
// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/strings/internal/str_format/extension.h

use crate::lib::absl::strings::str_format::{FormatConversionChar, FormatConversionCharSet, FormatSink};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::internal::str_format::output::invoke_flush;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{AbslFormatFlush, FILESink};
use rt::offset_of;

pub type LengthMod = u8;
pub mod length_mod {
    pub const H: u8 = 0;
    pub const HH: u8 = 1;
    pub const L: u8 = 2;
    pub const LL: u8 = 3;
    pub const L_: u8 = 4;
    pub const J: u8 = 5;
    pub const Z: u8 = 6;
    pub const T: u8 = 7;
    pub const Q: u8 = 8;
    pub const NONE: u8 = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatRawSinkImpl {
    pub sink: *mut rt::c_void,
    pub write: Option<unsafe extern "C" fn(*mut rt::c_void, basic_string_view<i8, CharTraitsI8>)>,
}

impl FormatRawSinkImpl {
    #[inline]
    pub unsafe fn write(this: *mut Self, s: basic_string_view<i8, CharTraitsI8>) {
        rt::known((*this).write)((*this).sink, s);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn flush<T: Copy>(r: *mut rt::c_void, s: basic_string_view<i8, CharTraitsI8>)
    where
        *mut T: AbslFormatFlush,
    {
        invoke_flush::<T>(r as *mut T, s);
    }
}

pub trait New<T>: Sized {
    unsafe fn new(raw: *mut T) -> FormatRawSinkImpl;
}

#[cfg(feature = "unittests")]
impl New<FormatSink> for FormatRawSinkImpl {
    #[inline(always)]
    unsafe fn new(raw: *mut FormatSink) -> Self { FormatRawSinkImpl::from_format_sink(raw) }
}

#[cfg(feature = "unittests")]
impl New<FILESink> for FormatRawSinkImpl {
    #[inline(always)]
    unsafe fn new(raw: *mut FILESink) -> Self { FormatRawSinkImpl::from_file_sink(raw) }
}

#[cfg(feature = "unittests")]
impl New<basic_ostream> for FormatRawSinkImpl {
    #[inline(always)]
    unsafe fn new(raw: *mut basic_ostream) -> Self { FormatRawSinkImpl::from_ostream(raw) }
}

#[cfg(feature = "unittests")]
impl New<basic_string<i8>> for FormatRawSinkImpl {
    #[inline(always)]
    unsafe fn new(raw: *mut basic_string<i8>) -> Self { FormatRawSinkImpl::from_string(raw) }
}

/// An abstraction to which conversions write their string data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSinkImpl {
    pub raw: FormatRawSinkImpl,
    pub size: usize,
    pub pos: *mut i8,
    pub buf: [i8; 1024],
}

impl FormatSinkImpl {
    #[inline]
    pub unsafe fn flush(this: *mut Self) {
        FormatRawSinkImpl::write(
            &raw mut (*this).raw,
            basic_string_view::<i8, CharTraitsI8>::with_s(
                &raw mut (*this).buf as *const i8,
                rt::ptr_diff((*this).pos, &raw mut (*this).buf as *const i8) as usize,
            ),
        );
        (*this).pos = &raw mut (*this).buf as *mut i8;
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, v: basic_string_view<i8, CharTraitsI8>) {
        let n = v.size();
        if n == 0 {
            return;
        }
        (*this).size = (*this).size.wrapping_add(n);
        if n >= Self::avail(this) {
            Self::flush(this);
            FormatRawSinkImpl::write(&raw mut (*this).raw, v);
            return;
        }
        rt::memcpy((*this).pos as *mut rt::c_void, v.data() as *const rt::c_void, n);
        (*this).pos = (*this).pos.add(n);
    }

    #[inline]
    pub unsafe fn avail(this: *const Self) -> usize {
        rt::ptr_diff((&raw const (*this).buf as *const i8).add(size_of::<[i8; 1024]>()), (*this).pos) as usize
    }
}

pub type Flags = u8;
pub mod flags {
    pub const BASIC: u8 = 0;
    pub const LEFT: u8 = 1 << 0;
    pub const SHOW_POS: u8 = 1 << 1;
    pub const SIGN_COL: u8 = 1 << 2;
    pub const ALT: u8 = 1 << 3;
    pub const ZERO: u8 = 1 << 4;
    /// This is not a real flag. It just exists to turn off kBasic when no other
    /// flags are set. This is for when width/precision are specified, or a length
    /// modifier affects the behavior ("%lc").
    pub const NON_BASIC: u8 = 1 << 5;
}

// clang-format on

/// This type should not be referenced, it exists only to provide labels
/// internally that match the values declared in FormatConversionChar in
/// str_format.h. This is meant to allow internal libraries to use the same
/// declared interface type as the public interface
/// (absl::StrFormatConversionChar) while keeping the definition in a public
/// header.
/// Internal libraries should use the form
/// `FormatConversionCharInternal::c`, `FormatConversionCharInternal::NONE` for
/// comparisons.  Use in switch statements is not recommended due to a bug in how
/// gcc 4.9 -Wswitch handles declared but undefined enums.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConversionCharInternal {
    pub _empty: u8,
}

/// clang-format off
pub type FormatConversionCharInternalEnum = u8;
pub mod format_conversion_char_internal_enum {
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
    pub const NONE: u8 = 19;
}

impl FormatConversionCharInternal {
    pub const V: FormatConversionChar = format_conversion_char_internal_enum::V;

    pub const NONE: FormatConversionChar = format_conversion_char_internal_enum::NONE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConversionSpecImpl {
    pub conv: FormatConversionChar,
    pub flags: Flags,
    pub length_mod: LengthMod,
    pub width: i32,
    pub precision: i32,
}

impl FormatConversionSpecImpl {
    #[inline]
    pub unsafe fn conversion_char(self) -> FormatConversionChar {
        // Keep this field first in the struct . It generates better code when
        // accessing it when ConversionSpec is passed by value in registers.
        const { assert!(offset_of!(Self, conv) == 0) };
        self.conv
    }
}

#[inline]
pub unsafe fn format_conversion_char_to_conv_int(c: FormatConversionChar) -> usize {
    1usize.wrapping_shl((1 + c as i32) as u32)
}

/// Checks whether all the characters in `c` are contained in `set`
#[inline]
pub unsafe fn contains(set: FormatConversionCharSet, c: FormatConversionChar) -> bool {
    (set & format_conversion_char_to_conv_int(c)) != 0
}
