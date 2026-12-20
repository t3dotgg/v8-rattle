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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{FormatConversionChar, FormatConversionCharSet};
use rt::offset_of;

pub type LengthMod = u8;
pub mod length_mod {
    pub const h: u8 = 0;
    pub const hh: u8 = 1;
    pub const l: u8 = 2;
    pub const ll: u8 = 3;
    pub const L: u8 = 4;
    pub const j: u8 = 5;
    pub const z: u8 = 6;
    pub const t: u8 = 7;
    pub const q: u8 = 8;
    pub const none: u8 = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatRawSinkImpl {
    pub sink_: *mut rt::c_void,
    pub write_: Option<unsafe extern "C" fn(*mut rt::c_void, basic_string_view<i8, char_traits_i8>)>,
}

impl FormatRawSinkImpl {
    #[inline]
    pub unsafe fn Write(this: *mut Self, s: basic_string_view<i8, char_traits_i8>) {
        rt::known((*this).write_)((*this).sink_, s);
    }
}

/// An abstraction to which conversions write their string data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatSinkImpl {
    pub raw_: FormatRawSinkImpl,
    pub size_: usize,
    pub pos_: *mut i8,
    pub buf_: [i8; 1024],
}

impl FormatSinkImpl {
    #[inline]
    pub unsafe fn Flush(this: *mut Self) {
        FormatRawSinkImpl::Write(
            &raw mut (*this).raw_,
            basic_string_view::<i8, char_traits_i8>::new_T(
                &raw mut (*this).buf_ as *const i8,
                rt::ptr_diff((*this).pos_, &raw mut (*this).buf_ as *const i8) as usize,
            ),
        );
        (*this).pos_ = &raw mut (*this).buf_ as *mut i8;
    }

    #[inline]
    pub unsafe fn Append(this: *mut Self, v: basic_string_view<i8, char_traits_i8>) {
        let n = v.size();
        if n == 0 {
            return;
        }
        (*this).size_ = (*this).size_.wrapping_add(n);
        if n >= Self::Avail(this) {
            Self::Flush(this);
            FormatRawSinkImpl::Write(&raw mut (*this).raw_, v);
            return;
        }
        rt::memcpy((*this).pos_ as *mut rt::c_void, v.data() as *const rt::c_void, n);
        (*this).pos_ = (*this).pos_.add(n);
    }

    #[inline]
    pub unsafe fn Avail(this: *const Self) -> usize {
        rt::ptr_diff((&raw const (*this).buf_ as *const i8).add(size_of::<[i8; 1024]>()), (*this).pos_) as usize
    }
}

pub type Flags = u8;
pub mod flags {
    pub const kBasic: u8 = 0;
    pub const kLeft: u8 = 1 << 0;
    pub const kShowPos: u8 = 1 << 1;
    pub const kSignCol: u8 = 1 << 2;
    pub const kAlt: u8 = 1 << 3;
    pub const kZero: u8 = 1 << 4;
    /// This is not a real flag. It just exists to turn off kBasic when no other
    /// flags are set. This is for when width/precision are specified, or a length
    /// modifier affects the behavior ("%lc").
    pub const kNonBasic: u8 = 1 << 5;
}

// clang-format on

/// This type should not be referenced, it exists only to provide labels
/// internally that match the values declared in FormatConversionChar in
/// str_format.h. This is meant to allow internal libraries to use the same
/// declared interface type as the public interface
/// (absl::StrFormatConversionChar) while keeping the definition in a public
/// header.
/// Internal libraries should use the form
/// `FormatConversionCharInternal::c`, `FormatConversionCharInternal::kNone` for
/// comparisons.  Use in switch statements is not recommended due to a bug in how
/// gcc 4.9 -Wswitch handles declared but undefined enums.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConversionCharInternal {
    pub _empty: u8,
}

/// clang-format off
pub type FormatConversionCharInternal_Enum = u8;
pub mod format_conversion_char_internal_enum {
    pub const c: u8 = 0;
    /// text
    pub const s: u8 = 1;
    pub const d: u8 = 2;
    pub const i: u8 = 3;
    pub const o: u8 = 4;
    pub const u: u8 = 5;
    pub const x: u8 = 6;
    /// int
    pub const X: u8 = 7;
    pub const f: u8 = 8;
    pub const F: u8 = 9;
    pub const e: u8 = 10;
    pub const E: u8 = 11;
    pub const g: u8 = 12;
    pub const G: u8 = 13;
    pub const a: u8 = 14;
    /// float
    pub const A: u8 = 15;
    pub const n: u8 = 16;
    pub const p: u8 = 17;
    /// misc
    pub const v: u8 = 18;
    pub const kNone: u8 = 19;
}

impl FormatConversionCharInternal {
    pub const v: FormatConversionChar = format_conversion_char_internal_enum::v;

    pub const kNone: FormatConversionChar = format_conversion_char_internal_enum::kNone;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatConversionSpecImpl {
    pub conv_: FormatConversionChar,
    pub flags_: Flags,
    pub length_mod_: LengthMod,
    pub width_: i32,
    pub precision_: i32,
}

impl FormatConversionSpecImpl {
    #[inline]
    pub unsafe fn conversion_char(self) -> FormatConversionChar {
        // Keep this field first in the struct . It generates better code when
        // accessing it when ConversionSpec is passed by value in registers.
        const { assert!(offset_of!(Self, conv_) == 0) };
        self.conv_
    }
}

#[inline]
pub unsafe fn FormatConversionCharToConvInt(c: FormatConversionChar) -> usize {
    1usize.wrapping_shl(1i32.wrapping_add(c as i32) as u32)
}

/// Checks whether all the characters in `c` are contained in `set`
#[inline]
pub unsafe fn Contains(set: FormatConversionCharSet, c: FormatConversionChar) -> bool {
    (set & FormatConversionCharToConvInt(c)) != 0
}
