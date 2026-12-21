// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/char-predicates-inl.h, src/strings/char-predicates.cc, src/strings/char-predicates.h

use crate::imports::{u_char_type_78, u_has_binary_property_78};
use crate::lib::third_party::icu::source::common::unicode::uchar::{UCHAR_ID_CONTINUE, UCHAR_ID_START, U_SPACE_SEPARATOR};
use crate::src::base::bounds::{is_in_range_3, is_in_range_i32_i8, is_in_range_u32_i32, is_in_range_u32_i8};
use crate::src::strings::unicode::is_line_terminator;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[inline]
pub unsafe fn is_white_space_or_line_terminator_slow(c: u32) -> bool { is_white_space_slow(c) || is_line_terminator(c) }

// Unicode character predicates as defined by ECMA-262, 3rd,
// used for lexical analysis.

// Include the non-inl header before the rest of the headers.

/// If c is in 'A'-'Z' or 'a'-'z', return its lower-case.
/// Else, return something outside of 'A'-'Z' and 'a'-'z'.
/// Note: it ignores LOCALE.
#[inline]
pub unsafe fn ascii_alpha_to_lower(c: u32) -> i32 { (c | 0x20) as i32 }

#[inline]
pub unsafe fn is_carriage_return(c: u32) -> bool { c == 0x000D }

#[inline]
pub unsafe fn is_line_feed(c: u32) -> bool { c == 0x000A }

#[inline]
pub unsafe fn is_ascii_identifier(c: u32) -> bool { is_alpha_numeric(c) || c == b'$' as u32 || c == b'_' as u32 }

#[inline]
pub unsafe fn is_alpha_numeric(c: u32) -> bool {
    is_in_range_i32_i8(ascii_alpha_to_lower(c), b'a' as i8, b'z' as i8) || is_decimal_digit(c)
}

#[inline]
pub unsafe fn is_decimal_digit(c: u32) -> bool {
    // ECMA-262, 3rd, 7.8.3 (p 16)
    is_in_range_u32_i8(c, b'0' as i8, b'9' as i8)
}

#[inline]
pub unsafe fn is_hex_digit(c: u32) -> bool {
    // ECMA-262, 3rd, 7.6 (p 15)
    is_decimal_digit(c) || is_in_range_i32_i8(ascii_alpha_to_lower(c), b'a' as i8, b'f' as i8)
}

#[inline]
pub unsafe fn is_octal_digit(c: u32) -> bool {
    // ECMA-262, 6th, 7.8.3
    is_in_range_u32_i8(c, b'0' as i8, b'7' as i8)
}

#[inline]
pub unsafe fn is_non_octal_decimal_digit(c: u32) -> bool { is_in_range_u32_i8(c, b'8' as i8, b'9' as i8) }

#[inline]
pub unsafe fn is_binary_digit(c: u32) -> bool {
    // ECMA-262, 6th, 7.8.3
    c == b'0' as u32 || c == b'1' as u32
}

#[inline]
pub unsafe fn is_ascii(c: u32) -> bool { (c & !0x7F) == 0 }

pub trait IsInRange: Sized {
    unsafe fn is_in_range(value: Self, lower_limit: i8, higher_limit: i8) -> bool;
}

#[inline]
pub unsafe fn is_ascii_lower<Char: Copy>(c: Char) -> bool
where
    Char: IsInRange,
{
    <Char as IsInRange>::is_in_range(c, b'a' as i8, b'z' as i8)
}

#[inline]
pub unsafe fn is_ascii_upper<Char: Copy>(c: Char) -> bool
where
    Char: IsInRange,
{
    <Char as IsInRange>::is_in_range(c, b'A' as i8, b'Z' as i8)
}

#[inline]
pub unsafe fn to_ascii_upper(c: u32) -> u32 { c & !((is_ascii_lower(c) as u32) << 5) }

#[inline]
pub unsafe fn to_ascii_lower(c: u32) -> u32 { c | ((is_ascii_upper(c) as u32) << 5) }

#[inline]
pub unsafe fn is_regexp_word(c: u32) -> bool { is_alpha_numeric(c) || c == b'_' as u32 }

/// Constexpr cache table for character flags.
pub type OneByteCharFlags = u32;
pub const IS_IDENTIFIER_START: OneByteCharFlags = 1 << 0;
pub const IS_IDENTIFIER_PART: OneByteCharFlags = 1 << 1;
pub const IS_WHITE_SPACE: OneByteCharFlags = 1 << 2;
pub const IS_WHITE_SPACE_OR_LINE_TERMINATOR: OneByteCharFlags = 1 << 3;
pub const MAYBE_LINE_END: OneByteCharFlags = 1 << 4;

pub static ONE_BYTE_CHAR_FLAGS: rt::Const<[u8; 256]> = rt::Const::new([
    0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 24, 12, 12, 24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0,
    3, 0, 0, 0, 16, 16, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0, 3, 0, 0, 3, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 2, 0, 0, 3, 0,
    0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0, 3, 3, 3, 3, 3, 3, 3, 3,
]);

/// https://tc39.es/ecma262/#sec-names-and-keywords
/// This includes '_', '$' and '\', and ID_Start according to
/// http://www.unicode.org/reports/tr31/, which consists of categories
/// 'Lu', 'Ll', 'Lt', 'Lm', 'Lo', 'Nl', but excluding properties
/// 'Pattern_Syntax' or 'Pattern_White_Space'.
#[inline]
pub unsafe fn is_identifier_start(c: u32) -> bool {
    if !is_in_range_u32_i32(c, 0, 255) {
        return is_identifier_start_slow(c);
    }
    rt::dcheck!(
        is_identifier_start_slow(c)
            == ((*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_IDENTIFIER_START as i32) != 0)
    );
    (*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_IDENTIFIER_START as i32) != 0
}

/// https://tc39.es/ecma262/#sec-names-and-keywords
/// This includes \u200c and \u200d, and ID_Continue according to
/// http://www.unicode.org/reports/tr31/, which consists of ID_Start,
/// the categories 'Mn', 'Mc', 'Nd', 'Pc', but excluding properties
/// 'Pattern_Syntax' or 'Pattern_White_Space'.
#[inline]
pub unsafe fn is_identifier_part(c: u32) -> bool {
    if !is_in_range_u32_i32(c, 0, 255) {
        return is_identifier_part_slow(c);
    }
    rt::dcheck!(
        is_identifier_part_slow(c)
            == ((*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_IDENTIFIER_PART as i32) != 0)
    );
    (*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_IDENTIFIER_PART as i32) != 0
}

/// ES6 draft section 11.2
/// This includes all code points of Unicode category 'Zs'.
/// Further included are \u0009, \u000b, \u000c, and \ufeff.
#[inline]
pub unsafe fn is_white_space(c: u32) -> bool {
    if !is_in_range_u32_i32(c, 0, 255) {
        return is_white_space_slow(c);
    }
    rt::dcheck!(
        is_white_space_slow(c)
            == ((*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_WHITE_SPACE as i32) != 0)
    );
    (*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_WHITE_SPACE as i32) != 0
}

/// WhiteSpace and LineTerminator according to ES6 draft section 11.2 and 11.3
/// This includes all the characters with Unicode category 'Z' (= Zs+Zl+Zp)
/// as well as \u0009 - \u000d and \ufeff.
#[inline]
pub unsafe fn is_white_space_or_line_terminator(c: u32) -> bool {
    if !is_in_range_u32_i32(c, 0, 255) {
        return is_white_space_or_line_terminator_slow(c);
    }
    rt::dcheck!(
        is_white_space_or_line_terminator_slow(c)
            == ((*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32
                & IS_WHITE_SPACE_OR_LINE_TERMINATOR as i32)
                != 0)
    );
    (*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as isize) as i32 & IS_WHITE_SPACE_OR_LINE_TERMINATOR as i32) != 0
}

#[inline]
pub unsafe fn is_line_terminator_sequence_u8(c: u8, next: u8) -> bool {
    // One-byte: U+2028/U+2029 cannot occur, only \n and \r.
    if c == b'\n' {
        return true;
    }
    if c == 13 {
        return next != b'\n';
    }
    false
}

#[inline]
pub unsafe fn is_line_terminator_sequence_u16(c: u16, next: u16) -> bool {
    if (*ONE_BYTE_CHAR_FLAGS.p().cast::<u8>().offset(c as u8 as isize) as i32 & MAYBE_LINE_END as i32) != 0 {
        if c == b'\n' as u16 {
            return true;
        }
        if c == 13 {
            return next != b'\n' as u16;
        }
        return is_in_range_3(c as u32, 0x2028, 0x2029);
    }
    false
}

/// https://tc39.es/ecma262/#sec-names-and-keywords Names and Keywords
/// UnicodeIDStart, '$', '_' and '\'
pub unsafe fn is_identifier_start_slow(c: u32) -> bool {
    // cannot use u_isIDStart because it does not work for
    // Other_ID_Start characters.
    u_has_binary_property_78(c as i32, UCHAR_ID_START) != 0
        || (c < 0x60 && (c == b'$' as u32 || c == 92 || c == b'_' as u32))
}

/// https://tc39.es/ecma262/#sec-names-and-keywords Names and Keywords
/// UnicodeIDContinue, '$', '_', '\', ZWJ, and ZWNJ
pub unsafe fn is_identifier_part_slow(c: u32) -> bool {
    // Can't use u_isIDPart because it does not work for
    // Other_ID_Continue characters.
    u_has_binary_property_78(c as i32, UCHAR_ID_CONTINUE) != 0
        || (c < 0x60 && (c == b'$' as u32 || c == 92 || c == b'_' as u32))
        || c == 0x200C
        || c == 0x200D
}

/// https://tc39.es/ecma262/#sec-white-space White Space
/// gC=Zs, U+0009, U+000B, U+000C, U+FEFF
pub unsafe fn is_white_space_slow(c: u32) -> bool {
    u_char_type_78(c as i32) as i32 == U_SPACE_SEPARATOR as i32
        || (c < 0x0D && (c == 9 || c == 0x0B || c == 0x0C))
        || c == 0xFEFF
}
