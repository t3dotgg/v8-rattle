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

use crate::lib::ios::{hex, ios_base, uppercase};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::string::{CharTraitsI32, string};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    is_x_digit, is_x_digit_i32, is_x_digit_u16, is_x_digit_u32, is_x_digit_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use crate::third_party::googletest::src::googletest::src::gtest_printers::{
    CharFormat, get_char_width_prefix, get_char_width_prefix_2, get_char_width_prefix_i32, get_char_width_prefix_u16,
    get_char_width_prefix_u32, get_char_width_prefix_u8, get_char_width_prefix_u8_2, is_printable_ascii,
    print_as_char_literal_to, print_as_string_literal_to, print_as_string_literal_to_i32,
    print_as_string_literal_to_i8, print_as_string_literal_to_u16, print_as_string_literal_to_u8, to_char32_i8,
};

/// Helpers for widening a character to char32_t. Since the standard does not
/// specify if char / wchar_t is signed or unsigned, it is important to first
/// convert it to the unsigned type of the same width before widening it to
/// char32_t.
pub unsafe fn to_char32_u16(in_: u16) -> u32 { in_ as u32 }

pub unsafe fn to_char32_u32(in_: u32) -> u32 { in_ }

pub unsafe fn to_char32_i32(in_: i32) -> u32 { in_ as u32 }

/// Prints c (of type char, char8_t, char16_t, char32_t, or wchar_t) as a
/// character literal without the quotes, escaping it when necessary; returns how
/// c was formatted.
pub unsafe fn print_as_char_literal_to_u16(c: u16, os: *mut ostream) -> CharFormat {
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
                let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::shl_i32(ostream::shl_2(ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_u32(c: u32, os: *mut ostream) -> CharFormat {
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
                let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::shl_i32(ostream::shl_2(ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_i8(c: i8, os: *mut ostream) -> CharFormat {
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
                let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::shl_i32(ostream::shl_2(ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

pub unsafe fn print_as_char_literal_to_i32(c: i32, os: *mut ostream) -> CharFormat {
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
                let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3));
                ostream::shl_i32(ostream::shl_2(ostream::shl_2(print_str(os, c"\\x".as_ptr()), Some(hex)), Some(uppercase)), u_c as i32);
                ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
                return CharFormat::HexEscape;
            }
        }
    }
    CharFormat::SpecialEscape
}

/// Prints a character c (of type char, char8_t, char16_t, char32_t, or wchar_t)
/// and its code. '\0' is printed as "'\\0'", other unprintable characters are
/// also properly escaped using the standard C++ escape sequence.
pub unsafe fn print_char_and_code_to_u16(c: u16, os: *mut ostream) {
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
    ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, string);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_u8(c: u8, os: *mut ostream) {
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
    ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, string);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_i8(c: i8, os: *mut ostream) {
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
    ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, string);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_u8_2(c: u8, os: *mut ostream) {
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
    ostream::shl_i32(print_str(os, c" (".as_ptr()), c as i32);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, string);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c as i32);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

pub unsafe fn print_char_and_code_to_i32(c: i32, os: *mut ostream) {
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
    ostream::shl_i32(print_str(os, c" (".as_ptr()), c);
    // For more convenience, we print c's code again in hexadecimal,
    // unless c was already printed in the form '\x##' or the code is in
    // [1, 9].
    if matches!(format, CharFormat::HexEscape) || (1 <= c && c <= 9) {
        // Do nothing.
    } else {
        {
            rt::temp!(t, string);
            print_string(print_str(os, c", 0x".as_ptr()), {
                String::format_hex_int(t.p(), c);
                t.live()
            });
        }
    }
    print_str(os, c")".as_ptr());
}

/// Prints the given array of characters to the ostream.  CharType must be either
/// char, char8_t, char16_t, char32_t, or wchar_t.
/// The array starts at begin (which may be nullptr) and contains len characters.
/// The array may include '\0' characters and may not be NUL-terminated.
pub unsafe fn print_chars_as_string_to_u16(begin: *const u16, len: usize, os: *mut ostream) -> CharFormat {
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

pub unsafe fn print_chars_as_string_to_u32(begin: *const u32, len: usize, os: *mut ostream) -> CharFormat {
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

pub unsafe fn print_chars_as_string_to_u8(begin: *const u8, len: usize, os: *mut ostream) -> CharFormat {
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

pub unsafe fn print_chars_as_string_to_i8(begin: *const i8, len: usize, os: *mut ostream) -> CharFormat {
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

pub unsafe fn print_chars_as_string_to_i32(begin: *const i32, len: usize, os: *mut ostream) -> CharFormat {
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

/// Prints a (const) char/wchar_t array of 'len' elements, starting at address
/// 'begin'.  CharType must be either char or wchar_t.
pub unsafe fn universal_print_char_array_u16(begin: *const u16, len: usize, os: *mut ostream) {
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

pub unsafe fn universal_print_char_array_u32(begin: *const u32, len: usize, os: *mut ostream) {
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

pub unsafe fn universal_print_char_array_u8(begin: *const u8, len: usize, os: *mut ostream) {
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

pub unsafe fn universal_print_char_array_i8(begin: *const i8, len: usize, os: *mut ostream) {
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

pub unsafe fn universal_print_char_array_i32(begin: *const i32, len: usize, os: *mut ostream) {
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

pub unsafe fn get_length(s: *const i32) -> usize { CharTraitsI32::length_2(s) }

/// Prints a null-terminated C-style string to the ostream.
pub unsafe fn print_c_string_to(s: *const i32, os: *mut ostream) {
    if s.is_null() {
        print_str(os, c"NULL".as_ptr());
    } else {
        print_str(ostream::shl_void(os, s as *const rt::c_void), c" pointing to ".as_ptr());
        print_chars_as_string_to_i32(s, get_length(s), os);
    }
}
