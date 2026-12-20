// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/char-predicates-inl.h, src/strings/char-predicates.cc, src/strings/char-predicates.h

use crate::imports::{u_charType_78, u_hasBinaryProperty_78};
use crate::lib::third_party::icu::source::common::unicode::uchar::{UCHAR_ID_CONTINUE, UCHAR_ID_START, U_SPACE_SEPARATOR};
use crate::src::base::bounds::{
    IsInRange_i32_i8, IsInRange_u16_i8, IsInRange_u32_i32, IsInRange_u32_i8, IsInRange_u8_i8,
    base_IsInRange_T_T_T_20_32219, base_IsInRange_T_T_T_20_3e54d,
};
use crate::src::strings::unicode::IsLineTerminator;

// Unicode character predicates as defined by ECMA-262, 3rd,
// used for lexical analysis.

// Include the non-inl header before the rest of the headers.

/// If c is in 'A'-'Z' or 'a'-'z', return its lower-case.
/// Else, return something outside of 'A'-'Z' and 'a'-'z'.
/// Note: it ignores LOCALE.
#[inline]
pub unsafe fn AsciiAlphaToLower(c: u32) -> i32 { (c | 0x20) as i32 }

#[inline]
pub unsafe fn IsCarriageReturn(c: u32) -> bool { c == 0x000D }

#[inline]
pub unsafe fn IsLineFeed(c: u32) -> bool { c == 0x000A }

#[inline]
pub unsafe fn IsAlphaNumeric(c: u32) -> bool {
    IsInRange_i32_i8(AsciiAlphaToLower(c), b'a' as i8, b'z' as i8) || IsDecimalDigit(c)
}

#[inline]
pub unsafe fn IsDecimalDigit(c: u32) -> bool {
    // ECMA-262, 3rd, 7.8.3 (p 16)
    IsInRange_u32_i8(c, b'0' as i8, b'9' as i8)
}

#[inline]
pub unsafe fn IsHexDigit(c: u32) -> bool {
    // ECMA-262, 3rd, 7.6 (p 15)
    IsDecimalDigit(c) || IsInRange_i32_i8(AsciiAlphaToLower(c), b'a' as i8, b'f' as i8)
}

#[inline]
pub unsafe fn IsOctalDigit(c: u32) -> bool {
    // ECMA-262, 6th, 7.8.3
    IsInRange_u32_i8(c, b'0' as i8, b'7' as i8)
}

#[inline]
pub unsafe fn IsNonOctalDecimalDigit(c: u32) -> bool { IsInRange_u32_i8(c, b'8' as i8, b'9' as i8) }

#[inline]
pub unsafe fn IsBinaryDigit(c: u32) -> bool {
    // ECMA-262, 6th, 7.8.3
    c == b'0' as u32 || c == b'1' as u32
}

#[inline]
pub unsafe fn IsAscii(c: u32) -> bool { (c & !0x7F) == 0 }

#[inline]
pub unsafe fn IsAsciiLower_i8(c: i8) -> bool { base_IsInRange_T_T_T_20_32219(c, b'a' as i8, b'z' as i8) }

#[inline]
pub unsafe fn IsAsciiLower_u8(c: u8) -> bool { IsInRange_u8_i8(c, b'a' as i8, b'z' as i8) }

#[inline]
pub unsafe fn IsAsciiLower_u32(c: u32) -> bool { IsInRange_u32_i8(c, b'a' as i8, b'z' as i8) }

#[inline]
pub unsafe fn IsAsciiUpper_u32(c: u32) -> bool { IsInRange_u32_i8(c, b'A' as i8, b'Z' as i8) }

#[inline]
pub unsafe fn IsAsciiUpper_u16(c: u16) -> bool { IsInRange_u16_i8(c, b'A' as i8, b'Z' as i8) }

#[inline]
pub unsafe fn ToAsciiUpper(c: u32) -> u32 { c & !((IsAsciiLower_u32(c) as u32) << 5) }

#[inline]
pub unsafe fn ToAsciiLower(c: u32) -> u32 { c | ((IsAsciiUpper_u32(c) as u32) << 5) }

#[inline]
pub unsafe fn IsRegExpWord(c: u32) -> bool { IsAlphaNumeric(c) || c == b'_' as u32 }

/// Constexpr cache table for character flags.
pub type OneByteCharFlags = u32;
pub const kIsIdentifierStart: OneByteCharFlags = 1 << 0;
pub const kIsIdentifierPart: OneByteCharFlags = 1 << 1;
pub const kIsWhiteSpace: OneByteCharFlags = 1 << 2;
pub const kIsWhiteSpaceOrLineTerminator: OneByteCharFlags = 1 << 3;
pub const kMaybeLineEnd: OneByteCharFlags = 1 << 4;

pub static kOneByteCharFlags: rt::Const<[u8; 256]> = rt::Const::new([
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
pub unsafe fn IsIdentifierStart(c: u32) -> bool {
    if !IsInRange_u32_i32(c, 0, 255) {
        return IsIdentifierStartSlow(c);
    }
    (*(kOneByteCharFlags.p() as *const u8).offset(c as isize) as i32 & kIsIdentifierStart as i32) != 0
}

/// https://tc39.es/ecma262/#sec-names-and-keywords
/// This includes \u200c and \u200d, and ID_Continue according to
/// http://www.unicode.org/reports/tr31/, which consists of ID_Start,
/// the categories 'Mn', 'Mc', 'Nd', 'Pc', but excluding properties
/// 'Pattern_Syntax' or 'Pattern_White_Space'.
#[inline]
pub unsafe fn IsIdentifierPart(c: u32) -> bool {
    if !IsInRange_u32_i32(c, 0, 255) {
        return IsIdentifierPartSlow(c);
    }
    (*(kOneByteCharFlags.p() as *const u8).offset(c as isize) as i32 & kIsIdentifierPart as i32) != 0
}

/// ES6 draft section 11.2
/// This includes all code points of Unicode category 'Zs'.
/// Further included are \u0009, \u000b, \u000c, and \ufeff.
#[inline]
pub unsafe fn IsWhiteSpace(c: u32) -> bool {
    if !IsInRange_u32_i32(c, 0, 255) {
        return IsWhiteSpaceSlow(c);
    }
    (*(kOneByteCharFlags.p() as *const u8).offset(c as isize) as i32 & kIsWhiteSpace as i32) != 0
}

/// WhiteSpace and LineTerminator according to ES6 draft section 11.2 and 11.3
/// This includes all the characters with Unicode category 'Z' (= Zs+Zl+Zp)
/// as well as \u0009 - \u000d and \ufeff.
#[inline]
pub unsafe fn IsWhiteSpaceOrLineTerminator(c: u32) -> bool {
    if !IsInRange_u32_i32(c, 0, 255) {
        return IsWhiteSpaceOrLineTerminatorSlow(c);
    }
    (*(kOneByteCharFlags.p() as *const u8).offset(c as isize) as i32 & kIsWhiteSpaceOrLineTerminator as i32) != 0
}

#[inline]
pub unsafe fn IsLineTerminatorSequence_u8(c: u8, next: u8) -> bool {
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
pub unsafe fn IsLineTerminatorSequence_u16(c: u16, next: u16) -> bool {
    if (*(kOneByteCharFlags.p() as *const u8).offset(c as u8 as isize) as i32 & kMaybeLineEnd as i32) != 0 {
        if c == b'\n' as u16 {
            return true;
        }
        if c == 13 {
            return next != b'\n' as u16;
        }
        return base_IsInRange_T_T_T_20_3e54d(c as u32, 0x2028, 0x2029);
    }
    false
}

/// https://tc39.es/ecma262/#sec-names-and-keywords Names and Keywords
/// UnicodeIDStart, '$', '_' and '\'
pub unsafe fn IsIdentifierStartSlow(c: u32) -> bool {
    // cannot use u_isIDStart because it does not work for
    // Other_ID_Start characters.
    u_hasBinaryProperty_78(c as i32, UCHAR_ID_START) != 0
        || (c < 0x60 && (c == b'$' as u32 || c == 92 || c == b'_' as u32))
}

/// https://tc39.es/ecma262/#sec-names-and-keywords Names and Keywords
/// UnicodeIDContinue, '$', '_', '\', ZWJ, and ZWNJ
pub unsafe fn IsIdentifierPartSlow(c: u32) -> bool {
    // Can't use u_isIDPart because it does not work for
    // Other_ID_Continue characters.
    u_hasBinaryProperty_78(c as i32, UCHAR_ID_CONTINUE) != 0
        || (c < 0x60 && (c == b'$' as u32 || c == 92 || c == b'_' as u32))
        || c == 0x200C
        || c == 0x200D
}

/// https://tc39.es/ecma262/#sec-white-space White Space
/// gC=Zs, U+0009, U+000B, U+000C, U+FEFF
pub unsafe fn IsWhiteSpaceSlow(c: u32) -> bool {
    u_charType_78(c as i32) as i32 == U_SPACE_SEPARATOR as i32
        || (c < 0x0D && (c == 9 || c == 0x0B || c == 0x0C))
        || c == 0xFEFF
}

#[inline]
pub unsafe fn IsWhiteSpaceOrLineTerminatorSlow(c: u32) -> bool { IsWhiteSpaceSlow(c) || IsLineTerminator(c) }
