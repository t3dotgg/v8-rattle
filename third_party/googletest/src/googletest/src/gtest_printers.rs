// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/src/gtest-printers.cc

use crate::lib::iomanip;
use crate::lib::ctype::iscntrl;
use crate::lib::iomanip::{print___iom_t6, setfill, setw};
use crate::lib::ios::{hex, ios_base, uppercase};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string, print_string_view};
use crate::lib::string::{CharTraitsI32, CharTraitsI8, CharTraitsU16, CharTraitsU32, CharTraitsU8, Length, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    is_x_digit, is_x_digit_i32, is_x_digit_u16, is_x_digit_u32, is_x_digit_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use crate::third_party::googletest::src::googletest::src::gtest::FLAGS_GTEST_PRINT_UTF8;

/// Prints a segment of bytes in the given object.
pub unsafe fn print_byte_segment_in_object_to(
    obj_bytes: *const u8,
    start: usize,
    count: usize,
    os: *mut basic_ostream,
) {
    let mut text: [i8; 5] = [0; 5];
    let mut i: usize = 0;
    while i != count {
        let j = start.wrapping_add(i);
        if i != 0 {
            // Organizes the bytes into groups of 2 for easy parsing by
            // human.
            if j % 2 == 0 {
                print_i8(os, b' ' as i8);
            } else {
                print_i8(os, b'-' as i8);
            }
        }
        rt::snprintf(
            &raw mut text as *mut i8,
            size_of::<[i8; 5]>(),
            c"%02X".as_ptr(),
            rt::va!(*obj_bytes.add(j) as i32),
        );
        print_str(os, &raw mut text as *const i8);
        i = i.wrapping_add(1);
    }
}

/// Prints the bytes in the given value to the given ostream.
pub unsafe fn print_bytes_in_object_to_impl(obj_bytes: *const u8, count: usize, os: *mut basic_ostream) {
    // Tells the user how big the object is.
    print_str(basic_ostream::shl_usize(os, count), c"-byte object <".as_ptr());
    let threshold: usize = 132;
    let chunk_size: usize = 64;
    // If the object size is bigger than kThreshold, we'll have to omit
    // some details by printing only the first and the last CHUNK_SIZE
    // bytes.
    if count < threshold {
        print_byte_segment_in_object_to(obj_bytes, 0, count, os);
    } else {
        print_byte_segment_in_object_to(obj_bytes, 0, chunk_size, os);
        print_str(os, c" ... ".as_ptr());
        // Rounds up to 2-byte boundary.
        let resume_pos = (count - chunk_size + 1) / 2 * 2;
        print_byte_segment_in_object_to(obj_bytes, resume_pos, count.wrapping_sub(resume_pos), os);
    }
    print_str(os, c">".as_ptr());
}

/// Helpers for widening a character to char32_t. Since the standard does not
/// specify if char / wchar_t is signed or unsigned, it is important to first
/// convert it to the unsigned type of the same width before widening it to
/// char32_t.
pub unsafe fn to_char32_u16(in_: u16) -> u32 { in_ as u32 }

pub unsafe fn to_char32_u32(in_: u32) -> u32 { in_ }

pub unsafe fn to_char32(in_: u8) -> u32 { in_ as u32 }

pub unsafe fn to_char32_i8(in_: i8) -> u32 { in_ as u8 as u32 }

pub unsafe fn to_char32_i32(in_: i32) -> u32 { in_ as u32 }

/// Delegates to print_bytes_in_object_to_impl() to print the bytes in the
/// given object.  The delegation simplifies the implementation, which
/// uses the << operator and thus is easier done outside of the
/// ::testing::internal namespace, which contains a << operator that
/// sometimes conflicts with the one in STL.
pub unsafe fn print_bytes_in_object_to(obj_bytes: *const u8, count: usize, os: *mut basic_ostream) {
    print_bytes_in_object_to_impl(obj_bytes, count, os);
}

/// Depending on the value of a char (or wchar_t), we print it in one
/// of three formats:
///   - as is if it's a printable ASCII (e.g. 'a', '2', ' '),
///   - as a hexadecimal escape sequence (e.g. '\x7F'), or
///   - as a special escape sequence (e.g. '\r', '\n').
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CharFormat {
    AsIs,
    HexEscape,
    SpecialEscape,
}

/// Returns true if c is a printable ASCII character.  We test the
/// value of c directly instead of calling isprint(), which is buggy on
/// Windows Mobile.
#[inline]
pub unsafe fn is_printable_ascii(c: u32) -> bool { 0x20 <= c && c <= 0x7E }

/// Prints c (of type char, char8_t, char16_t, char32_t, or wchar_t) as a
/// character literal without the quotes, escaping it when necessary; returns how
/// c was formatted.
pub unsafe fn print_as_char_literal_to_u16(c: u16, os: *mut basic_ostream) -> CharFormat {
    let u_c = to_char32_u16(c);
    match u_c {
        0 => {
            print_str(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(os, c"\\\\".as_ptr());
        }
        7 => {
            print_str(os, c"\\a".as_ptr());
        }
        8 => {
            print_str(os, c"\\b".as_ptr());
        }
        12 => {
            print_str(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(os, c"\\t".as_ptr());
        }
        11 => {
            print_str(os, c"\\v".as_ptr());
        }
        _ => {
            if is_printable_ascii(u_c) {
                print_i8(os, c as i8);
                return CharFormat::AsIs;
            } else {
                let flags = ios_base::flags(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
                basic_ostream::shl_i32(basic_ostream::shl_2(basic_ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_u32(c: u32, os: *mut basic_ostream) -> CharFormat {
    let u_c = to_char32_u32(c);
    match u_c {
        0 => {
            print_str(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(os, c"\\\\".as_ptr());
        }
        7 => {
            print_str(os, c"\\a".as_ptr());
        }
        8 => {
            print_str(os, c"\\b".as_ptr());
        }
        12 => {
            print_str(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(os, c"\\t".as_ptr());
        }
        11 => {
            print_str(os, c"\\v".as_ptr());
        }
        _ => {
            if is_printable_ascii(u_c) {
                print_i8(os, c as i8);
                return CharFormat::AsIs;
            } else {
                let flags = ios_base::flags(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
                basic_ostream::shl_i32(basic_ostream::shl_2(basic_ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to(c: u8, os: *mut basic_ostream) -> CharFormat {
    let u_c = to_char32(c);
    match u_c {
        0 => {
            print_str(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(os, c"\\\\".as_ptr());
        }
        7 => {
            print_str(os, c"\\a".as_ptr());
        }
        8 => {
            print_str(os, c"\\b".as_ptr());
        }
        12 => {
            print_str(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(os, c"\\t".as_ptr());
        }
        11 => {
            print_str(os, c"\\v".as_ptr());
        }
        _ => {
            if is_printable_ascii(u_c) {
                print_i8(os, c as i8);
                return CharFormat::AsIs;
            } else {
                let flags = ios_base::flags(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
                basic_ostream::shl_i32(basic_ostream::shl_2(basic_ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_i8(c: i8, os: *mut basic_ostream) -> CharFormat {
    let u_c = to_char32_i8(c);
    match u_c {
        0 => {
            print_str(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(os, c"\\\\".as_ptr());
        }
        7 => {
            print_str(os, c"\\a".as_ptr());
        }
        8 => {
            print_str(os, c"\\b".as_ptr());
        }
        12 => {
            print_str(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(os, c"\\t".as_ptr());
        }
        11 => {
            print_str(os, c"\\v".as_ptr());
        }
        _ => {
            if is_printable_ascii(u_c) {
                print_i8(os, c);
                return CharFormat::AsIs;
            } else {
                let flags = ios_base::flags(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
                basic_ostream::shl_i32(basic_ostream::shl_2(basic_ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_i32(c: i32, os: *mut basic_ostream) -> CharFormat {
    let u_c = to_char32_i32(c);
    match u_c {
        0 => {
            print_str(os, c"\\0".as_ptr());
        }
        39 /* '\'' */ => {
            print_str(os, c"\\'".as_ptr());
        }
        92 /* '\\' */ => {
            print_str(os, c"\\\\".as_ptr());
        }
        7 => {
            print_str(os, c"\\a".as_ptr());
        }
        8 => {
            print_str(os, c"\\b".as_ptr());
        }
        12 => {
            print_str(os, c"\\f".as_ptr());
        }
        10 /* '\n' */ => {
            print_str(os, c"\\n".as_ptr());
        }
        13 /* '\r' */ => {
            print_str(os, c"\\r".as_ptr());
        }
        9 /* '\t' */ => {
            print_str(os, c"\\t".as_ptr());
        }
        11 => {
            print_str(os, c"\\v".as_ptr());
        }
        _ => {
            if is_printable_ascii(u_c) {
                print_i8(os, c as i8);
                return CharFormat::AsIs;
            } else {
                let flags = ios_base::flags(rt::virtual_base::<basic_ostream, ios_base>(os, -3));
                basic_ostream::shl_i32(basic_ostream::shl_2(basic_ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

/// Prints a char32_t c as if it's part of a string literal, escaping it when
/// necessary; returns how c was formatted.
pub unsafe fn print_as_string_literal_to(c: u32, os: *mut basic_ostream) -> CharFormat {
    match c {
        39 /* '\'' */ => {
            print_str(os, c"'".as_ptr());
            CharFormat::AsIs
        }
        34 /* '"' */ => {
            print_str(os, c"\\\"".as_ptr());
            CharFormat::SpecialEscape
        }
        _ => print_as_char_literal_to_u32(c, os),
    }
}

pub unsafe fn get_char_width_prefix(p1: i8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn get_char_width_prefix_2(p1: i8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn get_char_width_prefix_u8(p1: u8) -> *const i8 { rt::EMPTY.as_ptr() }

pub unsafe fn get_char_width_prefix_u8_2(p1: u8) -> *const i8 { c"u8".as_ptr() }

pub unsafe fn get_char_width_prefix_u16(p1: u16) -> *const i8 { c"u".as_ptr() }

pub unsafe fn get_char_width_prefix_u32(p1: u32) -> *const i8 { c"U".as_ptr() }

pub unsafe fn get_char_width_prefix_i32(p1: i32) -> *const i8 { c"L".as_ptr() }

/// Prints a char c as if it's part of a string literal, escaping it when
/// necessary; returns how c was formatted.
pub unsafe fn print_as_string_literal_to_i8(c: i8, os: *mut basic_ostream) -> CharFormat {
    print_as_string_literal_to(to_char32_i8(c), os)
}

pub unsafe fn print_as_string_literal_to_u8(c: u8, os: *mut basic_ostream) -> CharFormat {
    print_as_string_literal_to(to_char32(c), os)
}

pub unsafe fn print_as_string_literal_to_u16(c: u16, os: *mut basic_ostream) -> CharFormat {
    print_as_string_literal_to(to_char32_u16(c), os)
}

pub unsafe fn print_as_string_literal_to_i32(c: i32, os: *mut basic_ostream) -> CharFormat {
    print_as_string_literal_to(to_char32_i32(c), os)
}

/// Prints a character c (of type char, char8_t, char16_t, char32_t, or wchar_t)
/// and its code. '\0' is printed as "'\\0'", other unprintable characters are
/// also properly escaped using the standard C++ escape sequence.
pub unsafe fn print_char_and_code_to_u16(c: u16, os: *mut basic_ostream) {
    // First, print c as a literal in the most readable form we can find.
    print_str(print_str(os, get_char_width_prefix_u16(c)), c"'".as_ptr());
    let format = print_as_char_literal_to_u16(c, os);
    print_str(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_u8(c: u8, os: *mut basic_ostream) {
    // First, print c as a literal in the most readable form we can find.
    print_str(print_str(os, get_char_width_prefix_u8_2(c)), c"'".as_ptr());
    let format = print_as_char_literal_to(c, os);
    print_str(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_i8(c: i8, os: *mut basic_ostream) {
    // First, print c as a literal in the most readable form we can find.
    print_str(print_str(os, get_char_width_prefix_2(c)), c"'".as_ptr());
    let format = print_as_char_literal_to_i8(c, os);
    print_str(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_u8_2(c: u8, os: *mut basic_ostream) {
    // First, print c as a literal in the most readable form we can find.
    print_str(print_str(os, get_char_width_prefix_u8(c)), c"'".as_ptr());
    let format = print_as_char_literal_to(c, os);
    print_str(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_i32(c: i32, os: *mut basic_ostream) {
    // First, print c as a literal in the most readable form we can find.
    print_str(print_str(os, get_char_width_prefix_i32(c)), c"'".as_ptr());
    let format = print_as_char_literal_to_i32(c, os);
    print_str(os, c"'".as_ptr());
    // To aid user debugging, we also print c's code in decimal, unless
    // it's 0 (in which case c was printed as '\\0', making the code
    // obvious).
    if c == 0 {
        return;
    }
    basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), c);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_to(c: u8, os: *mut basic_ostream) { print_char_and_code_to_u8_2(c, os); }

pub unsafe fn print_to_i8(c: i8, os: *mut basic_ostream) { print_char_and_code_to_i8(c, os); }

/// Prints a wchar_t as a symbol if it is printable or as its internal
/// code otherwise and also as its code.  L'\0' is printed as "L'\\0'".
pub unsafe fn print_to_i32(wc: i32, os: *mut basic_ostream) { print_char_and_code_to_i32(wc, os); }

/// TODO(dcheng): Consider making this delegate to print_char_and_code_to() as well.
pub unsafe fn print_to_u32(c: u32, os: *mut basic_ostream) {
    basic_ostream::shl_u32(
        print___iom_t6(
            iomanip::print_i8(
                basic_ostream::shl_2(print_str(basic_ostream::shl_2(os, Some(hex)), c"U+".as_ptr()), Some(uppercase)),
                setfill(b'0' as i8),
            ),
            setw(4),
        ),
        c,
    );
}

/// char8_t and char16_t hold code units, not code points, so the U+XXXX
/// notation only applies to the values that encode a code point on their own.
/// The rest -- non-ASCII char8_t, which are always part of a multi-unit UTF-8
/// sequence, and the UTF-16 surrogates -- are printed as code units.
pub unsafe fn print_to_u16(c: u16, os: *mut basic_ostream) {
    if c >= 0xD800 && c <= 0xDFFF {
        print_char_and_code_to_u16(c, os);
    } else {
        print_to_u32(c as u32, os);
    }
}

pub unsafe fn print_to_2(c: u8, os: *mut basic_ostream) {
    if c >= 0x80 {
        print_char_and_code_to_u8(c, os);
    } else {
        print_to_u32(c as u32, os);
    }
}

// gcc/clang __{u,}int128_t

pub unsafe fn print_to_u128(v: u128, os: *mut basic_ostream) {
    if v == 0 {
        print_str(os, c"0".as_ptr());
        return;
    }
    // Buffer large enough for ceil(log10(2^128))==39 and the null terminator
    rt::local!(buf, [i8; 40]);
    let mut p = (buf as *mut i8).add(size_of::<[i8; 40]>());
    // Some configurations have a __uint128_t, but no support for built in
    // division. Do manual long division instead.

    let mut high = (v >> 64) as usize;
    let mut low = v as usize;
    p = p.sub(1);
    *p = 0;
    while high != 0 || low != 0 {
        let high_mod = high % 10;
        high = high / 10;
        // This is the long division algorithm specialized for a divisor of 10 and
        // only two elements.
        // Notable values:
        //   2^64 / 10 == 1844674407370955161
        //   2^64 % 10 == 6
        let carry: usize = 6 * high_mod + low % 10;
        low = (low / 10 + high_mod * 1844674407370955161).wrapping_add(carry / 10);
        let digit = (carry % 10) as i8;
        p = p.sub(1);
        *p = (b'0' as i8).wrapping_add(digit);
    }
    print_str(os, p);
}

pub unsafe fn print_to_i128(v: i128, os: *mut basic_ostream) {
    let mut uv = v as u128;
    if v < 0 {
        print_str(os, c"-".as_ptr());
        uv = uv.wrapping_neg();
    }
    print_to_u128(uv, os);
}

pub trait PrintCharsAsStringTo: Sized {
    unsafe fn print_chars_as_string_to(begin: Self, len: usize, os: *mut basic_ostream) -> CharFormat;
}

/// Prints the given array of characters to the ostream.  CharType must be either
/// char, char8_t, char16_t, char32_t, or wchar_t.
/// The array starts at begin (which may be nullptr) and contains len characters.
/// The array may include '\0' characters and may not be NUL-terminated.
pub unsafe fn print_chars_as_string_to_u16(begin: *const u16, len: usize, os: *mut basic_ostream) -> CharFormat {
    let quote_prefix = get_char_width_prefix_u16(0);
    print_str(print_str(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex = false;
    let mut print_format = CharFormat::AsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && is_x_digit_u16(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            print_str(print_str(print_str(os, c"\" ".as_ptr()), quote_prefix), c"\"".as_ptr());
        }
        is_previous_hex = matches!(print_as_string_literal_to_u16(cur, os), CharFormat::HexEscape);
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = CharFormat::HexEscape;
        }
    }
    print_str(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn print_chars_as_string_to_u32(begin: *const u32, len: usize, os: *mut basic_ostream) -> CharFormat {
    let quote_prefix = get_char_width_prefix_u32(0);
    print_str(print_str(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex = false;
    let mut print_format = CharFormat::AsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && is_x_digit_u32(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            print_str(print_str(print_str(os, c"\" ".as_ptr()), quote_prefix), c"\"".as_ptr());
        }
        is_previous_hex = matches!(print_as_string_literal_to(cur, os), CharFormat::HexEscape);
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = CharFormat::HexEscape;
        }
    }
    print_str(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn print_chars_as_string_to_u8(begin: *const u8, len: usize, os: *mut basic_ostream) -> CharFormat {
    let quote_prefix = get_char_width_prefix_u8_2(0);
    print_str(print_str(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex = false;
    let mut print_format = CharFormat::AsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && is_x_digit_u8(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            print_str(print_str(print_str(os, c"\" ".as_ptr()), quote_prefix), c"\"".as_ptr());
        }
        is_previous_hex = matches!(print_as_string_literal_to_u8(cur, os), CharFormat::HexEscape);
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = CharFormat::HexEscape;
        }
    }
    print_str(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn print_chars_as_string_to_i8(begin: *const i8, len: usize, os: *mut basic_ostream) -> CharFormat {
    let quote_prefix = get_char_width_prefix(0);
    print_str(print_str(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex = false;
    let mut print_format = CharFormat::AsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && is_x_digit(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            print_str(print_str(print_str(os, c"\" ".as_ptr()), quote_prefix), c"\"".as_ptr());
        }
        is_previous_hex = matches!(print_as_string_literal_to_i8(cur, os), CharFormat::HexEscape);
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = CharFormat::HexEscape;
        }
    }
    print_str(os, c"\"".as_ptr());
    print_format
}

pub unsafe fn print_chars_as_string_to_i32(begin: *const i32, len: usize, os: *mut basic_ostream) -> CharFormat {
    let quote_prefix = get_char_width_prefix_i32(0);
    print_str(print_str(os, quote_prefix), c"\"".as_ptr());
    let mut is_previous_hex = false;
    let mut print_format = CharFormat::AsIs;
    for index in 0..len {
        let cur = *begin.add(index);
        if is_previous_hex && is_x_digit_i32(cur) {
            // Previous character is of '\x..' form and this character can be
            // interpreted as another hexadecimal digit in its number. Break string to
            // disambiguate.
            print_str(print_str(print_str(os, c"\" ".as_ptr()), quote_prefix), c"\"".as_ptr());
        }
        is_previous_hex = matches!(print_as_string_literal_to_i32(cur, os), CharFormat::HexEscape);
        // Remember if any characters required hex escaping.
        if is_previous_hex {
            print_format = CharFormat::HexEscape;
        }
    }
    print_str(os, c"\"".as_ptr());
    print_format
}

impl PrintCharsAsStringTo for *const u16 {
    #[inline(always)]
    unsafe fn print_chars_as_string_to(begin: Self, len: usize, os: *mut basic_ostream) -> CharFormat {
        print_chars_as_string_to_u16(begin, len, os)
    }
}

impl PrintCharsAsStringTo for *const u32 {
    #[inline(always)]
    unsafe fn print_chars_as_string_to(begin: Self, len: usize, os: *mut basic_ostream) -> CharFormat {
        print_chars_as_string_to_u32(begin, len, os)
    }
}

impl PrintCharsAsStringTo for *const u8 {
    #[inline(always)]
    unsafe fn print_chars_as_string_to(begin: Self, len: usize, os: *mut basic_ostream) -> CharFormat {
        print_chars_as_string_to_u8(begin, len, os)
    }
}

impl PrintCharsAsStringTo for *const i8 {
    #[inline(always)]
    unsafe fn print_chars_as_string_to(begin: Self, len: usize, os: *mut basic_ostream) -> CharFormat {
        print_chars_as_string_to_i8(begin, len, os)
    }
}

/// Prints a (const) char/wchar_t array of 'len' elements, starting at address
/// 'begin'.  CharType must be either char or wchar_t.
pub unsafe fn universal_print_char_array_u16(begin: *const u16, len: usize, os: *mut basic_ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len - 1) == 0 {
        print_chars_as_string_to_u16(begin, len - 1, os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    print_chars_as_string_to_u16(begin, len, os);
    print_str(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn universal_print_char_array_u32(begin: *const u32, len: usize, os: *mut basic_ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len - 1) == 0 {
        print_chars_as_string_to_u32(begin, len - 1, os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    print_chars_as_string_to_u32(begin, len, os);
    print_str(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn universal_print_char_array_u8(begin: *const u8, len: usize, os: *mut basic_ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len - 1) == 0 {
        print_chars_as_string_to_u8(begin, len - 1, os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    print_chars_as_string_to_u8(begin, len, os);
    print_str(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn universal_print_char_array_i8(begin: *const i8, len: usize, os: *mut basic_ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len - 1) == 0 {
        print_chars_as_string_to_i8(begin, len - 1, os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    print_chars_as_string_to_i8(begin, len, os);
    print_str(os, c" (no terminating NUL)".as_ptr());
}

pub unsafe fn universal_print_char_array_i32(begin: *const i32, len: usize, os: *mut basic_ostream) {
    // The code
    //   const char kFoo[] = "foo";
    // generates an array of 4, not 3, elements, with the last one being '\0'.
    //
    // Therefore when printing a char array, we don't print the last element if
    // it's '\0', such that the output matches the string literal as it's
    // written in the source code.
    if len > 0 && *begin.add(len - 1) == 0 {
        print_chars_as_string_to_i32(begin, len - 1, os);
        return;
    }
    // If, however, the last element in the array is not '\0', e.g.
    //    const char kFoo[] = { 'f', 'o', 'o' };
    // we must print the entire array.  We also print a message to indicate
    // that the array is not NUL-terminated.
    print_chars_as_string_to_i32(begin, len, os);
    print_str(os, c" (no terminating NUL)".as_ptr());
}

/// Prints a (const) char array of 'len' elements, starting at address 'begin'.
pub unsafe fn universal_print_array(begin: *const i8, len: usize, os: *mut basic_ostream) {
    universal_print_char_array_i8(begin, len, os);
}

/// Prints a (const) char8_t array of 'len' elements, starting at address
/// 'begin'.
pub unsafe fn universal_print_array_u8(begin: *const u8, len: usize, os: *mut basic_ostream) {
    universal_print_char_array_u8(begin, len, os);
}

/// Prints a (const) char16_t array of 'len' elements, starting at address
/// 'begin'.
pub unsafe fn universal_print_array_u16(begin: *const u16, len: usize, os: *mut basic_ostream) {
    universal_print_char_array_u16(begin, len, os);
}

/// Prints a (const) char32_t array of 'len' elements, starting at address
/// 'begin'.
pub unsafe fn universal_print_array_u32(begin: *const u32, len: usize, os: *mut basic_ostream) {
    universal_print_char_array_u32(begin, len, os);
}

/// Prints a (const) wchar_t array of 'len' elements, starting at address
/// 'begin'.
pub unsafe fn universal_print_array_i32(begin: *const i32, len: usize, os: *mut basic_ostream) {
    universal_print_char_array_i32(begin, len, os);
}

pub unsafe fn get_length<Char: Copy, T: Copy>(s: *const Char) -> usize
where
    T: Length<Char>,
{
    <T as Length<Char>>::length(s)
}

pub unsafe fn get_length_i32(s: *const i32) -> usize { CharTraitsI32::length_2(s) }

/// Prints a null-terminated C-style string to the ostream.
pub unsafe fn print_c_string_to<Char: Copy, T: Copy>(s: *const Char, os: *mut basic_ostream)
where
    *const Char: PrintCharsAsStringTo,
    T: Length<Char>,
{
    if s.is_null() {
        print_str(os, c"NULL".as_ptr());
    } else {
        print_str(basic_ostream::shl_void(os, s as *const rt::c_void), c" pointing to ".as_ptr());
        <*const Char as PrintCharsAsStringTo>::print_chars_as_string_to(s, get_length::<Char, T>(s), os);
    }
}

pub unsafe fn print_c_string_to_i32(s: *const i32, os: *mut basic_ostream) {
    if s.is_null() {
        print_str(os, c"NULL".as_ptr());
    } else {
        print_str(basic_ostream::shl_void(os, s as *const rt::c_void), c" pointing to ".as_ptr());
        print_chars_as_string_to_i32(s, get_length_i32(s), os);
    }
}

pub unsafe fn print_to_str(s: *const i8, os: *mut basic_ostream) { print_c_string_to::<i8, CharTraitsI8>(s, os); }

pub unsafe fn print_to_ptr(s: *const u8, os: *mut basic_ostream) { print_c_string_to::<u8, CharTraitsU8>(s, os); }

pub unsafe fn print_to_u16_ptr(s: *const u16, os: *mut basic_ostream) {
    print_c_string_to::<u16, CharTraitsU16>(s, os);
}

pub unsafe fn print_to_u32_ptr(s: *const u32, os: *mut basic_ostream) {
    print_c_string_to::<u32, CharTraitsU32>(s, os);
}

pub unsafe fn print_to_i32_ptr(s: *const i32, os: *mut basic_ostream) { print_c_string_to_i32(s, os); }

pub unsafe fn contains_unprintable_control_codes(str_: *const i8, length: usize) -> bool {
    let mut s = str_ as *const u8;
    for _ in 0..length {
        let ch = *s;
        s = s.add(1);
        if iscntrl(ch as i32) != 0 {
            match ch {
                b'\t' | b'\n' | b'\r' => {}
                _ => return true,
            }
        }
    }
    false
}

pub unsafe fn is_utf8_trail_byte(t: u8) -> bool { 0x80 <= t && t <= 0xbf }

pub unsafe fn is_valid_utf8(str_: *const i8, length: usize) -> bool {
    let s = str_ as *const u8;
    let mut i: usize = 0;
    while i < length {
        let lead = *s.add(i);
        i += 1;
        if lead <= 0x7f {
            // single-byte character (ASCII) 0..7F
            continue;
        }
        if lead < 0xc2 {
            // trail byte or non-shortest form
            return false;
        } else if lead <= 0xdf && i.wrapping_add(1) <= length && is_utf8_trail_byte(*s.add(i)) {
            i = i.wrapping_add(1); // 2-byte character
        } else if 0xe0 <= lead
            && lead <= 0xef
            && i.wrapping_add(2) <= length
            && is_utf8_trail_byte(*s.add(i))
            && is_utf8_trail_byte(*s.add(i.wrapping_add(1)))
            && (lead != 0xe0 || *s.add(i) >= 0xa0)
            && (lead != 0xed || *s.add(i) < 0xa0)
        {
            // check for non-shortest form and surrogate
            i = i.wrapping_add(2); // 3-byte character
        } else if 0xf0 <= lead
            && lead <= 0xf4
            && i.wrapping_add(3) <= length
            && is_utf8_trail_byte(*s.add(i))
            && is_utf8_trail_byte(*s.add(i.wrapping_add(1)))
            && is_utf8_trail_byte(*s.add(i.wrapping_add(2)))
            && (lead != 0xf0 || *s.add(i) >= 0x90)
            && (lead != 0xf4 || *s.add(i) < 0x90)
        {
            // check for non-shortest form
            i = i.wrapping_add(3); // 4-byte character
        } else {
            return false;
        }
    }
    true
}

pub unsafe fn conditional_print_as_text(str_: *const i8, length: usize, os: *mut basic_ostream) {
    if !contains_unprintable_control_codes(str_, length) && is_valid_utf8(str_, length) {
        print_str(
            print_string_view(
                print_str(os, c"\n    As Text: \"".as_ptr()),
                basic_string_view::<i8, CharTraitsI8>::with_s(str_, length),
            ),
            c"\"".as_ptr(),
        );
    }
}

pub unsafe fn print_string_to(s: basic_string_view<i8, CharTraitsI8>, os: *mut basic_ostream) {
    if matches!(print_chars_as_string_to_i8(s.data(), s.size(), os), CharFormat::HexEscape) {
        if *FLAGS_GTEST_PRINT_UTF8.p() {
            conditional_print_as_text(s.data(), s.size(), os);
        }
    }
}

pub unsafe fn print_u8_string_to(s: basic_string_view<u8, CharTraitsU8>, os: *mut basic_ostream) {
    print_chars_as_string_to_u8(s.data(), s.size(), os);
}

pub unsafe fn print_u16_string_to(s: basic_string_view<u16, CharTraitsU16>, os: *mut basic_ostream) {
    print_chars_as_string_to_u16(s.data(), s.size(), os);
}

pub unsafe fn print_u32_string_to(s: basic_string_view<u32, CharTraitsU32>, os: *mut basic_ostream) {
    print_chars_as_string_to_u32(s.data(), s.size(), os);
}

pub unsafe fn print_wide_string_to(s: basic_string_view<i32, CharTraitsI32>, os: *mut basic_ostream) {
    print_chars_as_string_to_i32(s.data(), s.size(), os);
}
