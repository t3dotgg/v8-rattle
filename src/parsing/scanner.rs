// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/scanner-inl.h, src/parsing/scanner.cc, src/parsing/scanner.h

use crate::imports::strncmp;
use crate::lib::__algorithm::find_if::{
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_0ffc3,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9beeb,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9e6d5,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_b91a4,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_ba638,
    __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_d24c3,
};
use crate::lib::__memory::unique_ptr::unique_ptr_Utf16CharacterStream;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_i32;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::base::bounds::{base_IsInRange_T_T_T_20_3e54d, base_IsInRange_T_T_T_20_971a3};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::HexValue;
use crate::src::base::vector::{StaticOneByteVector, base_Vector_d161b};
use crate::src::base::vlq_base64::VLQBase64Decode;
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::numbers::conversions::{
    BinaryStringToDouble, HexStringToDouble, ImplicitOctalStringToDouble, NO_CONVERSION_FLAG, OctalStringToDouble,
    StringToDouble_Vector_const_u8,
};
use crate::src::objects::bigint::BigIntBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::parsing::keywords_gen::PerfectKeywordHash;
use crate::src::parsing::literal_buffer::LiteralBuffer;
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::strings::char_predicates::{
    AsciiAlphaToLower, IsBinaryDigit, IsCarriageReturn, IsDecimalDigit, IsHexDigit, IsIdentifierPart,
    IsIdentifierStart, IsLineFeed, IsNonOctalDecimalDigit, IsOctalDigit, IsWhiteSpace, IsWhiteSpaceOrLineTerminator,
};
use crate::src::strings::unicode::{IsLineTerminator, IsStringLiteralLineTerminator, Utf16};
use crate::src::zone::zone::Zone;

#[inline(always)]
pub unsafe fn KeywordOrIdentifierToken(input: *const u8, input_length: i32) -> Token_Value {
    PerfectKeywordHash::GetToken(input as *const i8, input_length)
}

// Make sure tokens are stored as a single byte.
const _: () = assert!(size_of::<Token_Value>() == 1);

/// Table of one-character tokens, by character (0x00..0x7F only).
pub static one_char_tokens: rt::Const<[Token_Value; 128]> = rt::Const::new([
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kWhitespace,
    Token::kWhitespace,
    Token::kWhitespace,
    Token::kWhitespace,
    Token::kWhitespace,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kIllegal,
    Token::kWhitespace,
    Token::kNot,
    Token::kString,
    Token::kPrivateName,
    Token::kIdentifier,
    Token::kMod,
    Token::kBitAnd,
    Token::kString,
    Token::kLeftParen,
    Token::kRightParen,
    Token::kMul,
    Token::kAdd,
    Token::kComma,
    Token::kSub,
    Token::kPeriod,
    Token::kDiv,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kNumber,
    Token::kColon,
    Token::kSemicolon,
    Token::kLessThan,
    Token::kAssign,
    Token::kGreaterThan,
    Token::kConditional,
    Token::kIllegal,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kLeftBracket,
    Token::kIdentifier,
    Token::kRightBracket,
    Token::kBitXor,
    Token::kIdentifier,
    Token::kTemplateSpan,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kIdentifier,
    Token::kLeftBrace,
    Token::kBitOr,
    Token::kRightBrace,
    Token::kBitNot,
    Token::kIllegal,
]);

impl Scanner {
    #[inline(always)]
    pub unsafe fn ScanIdentifierOrKeyword(this: *mut Self) -> Token_Value {
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        Self::ScanIdentifierOrKeywordInner(this)
    }
}

/// Character flags for the fast path of scanning a keyword or identifier token.
pub type ScanFlags = u8;
pub mod scan_flags {
    pub const kTerminatesLiteral: u8 = 1 << 0;
    /// "Cannot" rather than "can" so that this flag can be ORed together across
    /// multiple characters.
    pub const kCannotBeKeyword: u8 = 1 << 1;
    pub const kCannotBeKeywordStart: u8 = 1 << 2;
    pub const kStringTerminator: u8 = 1 << 3;
    pub const kIdentifierNeedsSlowPath: u8 = 1 << 4;
    pub const kMultilineCommentCharacterNeedsSlowPath: u8 = 1 << 5;
}

#[inline]
pub unsafe fn TerminatesLiteral(scan_flags: u8) -> bool { (scan_flags & scan_flags::kTerminatesLiteral) != 0 }

#[inline]
pub unsafe fn CanBeKeyword(scan_flags: u8) -> bool { (scan_flags & scan_flags::kCannotBeKeyword) == 0 }

#[inline]
pub unsafe fn IdentifierNeedsSlowPath(scan_flags: u8) -> bool {
    (scan_flags & scan_flags::kIdentifierNeedsSlowPath) != 0
}

#[inline]
pub unsafe fn MultilineCommentCharacterNeedsSlowPath(scan_flags: u8) -> bool {
    (scan_flags & scan_flags::kMultilineCommentCharacterNeedsSlowPath) != 0
}

#[inline]
pub unsafe fn MayTerminateString(scan_flags: u8) -> bool { (scan_flags & scan_flags::kStringTerminator) != 0 }

/// Table of precomputed scan flags for the 128 ASCII characters, for branchless
/// flag calculation during the scan.
pub static character_scan_flags: rt::Const<[u8; 128]> = rt::Const::new([
    5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 45, 5, 5, 45, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 13, 5, 6,
    5, 5, 13, 5, 5, 37, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6,
    6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 5, 29, 5, 5, 6, 5, 0, 0, 0, 0, 0, 0, 0, 4, 0, 6, 4, 0, 4, 0, 0, 0,
    6, 0, 0, 0, 0, 0, 0, 4, 0, 6, 5, 5, 5, 5, 5,
]);

#[inline]
pub unsafe fn CharCanBeKeyword(c: u32) -> bool {
    (c as usize) < rt::len(character_scan_flags.p())
        && CanBeKeyword(*(character_scan_flags.p() as *const u8).offset(c as isize))
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn ScanIdentifierOrKeywordInner(this: *mut Self) -> Token_Value {
        let mut escaped = false;
        let mut can_be_keyword = true;
        const { assert!(rt::len(character_scan_flags.p()) == (Self::kMaxAscii + 1) as usize) };
        if (*this).c0_ <= Self::kMaxAscii as u32 {
            if (*this).c0_ != 92 {
                let mut scan_flags = *(character_scan_flags.p() as *const u8).offset((*this).c0_ as isize);
                const { assert!(scan_flags::kCannotBeKeywordStart as i32 == (scan_flags::kCannotBeKeyword as i32) << 1) };
                scan_flags >>= 1;
                // Make sure the shifting above doesn't set IdentifierNeedsSlowPath.
                // Otherwise we'll fall into the slow path after scanning the identifier.
                Self::AddLiteralChar(this, (*this).c0_ as i8);
                // Characters consumed by the scan are bulk-appended to the literal
                // buffer via the range callback, which is considerably faster than
                // adding them one by one inside the per-character check.
                Self::internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_612_d6217(
                    this,
                    Scanner_ScanIdentifierOrKeywordInner_Lambda_286 { scan_flags: &raw mut scan_flags },
                    Scanner_ScanIdentifierOrKeywordInner_Lambda_300 { this_: this },
                );
                if !IdentifierNeedsSlowPath(scan_flags) {
                    if !CanBeKeyword(scan_flags) {
                        return Token::kIdentifier;
                    }
                    // Could be a keyword or identifier.
                    let chars = LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars);
                    return KeywordOrIdentifierToken(chars.begin(), chars.length());
                }
                can_be_keyword = CanBeKeyword(scan_flags);
            } else {
                // Special case for escapes at the start of an identifier.
                escaped = true;
                let c = Self::ScanIdentifierUnicodeEscape(this);
                if c == 92 || !IsIdentifierStart(c) {
                    return Token::kIllegal;
                }
                Self::AddLiteralChar_u32(this, c);
                can_be_keyword = CharCanBeKeyword(c);
            }
        }
        Self::ScanIdentifierOrKeywordInnerSlow(this, escaped, can_be_keyword)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_ScanIdentifierOrKeywordInner_Lambda_286 {
    pub scan_flags: *mut u8,
}

impl Scanner_ScanIdentifierOrKeywordInner_Lambda_286 {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::kMaxAscii as u32 {
            // A non-ascii character means we need to drop through to the
            // slow path.
            // TODO(leszeks): This would be most efficient as a goto to the
            // slow path, check codegen and maybe use a bool instead.
            *(*this).scan_flags |= scan_flags::kIdentifierNeedsSlowPath;
            return true;
        }
        let char_flags = *(character_scan_flags.p() as *const u8).offset(c0 as isize);
        *(*this).scan_flags |= char_flags;
        TerminatesLiteral(char_flags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_ScanIdentifierOrKeywordInner_Lambda_300 {
    pub this_: *mut Scanner,
}

impl Scanner_ScanIdentifierOrKeywordInner_Lambda_300 {
    #[inline]
    pub unsafe fn call(this: *const Self, start: *const u16, end: *const u16) {
        LiteralBuffer::AddRangeFromUtf16(&raw mut (*Scanner::next((*this).this_)).literal_chars, start, end);
    }
}

impl Scanner {
    #[inline(always)]
    pub unsafe fn SkipWhiteSpace(this: *mut Self) -> Token_Value {
        if !IsWhiteSpaceOrLineTerminator((*this).c0_) {
            return Token::kIllegal;
        }
        if !(*Self::next(this)).after_line_terminator && IsLineTerminator((*this).c0_) {
            (*Self::next(this)).after_line_terminator = true;
        }
        // Advance as long as character is a WhiteSpace or LineTerminator.
        let mut hint = b' ' as u32;
        Self::internal_AdvanceUntil_Lambda_Lambda_607_37418(
            this,
            Scanner_SkipWhiteSpace_Lambda { this_: this, hint: &raw mut hint },
        );
        Token::kWhitespace
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_SkipWhiteSpace_Lambda {
    pub this_: *mut Scanner,
    pub hint: *mut u32,
}

impl Scanner_SkipWhiteSpace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 == *(*this).hint {
            return false;
        }
        if IsWhiteSpaceOrLineTerminator(c0) {
            if !(*Scanner::next((*this).this_)).after_line_terminator && IsLineTerminator(c0) {
                (*Scanner::next((*this).this_)).after_line_terminator = true;
            }
            *(*this).hint = c0;
            return false;
        }
        true
    }
}

impl Scanner {
    /// Scans a single JavaScript token.
    #[inline(always)]
    pub unsafe fn ScanSingleToken(this: *mut Self) -> Token_Value {
        let old_saw_non_comment = (*this).saw_non_comment_;
        // Assume the token we'll parse is not a comment; if it is, saw_non_comment_
        // is restored.
        (*this).saw_non_comment_ = true;
        let mut token: Token_Value = 0;
        loop {
            'next: {
                (*Self::next(this)).location.beg_pos = Self::source_pos(this);
                if (*this).c0_ <= Self::kMaxAscii as u32 {
                    token = *(one_char_tokens.p() as *const Token_Value).offset((*this).c0_ as isize);
                    match token {
                        Token::kLeftParen
                        | Token::kRightParen
                        | Token::kLeftBrace
                        | Token::kRightBrace
                        | Token::kLeftBracket
                        | Token::kRightBracket
                        | Token::kColon
                        | Token::kSemicolon
                        | Token::kComma
                        | Token::kBitNot
                        | Token::kIllegal => {
                            // One character tokens.
                            return Self::Select(this, token);
                        }
                        Token::kConditional => {
                            // ? ?. ?? ??=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'.' as u32 {
                                Self::Advance_0(this);
                                if !IsDecimalDigit((*this).c0_) {
                                    return Token::kQuestionPeriod;
                                }
                                Self::PushBack(this, b'.' as u32);
                            } else if (*this).c0_ == b'?' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kAssignNullish, Token::kNullish);
                            }
                            return Token::kConditional;
                        }
                        Token::kString => return Self::ScanString(this),
                        Token::kLessThan => {
                            // < <= << <<= <!--
                            Self::Advance_0(this);
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kLessThanEq);
                            }
                            if (*this).c0_ == b'<' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kAssignShl, Token::kShl);
                            }
                            if (*this).c0_ == b'!' as u32 {
                                token = Self::ScanHtmlComment(this);
                                break 'next;
                            }
                            return Token::kLessThan;
                        }
                        Token::kGreaterThan => {
                            // > >= >> >>= >>> >>>=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kGreaterThanEq);
                            }
                            if (*this).c0_ == b'>' as u32 {
                                // >> >>= >>> >>>=
                                Self::Advance_0(this);
                                if (*this).c0_ == b'=' as u32 {
                                    return Self::Select(this, Token::kAssignSar);
                                }
                                if (*this).c0_ == b'>' as u32 {
                                    return Self::Select_u32(this, b'=' as u32, Token::kAssignShr, Token::kShr);
                                }
                                return Token::kSar;
                            }
                            return Token::kGreaterThan;
                        }
                        Token::kAssign => {
                            // = == === =>
                            Self::Advance_0(this);
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kEqStrict, Token::kEq);
                            }
                            if (*this).c0_ == b'>' as u32 {
                                return Self::Select(this, Token::kArrow);
                            }
                            return Token::kAssign;
                        }
                        Token::kNot => {
                            // ! != !==
                            Self::Advance_0(this);
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kNotEqStrict, Token::kNotEq);
                            }
                            return Token::kNot;
                        }
                        Token::kAdd => {
                            // + ++ +=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'+' as u32 {
                                return Self::Select(this, Token::kInc);
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignAdd);
                            }
                            return Token::kAdd;
                        }
                        Token::kSub => {
                            // - -- --> -=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'-' as u32 {
                                Self::Advance_0(this);
                                if (*this).c0_ == b'>' as u32 && (*Self::next(this)).after_line_terminator {
                                    // For compatibility with SpiderMonkey, we skip lines that
                                    // start with an HTML comment end '-->'.
                                    token = Self::SkipSingleHTMLComment(this);
                                    break 'next;
                                }
                                return Token::kDec;
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignSub);
                            }
                            return Token::kSub;
                        }
                        Token::kMul => {
                            // * *=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'*' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kAssignExp, Token::kExp);
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignMul);
                            }
                            return Token::kMul;
                        }
                        Token::kMod => {
                            // % %=
                            return Self::Select_u32(this, b'=' as u32, Token::kAssignMod, Token::kMod);
                        }
                        Token::kDiv => {
                            // /  // /* /=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'/' as u32 {
                                (*this).saw_non_comment_ = old_saw_non_comment;
                                let c = Self::Peek(this);
                                if c == b'#' as u32 || c == b'@' as u32 {
                                    Self::Advance_0(this);
                                    Self::Advance_0(this);
                                    token = Self::SkipMagicComment(this, c);
                                    break 'next;
                                }
                                token = Self::SkipSingleLineComment(this);
                                break 'next;
                            }
                            if (*this).c0_ == b'*' as u32 {
                                (*this).saw_non_comment_ = old_saw_non_comment;
                                token = Self::SkipMultiLineComment(this);
                                break 'next;
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignDiv);
                            }
                            return Token::kDiv;
                        }
                        Token::kBitAnd => {
                            // & && &= &&=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'&' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kAssignAnd, Token::kAnd);
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignBitAnd);
                            }
                            return Token::kBitAnd;
                        }
                        Token::kBitOr => {
                            // | || |= ||=
                            Self::Advance_0(this);
                            if (*this).c0_ == b'|' as u32 {
                                return Self::Select_u32(this, b'=' as u32, Token::kAssignOr, Token::kOr);
                            }
                            if (*this).c0_ == b'=' as u32 {
                                return Self::Select(this, Token::kAssignBitOr);
                            }
                            return Token::kBitOr;
                        }
                        Token::kBitXor => {
                            // ^ ^=
                            return Self::Select_u32(this, b'=' as u32, Token::kAssignBitXor, Token::kBitXor);
                        }
                        Token::kPeriod => {
                            // . Number
                            Self::Advance_0(this);
                            if IsDecimalDigit((*this).c0_) {
                                return Self::ScanNumber(this, true);
                            }
                            if (*this).c0_ == b'.' as u32 {
                                if Self::Peek(this) == b'.' as u32 {
                                    Self::Advance_0(this);
                                    Self::Advance_0(this);
                                    return Token::kEllipsis;
                                }
                            }
                            return Token::kPeriod;
                        }
                        Token::kTemplateSpan => {
                            Self::Advance_0(this);
                            return Self::ScanTemplateSpan(this);
                        }
                        Token::kPrivateName => {
                            if Self::source_pos(this) == 0 && Self::Peek(this) == b'!' as u32 {
                                token = Self::SkipSingleLineComment(this);
                                break 'next;
                            }
                            return Self::ScanPrivateName(this);
                        }
                        Token::kWhitespace => {
                            token = Self::SkipWhiteSpace(this);
                            break 'next;
                        }
                        Token::kNumber => return Self::ScanNumber(this, false),
                        Token::kIdentifier => return Self::ScanIdentifierOrKeyword(this),
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                }
                if IsIdentifierStart((*this).c0_)
                    || (Self::CombineSurrogatePair(this) && IsIdentifierStart((*this).c0_))
                {
                    return Self::ScanIdentifierOrKeyword(this);
                }
                if (*this).c0_ == Self::kEndOfInput {
                    return if Utf16CharacterStream::has_parser_error((*this).source_) {
                        Token::kIllegal
                    } else {
                        Token::kEos
                    };
                }
                token = Self::SkipWhiteSpace(this);
                // Continue scanning for tokens as long as we're just skipping whitespace.
            }
            if token != Token::kWhitespace {
                break;
            }
        }
        token
    }

    /// Performance hack: pass through a pre-calculated "next()" value to avoid
    /// having to re-calculate it in Scan. You'd think the compiler would be able
    /// to hoist the next() calculation out of the inlined Scan method, but seems
    /// that pointer aliasing analysis fails show that this is safe.
    #[inline(always)]
    pub unsafe fn Scan_TokenDesc_ptr(this: *mut Self, next_desc: *mut Scanner_TokenDesc) {
        (*next_desc).token = Self::ScanSingleToken(this);
        (*next_desc).location.end_pos = Self::source_pos(this);
    }

    #[inline(always)]
    pub unsafe fn Scan(this: *mut Self) { Self::Scan_TokenDesc_ptr(this, (*this).next_); }
}

// Features shared by parsing and pre-parsing scanners.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_ErrorState {
    pub message_stack_: *mut MessageTemplate,
    pub old_message_: MessageTemplate,
    pub location_stack_: *mut Scanner_Location,
    pub old_location_: Scanner_Location,
}

impl rt::Destroy for Scanner_ErrorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scanner_ErrorState) { Scanner_ErrorState::dtor(this) }
}

impl Scanner_ErrorState {
    #[inline]
    pub unsafe fn new(message_stack: *mut MessageTemplate, location_stack: *mut Scanner_Location) -> Self {
        let this = Self {
            message_stack_: message_stack,
            old_message_: *message_stack,
            location_stack_: location_stack,
            old_location_: *location_stack,
        };
        *this.message_stack_ = message_template::kNone;
        *this.location_stack_ = Scanner_Location::invalid();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(*this).message_stack_ = (*this).old_message_;
        *(*this).location_stack_ = (*this).old_location_;
    }

    #[inline]
    pub unsafe fn MoveErrorTo(this: *mut Self, dest: *mut Scanner_TokenDesc) {
        if *(*this).message_stack_ == message_template::kNone {
            return;
        }
        if (*dest).invalid_template_escape_message == message_template::kNone {
            (*dest).invalid_template_escape_message = *(*this).message_stack_;
            (*dest).invalid_template_escape_location = *(*this).location_stack_;
        }
        *(*this).message_stack_ = message_template::kNone;
        *(*this).location_stack_ = Scanner_Location::invalid();
    }
}

// ----------------------------------------------------------------------------
// Scanner::BookmarkScope

pub static Scanner_BookmarkScope_kNoBookmark: rt::Const<usize> = rt::Const::new(usize::MAX - 1);

pub static Scanner_BookmarkScope_kBookmarkWasApplied: rt::Const<usize> = rt::Const::new(usize::MAX);

impl Scanner_BookmarkScope {
    pub unsafe fn Set(this: *mut Self, position: usize) { (*this).bookmark_ = position; }

    pub unsafe fn Apply(this: *mut Self) {
        if (*this).had_parser_error_ {
            Scanner::set_parser_error((*this).scanner_);
        } else {
            Scanner::reset_parser_error_flag((*this).scanner_);
            Scanner::SeekNext((*this).scanner_, (*this).bookmark_);
        }
        (*this).bookmark_ = *Scanner_BookmarkScope_kBookmarkWasApplied.p();
    }

    pub unsafe fn HasBeenSet(this: *const Self) -> bool {
        (*this).bookmark_ != *Scanner_BookmarkScope_kNoBookmark.p()
            && (*this).bookmark_ != *Scanner_BookmarkScope_kBookmarkWasApplied.p()
    }

    pub unsafe fn HasBeenApplied(this: *const Self) -> bool {
        (*this).bookmark_ == *Scanner_BookmarkScope_kBookmarkWasApplied.p()
    }
}

impl Scanner {
    // ----------------------------------------------------------------------------
    // Scanner

    pub unsafe fn ctor(this: *mut Self, source: *mut Utf16CharacterStream, flags: UnoptimizedCompileFlags) {
        (*this).flags_ = flags;
        (*this).source_ = source;
        rt::construct_array(
            &raw mut (*this).token_storage_ as *mut Scanner_TokenDesc,
            rt::len(&raw const (*this).token_storage_),
            |e_1| *e_1 = Scanner_TokenDesc::new(),
        );
        (*this).found_html_comment_ = false;
        (*this).debug_magic_comment_locations_ = Scanner_DebugMagicCommentLocations::new();
        (*this).saw_source_mapping_url_magic_comment_at_sign_ = false;
        (*this).saw_magic_comment_compile_hints_all_ = false;
        (*this).saw_non_comment_ = false;
        (*this).per_function_compile_hint_positions_ = vector_i32::new();
        (*this).per_function_compile_hint_positions_idx_ = 0;
        (*this).octal_pos_ = Scanner_Location::invalid();
        (*this).octal_message_ = message_template::kNone;
        (*this).scanner_error_location_ = Scanner_Location::new();
    }

    pub unsafe fn Initialize(this: *mut Self) {
        // Need to capture identifiers in order to recognize "get" and "set"
        // in object literals.
        Self::Init(this);
        (*Self::next(this)).after_line_terminator = true;
        Self::Scan(this);
    }

    pub unsafe fn IsInvalid(c: u32) -> bool { c == Self::Invalid() }

    pub unsafe fn internal_ScanHexNumber_i32_121_f58a5<const N: i32>(this: *mut Self, expected_length: i32) -> u32 {
        let begin = Self::source_pos(this).wrapping_sub(2);
        let mut x: u32 = 0;
        for _ in 0..expected_length {
            let d = HexValue((*this).c0_);
            if d < 0 {
                Self::ReportScannerError_Location_ref(
                    this,
                    &Scanner_Location::new_i32(begin, begin.wrapping_add(expected_length).wrapping_add(2)),
                    N,
                );
                return Self::Invalid();
            }
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance_0(this);
        }
        x
    }

    pub unsafe fn internal_ScanHexNumber_i32_121_5a1db<const N: i32>(this: *mut Self, expected_length: i32) -> u32 {
        let begin = Self::source_pos(this).wrapping_sub(2);
        let mut x: u32 = 0;
        for _ in 0..expected_length {
            let d = HexValue((*this).c0_);
            if d < 0 {
                Self::ReportScannerError_Location_ref(
                    this,
                    &Scanner_Location::new_i32(begin, begin.wrapping_add(expected_length).wrapping_add(2)),
                    N,
                );
                return Self::Invalid();
            }
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            Self::Advance_1(this);
        }
        x
    }

    /// Scan a number of any length but not bigger than max_value. For example, the
    /// number can be 000000001, so it's very long in characters but its value is
    /// small.
    pub unsafe fn ScanUnlimitedLengthHexNumber_0(this: *mut Self, max_value: u32, beg_pos: i32) -> u32 {
        let mut x: u32 = 0;
        let mut d = HexValue((*this).c0_);
        if d < 0 {
            return Self::Invalid();
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value {
                Self::ReportScannerError_Location_ref(
                    this,
                    &Scanner_Location::new_i32(beg_pos, Self::source_pos(this).wrapping_add(1)),
                    message_template::kUndefinedUnicodeCodePoint,
                );
                return Self::Invalid();
            }
            Self::Advance_0(this);
            d = HexValue((*this).c0_);
        }
        x
    }

    pub unsafe fn ScanUnlimitedLengthHexNumber_1(this: *mut Self, max_value: u32, beg_pos: i32) -> u32 {
        let mut x: u32 = 0;
        let mut d = HexValue((*this).c0_);
        if d < 0 {
            return Self::Invalid();
        }
        while d >= 0 {
            x = x.wrapping_mul(16).wrapping_add(d as u32);
            if x > max_value {
                Self::ReportScannerError_Location_ref(
                    this,
                    &Scanner_Location::new_i32(beg_pos, Self::source_pos(this).wrapping_add(1)),
                    message_template::kUndefinedUnicodeCodePoint,
                );
                return Self::Invalid();
            }
            Self::Advance_1(this);
            d = HexValue((*this).c0_);
        }
        x
    }

    /// Returns the next token and advances input.
    #[inline(never)]
    pub unsafe fn Next(this: *mut Self) -> Token_Value {
        // Rotate through tokens.
        let previous = (*this).current_;
        (*this).current_ = (*this).next_;
        // Either we already have the next token lined up, in which case next_next_
        // simply becomes next_. In that case we use current_ as new next_next_ and
        // clear its token to indicate that it wasn't scanned yet. Otherwise we use
        // current_ as next_ and scan into it, leaving next_next_ uninitialized.
        if (*Self::next_next(this)).token == Token::kUninitialized {
            (*this).next_ = previous;
            // User 'previous' instead of 'next_' because for some reason the compiler
            // thinks 'next_' could be modified before the entry into Scan.
            (*previous).after_line_terminator = false;
            Self::Scan_TokenDesc_ptr(this, previous);
        } else {
            (*this).next_ = (*this).next_next_;
            if (*Self::next_next_next(this)).token == Token::kUninitialized {
                (*this).next_next_ = previous;
            } else {
                (*this).next_next_ = (*this).next_next_next_;
                (*this).next_next_next_ = previous;
            }
            (*previous).token = Token::kUninitialized;
        }
        (*Self::current(this)).token
    }

    /// Returns the token following peek()
    pub unsafe fn PeekAhead(this: *mut Self) -> Token_Value {
        if (*Self::next_next(this)).token != Token::kUninitialized {
            return (*Self::next_next(this)).token;
        }
        let temp = (*this).next_;
        (*this).next_ = (*this).next_next_;
        (*Self::next(this)).after_line_terminator = false;
        Self::Scan(this);
        (*this).next_next_ = (*this).next_;
        (*this).next_ = temp;
        (*Self::next_next(this)).token
    }

    /// Returns the token following PeekAhead()
    pub unsafe fn PeekAheadAhead(this: *mut Self) -> Token_Value {
        if (*Self::next_next_next(this)).token != Token::kUninitialized {
            return (*Self::next_next_next(this)).token;
        }
        // PeekAhead() must be called first in order to call PeekAheadAhead().
        let temp = (*this).next_;
        let temp_next = (*this).next_next_;
        (*this).next_ = (*this).next_next_next_;
        (*Self::next(this)).after_line_terminator = false;
        Self::Scan(this);
        (*this).next_next_next_ = (*this).next_;
        (*this).next_next_ = temp_next;
        (*this).next_ = temp;
        (*Self::next_next_next(this)).token
    }

    pub unsafe fn SkipSingleHTMLComment(this: *mut Self) -> Token_Value {
        if (*this).flags_.is_module() {
            Self::ReportScannerError(this, Self::source_pos(this), message_template::kHtmlCommentInModule);
            return Token::kIllegal;
        }
        Self::SkipSingleLineComment(this)
    }

    pub unsafe fn SkipSingleLineComment(this: *mut Self) -> Token_Value {
        // The line terminator at the end of the line is not considered
        // to be part of the single-line comment; it is recognized
        // separately by the lexical grammar and becomes part of the
        // stream of input elements for the syntactic grammar (see
        // ECMA-262, section 7.4).
        Self::internal_AdvanceUntil_Lambda_Lambda_607_cf790(this, Scanner_SkipSingleLineComment_Lambda { _empty: 0 });
        Token::kWhitespace
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_SkipSingleLineComment_Lambda {
    pub _empty: u8,
}

impl Scanner_SkipSingleLineComment_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool { IsLineTerminator(c0) }
}

impl Scanner {
    pub unsafe fn SkipMagicComment(this: *mut Self, hash_or_at_sign: u32) -> Token_Value {
        Self::TryToParseMagicComment(this, hash_or_at_sign);
        if IsLineTerminator((*this).c0_) || (*this).c0_ == Self::kEndOfInput {
            return Token::kWhitespace;
        }
        Self::SkipSingleLineComment(this)
    }
}

pub unsafe fn ProcessPerFunctionCompileHints(
    data: *const base_Vector_d161b<u8>,
    current_position: i32,
    positions: *mut vector_i32,
) {
    // Compile hints are relative to the position of the comment end.
    let mut last_position = current_position;
    let mut pos: usize = 0;
    let char_data = (*data).data() as *const i8;
    while pos < (*data).length() as usize {
        let delta = VLQBase64Decode(char_data, (*data).length() as usize, &raw mut pos);
        if delta == i32::MIN {
            // Invalid data, bail out and clear the data we read so far. (Not using
            // the data until the invalid portion is consistent with 2-byte data not
            // being handled at all.)
            vector_i32::__Cr_clear_b473f(positions);
            return;
        }
        last_position = last_position.wrapping_add(delta);
        vector_i32::__Cr_push_back_T_7444b(positions, last_position);
    }
    vector_i32::shrink_to_fit(positions);
}

impl Scanner {
    /// Scans the value of a magic comment, starting at the '=', calling on_char
    /// for each value character. Returns the value's location, or
    /// Location::invalid() if anything but whitespace follows the value on the
    /// line.
    pub unsafe fn internal_ScanMagicCommentValue_Lambda_Lambda_281_39609(
        this: *mut Self,
        on_char: Scanner_TryToParseMagicComment_Lambda_347,
    ) -> Scanner_Location {
        Self::Advance_0(this);
        while IsWhiteSpace((*this).c0_) {
            Self::Advance_0(this);
        }
        let value_beg_pos = Self::source_pos(this);
        while (*this).c0_ != Self::kEndOfInput && !IsWhiteSpaceOrLineTerminator((*this).c0_) {
            Self::Advance_0(this);
        }
        let value_location = Scanner_Location::new_i32(value_beg_pos, Self::source_pos(this));
        // Allow whitespace at the end.
        while (*this).c0_ != Self::kEndOfInput && !IsLineTerminator((*this).c0_) {
            if !IsWhiteSpace((*this).c0_) {
                return Scanner_Location::invalid();
            }
            Self::Advance_0(this);
        }
        value_location
    }

    pub unsafe fn internal_ScanMagicCommentValue_Lambda_Lambda_281_f297b(
        this: *mut Self,
        on_char: Scanner_TryToParseMagicComment_Lambda_353,
    ) -> Scanner_Location {
        Self::Advance_0(this);
        while IsWhiteSpace((*this).c0_) {
            Self::Advance_0(this);
        }
        let value_beg_pos = Self::source_pos(this);
        while (*this).c0_ != Self::kEndOfInput && !IsWhiteSpaceOrLineTerminator((*this).c0_) {
            Scanner_TryToParseMagicComment_Lambda_353::call(&raw const on_char, (*this).c0_);
            Self::Advance_0(this);
        }
        let value_location = Scanner_Location::new_i32(value_beg_pos, Self::source_pos(this));
        // Allow whitespace at the end.
        while (*this).c0_ != Self::kEndOfInput && !IsLineTerminator((*this).c0_) {
            if !IsWhiteSpace((*this).c0_) {
                return Scanner_Location::invalid();
            }
            Self::Advance_0(this);
        }
        value_location
    }

    pub unsafe fn TryToParseMagicComment(this: *mut Self, hash_or_at_sign: u32) {
        // Magic comments are of the form: //[#@]\s<name>=\s*<value>\s*.* and this
        // function will just return if it cannot parse a magic comment.
        if !IsWhiteSpace((*this).c0_) {
            return;
        }
        Self::Advance_0(this);
        let mut name = LiteralBuffer::new();
        let _name = rt::guard(&raw mut name);
        LiteralBuffer::Start(&raw mut name);
        while (*this).c0_ != Self::kEndOfInput
            && !IsWhiteSpaceOrLineTerminator((*this).c0_)
            && (*this).c0_ != b'=' as u32
        {
            LiteralBuffer::AddChar_u32(&raw mut name, (*this).c0_);
            Self::Advance_0(this);
        }
        if !LiteralBuffer::is_one_byte(&raw const name) {
            return;
        }
        let name_literal = LiteralBuffer::one_byte_literal(&raw const name);
        // The debug magic comment values are recorded as source locations, so that
        // they can be created as substrings of the source instead of being copied.
        let mut value_location: *mut Scanner_Location = std::ptr::null_mut::<Scanner_Location>();
        let mut is_compile_hints = false;
        if name_literal.op_eq(StaticOneByteVector::<10>(rt::literal(b"sourceURL\0"))) {
            value_location = &raw mut (*this).debug_magic_comment_locations_.source_url;
        } else if name_literal.op_eq(StaticOneByteVector::<17>(rt::literal(b"sourceMappingURL\0"))) {
            value_location = &raw mut (*this).debug_magic_comment_locations_.source_mapping_url;
            (*this).saw_source_mapping_url_magic_comment_at_sign_ = hash_or_at_sign == b'@' as u32;
        } else if !(*this).saw_non_comment_
            && name_literal.op_eq(StaticOneByteVector::<25>(rt::literal(b"allFunctionsCalledOnLoad\0")))
            && hash_or_at_sign == b'#' as u32
            && (*this).c0_ != b'=' as u32
        {
            (*this).saw_magic_comment_compile_hints_all_ = true;
        } else if name_literal.op_eq(StaticOneByteVector::<22>(rt::literal(b"functionsCalledOnLoad\0")))
            && hash_or_at_sign == b'#' as u32
        {
            is_compile_hints = true;
        } else if name_literal.op_eq(StaticOneByteVector::<8>(rt::literal(b"debugId\0")))
            && hash_or_at_sign == b'#' as u32
        {
            value_location = &raw mut (*this).debug_magic_comment_locations_.debug_id;
        } else {
            return;
        }
        if (*this).c0_ != b'=' as u32 {
            return;
        }
        if !is_compile_hints {
            *value_location = Self::internal_ScanMagicCommentValue_Lambda_Lambda_281_39609(
                this,
                Scanner_TryToParseMagicComment_Lambda_347 { _empty: 0 },
            );
            return;
        }
        let mut value = LiteralBuffer::new();
        let _value = rt::guard(&raw mut value);
        LiteralBuffer::Start(&raw mut value);
        let value_location_in_source = Self::internal_ScanMagicCommentValue_Lambda_Lambda_281_f297b(
            this,
            Scanner_TryToParseMagicComment_Lambda_353 { value: &raw mut value },
        );
        // A value followed by trailing garbage is treated as empty, which clears
        // the previously recorded compile hints.
        if !value_location_in_source.IsValid() {
            LiteralBuffer::Start(&raw mut value);
        }
        if !LiteralBuffer::is_one_byte(&raw const value) {
            return;
        }
        vector_i32::__Cr_clear_b473f(&raw mut (*this).per_function_compile_hint_positions_);
        (*this).per_function_compile_hint_positions_idx_ = 0;
        ProcessPerFunctionCompileHints(
            &LiteralBuffer::one_byte_literal(&raw const value),
            Self::source_pos(this),
            &raw mut (*this).per_function_compile_hint_positions_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_TryToParseMagicComment_Lambda_347 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_TryToParseMagicComment_Lambda_353 {
    pub value: *mut LiteralBuffer,
}

impl Scanner_TryToParseMagicComment_Lambda_353 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u32) { LiteralBuffer::AddChar_u32((*this).value, c); }
}

impl Scanner {
    pub unsafe fn HasPerFunctionCompileHint(this: *mut Self, position: i32) -> bool {
        // Allow off-by-<slack> in the compile hints positions, to account for adding
        // newlines at the end of the comment, function positions being off-by-one,
        // etc.
        let kSlack: i32 = 3;
        while (*this).per_function_compile_hint_positions_idx_
            < vector_i32::size(&raw const (*this).per_function_compile_hint_positions_)
            && *vector_i32::op_index(
                &raw mut (*this).per_function_compile_hint_positions_,
                (*this).per_function_compile_hint_positions_idx_,
            ) < position.wrapping_sub(kSlack)
        {
            (*this).per_function_compile_hint_positions_idx_ =
                (*this).per_function_compile_hint_positions_idx_.wrapping_add(1);
        }
        if (*this).per_function_compile_hint_positions_idx_
            >= vector_i32::size(&raw const (*this).per_function_compile_hint_positions_)
        {
            return false;
        }
        let hint_position = *vector_i32::op_index(
            &raw mut (*this).per_function_compile_hint_positions_,
            (*this).per_function_compile_hint_positions_idx_,
        );
        hint_position >= position.wrapping_sub(kSlack) && hint_position <= position.wrapping_add(kSlack)
    }

    pub unsafe fn SkipMultiLineComment(this: *mut Self) -> Token_Value {
        // Until we see the first newline, check for * and newline characters.
        if !(*Self::next(this)).after_line_terminator {
            loop {
                Self::internal_AdvanceUntil_Lambda_Lambda_607_3241a(
                    this,
                    Scanner_SkipMultiLineComment_Lambda_392 { _empty: 0 },
                );
                while (*this).c0_ == b'*' as u32 {
                    Self::Advance_0(this);
                    if (*this).c0_ == b'/' as u32 {
                        Self::Advance_0(this);
                        return Token::kWhitespace;
                    }
                }
                if IsLineTerminator((*this).c0_) {
                    (*Self::next(this)).after_line_terminator = true;
                    break;
                }
                if (*this).c0_ == Self::kEndOfInput {
                    break;
                }
            }
        }
        // After we've seen newline, simply try to find '*/'.
        while (*this).c0_ != Self::kEndOfInput {
            Self::internal_AdvanceUntil_Lambda_Lambda_607_db8c4(
                this,
                Scanner_SkipMultiLineComment_Lambda_417 { _empty: 0 },
            );
            while (*this).c0_ == b'*' as u32 {
                Self::Advance_0(this);
                if (*this).c0_ == b'/' as u32 {
                    Self::Advance_0(this);
                    return Token::kWhitespace;
                }
            }
        }
        Token::kIllegal
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_SkipMultiLineComment_Lambda_392 {
    pub _empty: u8,
}

impl Scanner_SkipMultiLineComment_Lambda_392 {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::kMaxAscii as u32 {
            return IsLineTerminator(c0);
        }
        let char_flags = *(character_scan_flags.p() as *const u8).offset(c0 as isize);
        MultilineCommentCharacterNeedsSlowPath(char_flags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_SkipMultiLineComment_Lambda_417 {
    pub _empty: u8,
}

impl Scanner_SkipMultiLineComment_Lambda_417 {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool { c0 == b'*' as u32 }
}

impl Scanner {
    /// Scans a possible HTML comment -- begins with '<!'.
    pub unsafe fn ScanHtmlComment(this: *mut Self) -> Token_Value {
        // Check for <!-- comments.
        Self::Advance_0(this);
        if (*this).c0_ != b'-' as u32 || Self::Peek(this) != b'-' as u32 {
            Self::PushBack(this, b'!' as u32); // undo Advance()
            return Token::kLessThan;
        }
        Self::Advance_0(this);
        (*this).found_html_comment_ = true;
        Self::SkipSingleHTMLComment(this)
    }

    /// Seek forward to the given position.  This operation does not
    /// work in general, for instance when there are pushed back
    /// characters, but works for seeking forward until simple delimiter
    /// tokens, which is what it is used for.
    pub unsafe fn SeekForward(this: *mut Self, pos: i32) {
        // After this call, we will have the token at the given position as
        // the "next" token. The "current" token will be invalid.
        if pos == (*Self::next(this)).location.beg_pos {
            return;
        }
        let current_pos = Self::source_pos(this);
        // Positions inside the lookahead token aren't supported.
        let _cmp = CmpGEImpl_i32_i32(pos, current_pos);
        rt::check!(_cmp, V8_Fatal, c"pos >= current_pos");
        if pos != current_pos {
            Utf16CharacterStream::Seek((*this).source_, pos as usize);
            Self::Advance_0(this);
            // This function is only called to seek to the location
            // of the end of a function (at the "}" token). It doesn't matter
            // whether there was a line terminator in the part we skip.
            (*Self::next(this)).after_line_terminator = false;
        }
        Self::Scan(this);
    }

    /// Scans an escape-sequence which is part of a string and adds the
    /// decoded character to the current literal. Returns true if a pattern
    /// is scanned.
    pub unsafe fn ScanEscape_0(this: *mut Self) -> bool {
        let mut c = (*this).c0_;
        Self::Advance_0(this);
        // Skip escaped newlines.
        if IsLineTerminator(c) {
            // Allow escaped CR+LF newlines in multiline string literals.
            if IsCarriageReturn(c) && IsLineFeed((*this).c0_) {
                Self::Advance_0(this);
            }
            return true;
        }
        match c {
            98 /* 'b' */ => {
                c = 8;
            }
            102 /* 'f' */ => {
                c = 12;
            }
            110 /* 'n' */ => {
                c = b'\n' as u32;
            }
            114 /* 'r' */ => {
                c = 13;
            }
            116 /* 't' */ => {
                c = 9;
            }
            117 /* 'u' */ => {
                c = Self::ScanUnicodeEscape_0(this);
                if Self::IsInvalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = Self::internal_ScanHexNumber_i32_121_f58a5::<{ message_template::kInvalidHexEscapeSequence }>(this, 2);
                if Self::IsInvalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = Self::ScanOctalEscape_0(this, c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                (*this).octal_pos_ = Scanner_Location::new_i32(Self::source_pos(this).wrapping_sub(2), Self::source_pos(this).wrapping_sub(1));
                (*this).octal_message_ = message_template::kStrict8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        Self::AddLiteralChar_u32(this, c);
        true
    }

    pub unsafe fn ScanEscape_1(this: *mut Self) -> bool {
        let mut c = (*this).c0_;
        Self::Advance_1(this);
        // Skip escaped newlines.
        match c {
            98 /* 'b' */ => {
                c = 8;
            }
            102 /* 'f' */ => {
                c = 12;
            }
            110 /* 'n' */ => {
                c = b'\n' as u32;
            }
            114 /* 'r' */ => {
                c = 13;
            }
            116 /* 't' */ => {
                c = 9;
            }
            117 /* 'u' */ => {
                c = Self::ScanUnicodeEscape_1(this);
                if Self::IsInvalid(c) {
                    return false;
                }
            }
            118 /* 'v' */ => {
                c = 11;
            }
            120 /* 'x' */ => {
                c = Self::internal_ScanHexNumber_i32_121_5a1db::<{ message_template::kInvalidHexEscapeSequence }>(this, 2);
                if Self::IsInvalid(c) {
                    return false;
                }
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                c = Self::ScanOctalEscape_1(this, c, 2);
            }
            56 /* '8' */ | 57 /* '9' */ => {
                // '\8' and '\9' are disallowed in strict mode.
                // Reuse the octal error state to propagate the error.
                (*this).octal_pos_ = Scanner_Location::new_i32(Self::source_pos(this).wrapping_sub(2), Self::source_pos(this).wrapping_sub(1));
                (*this).octal_message_ = message_template::kTemplate8Or9Escape;
            }
            _ => {}
        }
        // Other escaped characters are interpreted as their non-escaped version.
        Self::AddLiteralChar_u32(this, c);
        true
    }

    /// Scans octal escape sequence. Also accepts "\0" decimal escape sequence.
    pub unsafe fn ScanOctalEscape_0(this: *mut Self, c: u32, length: i32) -> u32 {
        let mut x = c.wrapping_sub(b'0' as u32);
        let mut i: i32 = 0;
        while i < length {
            let d = (*this).c0_.wrapping_sub(b'0' as u32) as i32;
            if d < 0 || d > 7 {
                break;
            }
            let nx = (x as i32).wrapping_mul(8).wrapping_add(d);
            if nx >= 256 {
                break;
            }
            x = nx as u32;
            Self::Advance_0(this);
            i += 1;
        }
        // Anything except '\0' is an octal escape sequence, illegal in strict mode.
        // Remember the position of octal escape sequences so that an error
        // can be reported later (in strict mode).
        // We don't report the error immediately, because the octal escape can
        // occur before the "use strict" directive.
        if c != b'0' as u32 || i > 0 || IsNonOctalDecimalDigit((*this).c0_) {
            (*this).octal_pos_ = Scanner_Location::new_i32(
                Self::source_pos(this).wrapping_sub(i).wrapping_sub(1),
                Self::source_pos(this).wrapping_sub(1),
            );
            (*this).octal_message_ = message_template::kStrictOctalEscape;
        }
        x
    }

    pub unsafe fn ScanOctalEscape_1(this: *mut Self, c: u32, length: i32) -> u32 {
        let mut x = c.wrapping_sub(b'0' as u32);
        let mut i: i32 = 0;
        while i < length {
            let d = (*this).c0_.wrapping_sub(b'0' as u32) as i32;
            if d < 0 || d > 7 {
                break;
            }
            let nx = (x as i32).wrapping_mul(8).wrapping_add(d);
            if nx >= 256 {
                break;
            }
            x = nx as u32;
            Self::Advance_1(this);
            i += 1;
        }
        // Anything except '\0' is an octal escape sequence, illegal in strict mode.
        // Remember the position of octal escape sequences so that an error
        // can be reported later (in strict mode).
        // We don't report the error immediately, because the octal escape can
        // occur before the "use strict" directive.
        if c != b'0' as u32 || i > 0 || IsNonOctalDecimalDigit((*this).c0_) {
            (*this).octal_pos_ = Scanner_Location::new_i32(
                Self::source_pos(this).wrapping_sub(i).wrapping_sub(1),
                Self::source_pos(this).wrapping_sub(1),
            );
            (*this).octal_message_ = message_template::kTemplateOctalLiteral;
        }
        x
    }

    pub unsafe fn ScanString(this: *mut Self) -> Token_Value {
        let quote = (*this).c0_;
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        loop {
            // Consumed ASCII characters are bulk-appended to the literal buffer via
            // the range callback. Non-ASCII characters terminate the range scan and
            // are handled by the outer loop below (via the final AddLiteralChar),
            // which keeps the common all-ASCII scan fast.
            Self::internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_612_83ca4(
                this,
                Scanner_ScanString_Lambda_576 { _empty: 0 },
                Scanner_ScanString_Lambda_580 { this_: this },
            );
            while (*this).c0_ == 92 {
                Self::Advance_0(this);
                // TODO(verwaest): Check whether we can remove the additional check.
                if (*this).c0_ == Self::kEndOfInput || !Self::ScanEscape_0(this) {
                    return Token::kIllegal;
                }
            }
            if (*this).c0_ == quote {
                Self::Advance_0(this);
                return Token::kString;
            }
            if (*this).c0_ == Self::kEndOfInput || IsStringLiteralLineTerminator((*this).c0_) {
                return Token::kIllegal;
            }
            Self::AddLiteralChar_u32(this, (*this).c0_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_ScanString_Lambda_576 {
    pub _empty: u8,
}

impl Scanner_ScanString_Lambda_576 {
    #[inline]
    pub unsafe fn call(this: *const Self, c0: u32) -> bool {
        if c0 > Scanner::kMaxAscii as u32 {
            return true;
        }
        MayTerminateString(*(character_scan_flags.p() as *const u8).offset(c0 as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_ScanString_Lambda_580 {
    pub this_: *mut Scanner,
}

impl Scanner_ScanString_Lambda_580 {
    #[inline]
    pub unsafe fn call(this: *const Self, start: *const u16, end: *const u16) {
        LiteralBuffer::AddRangeFromUtf16(&raw mut (*Scanner::next((*this).this_)).literal_chars, start, end);
    }
}

impl Scanner {
    pub unsafe fn ScanPrivateName(this: *mut Self) -> Token_Value {
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        let pos = Self::source_pos(this);
        Self::Advance_0(this);
        if IsIdentifierStart((*this).c0_) || (Self::CombineSurrogatePair(this) && IsIdentifierStart((*this).c0_)) {
            Self::AddLiteralChar(this, b'#' as i8);
            let token = Self::ScanIdentifierOrKeywordInner(this);
            return if token == Token::kIllegal { Token::kIllegal } else { Token::kPrivateName };
        }
        Self::ReportScannerError(this, pos, message_template::kInvalidOrUnexpectedToken);
        Token::kIllegal
    }

    pub unsafe fn ScanTemplateSpan(this: *mut Self) -> Token_Value {
        // When scanning a TemplateSpan, we are looking for the following construct:
        // kTemplateSpan ::
        //     ` LiteralChars* ${
        //   | } LiteralChars* ${
        //
        // kTemplateTail ::
        //     ` LiteralChars* `
        //   | } LiteralChar* `
        //
        // A kTemplateSpan should always be followed by an Expression, while a
        // kTemplateTail terminates a TemplateLiteral and does not need to be
        // followed by an Expression.

        // These scoped helpers save and restore the original error state, so that we
        // can specially treat invalid escape sequences in templates (which are
        // handled by the parser).
        let mut scanner_error_state =
            Scanner_ErrorState::new(&raw mut (*this).scanner_error_, &raw mut (*this).scanner_error_location_);
        let _scanner_error_state = rt::guard(&raw mut scanner_error_state);
        let mut octal_error_state =
            Scanner_ErrorState::new(&raw mut (*this).octal_message_, &raw mut (*this).octal_pos_);
        let _octal_error_state = rt::guard(&raw mut octal_error_state);
        let mut result = Token::kTemplateSpan;
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        LiteralBuffer::Start(&raw mut (*Self::next(this)).raw_literal_chars);
        let capture_raw = true;
        loop {
            let mut c = (*this).c0_;
            if c == b'`' as u32 {
                Self::Advance_0(this); // Consume '`'
                result = Token::kTemplateTail;
                break;
            } else if c == b'$' as u32 && Self::Peek(this) == b'{' as u32 {
                Self::Advance_0(this); // Consume '$'
                Self::Advance_0(this); // Consume '{'
                break;
            } else if c == 92 {
                Self::Advance_0(this); // Consume '\\'
                if capture_raw {
                    Self::AddRawLiteralChar(this, 92);
                }
                if IsLineTerminator((*this).c0_) {
                    // The TV of LineContinuation :: \ LineTerminatorSequence is the empty
                    // code unit sequence.
                    let mut lastChar = (*this).c0_;
                    Self::Advance_0(this);
                    if lastChar == 13 {
                        // Also skip \n.
                        if (*this).c0_ == b'\n' as u32 {
                            Self::Advance_0(this);
                        }
                        lastChar = b'\n' as u32;
                    }
                    if capture_raw {
                        Self::AddRawLiteralChar(this, lastChar);
                    }
                } else {
                    Self::ScanEscape_1(this);
                    // For templates, invalid escape sequence checking is handled in the
                    // parser.
                    Scanner_ErrorState::MoveErrorTo(&raw mut scanner_error_state, (*this).next_);
                    Scanner_ErrorState::MoveErrorTo(&raw mut octal_error_state, (*this).next_);
                }
            } else if c == Self::kEndOfInput {
                // Unterminated template literal
                break;
            } else {
                Self::Advance_0(this); // Consume c.
                // The TRV of LineTerminatorSequence :: <CR> is the CV 0x000A.
                // The TRV of LineTerminatorSequence :: <CR><LF> is the sequence
                // consisting of the CV 0x000A.
                if c == 13 {
                    if (*this).c0_ == b'\n' as u32 {
                        Self::Advance_0(this); // Consume '\n'
                    }
                    c = b'\n' as u32;
                }
                if capture_raw {
                    Self::AddRawLiteralChar(this, c);
                }
                Self::AddLiteralChar_u32(this, c);
            }
        }
        (*Self::next(this)).location.end_pos = Self::source_pos(this);
        (*Self::next(this)).token = result;
        result
    }

    pub unsafe fn ScanDigitsWithNumericSeparators(
        this: *mut Self,
        predicate: Option<unsafe fn(u32) -> bool>,
        is_check_first_digit: bool,
    ) -> bool {
        // we must have at least one digit after 'x'/'b'/'o'
        if is_check_first_digit && !rt::known(predicate)((*this).c0_) {
            return false;
        }
        let mut separator_seen = false;
        while rt::known(predicate)((*this).c0_) || (*this).c0_ == b'_' as u32 {
            if (*this).c0_ == b'_' as u32 {
                Self::Advance_0(this);
                if (*this).c0_ == b'_' as u32 {
                    Self::ReportScannerError_Location_ref(
                        this,
                        &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        message_template::kContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            Self::AddLiteralCharAdvance(this);
        }
        if separator_seen {
            Self::ReportScannerError_Location_ref(
                this,
                &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                message_template::kTrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    pub unsafe fn ScanDecimalDigits(this: *mut Self, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return Self::ScanDigitsWithNumericSeparators(this, Some(IsDecimalDigit), false);
        }
        while IsDecimalDigit((*this).c0_) {
            Self::AddLiteralCharAdvance(this);
        }
        if (*this).c0_ == b'_' as u32 {
            Self::ReportScannerError_Location_ref(
                this,
                &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                message_template::kInvalidOrUnexpectedToken,
            );
            return false;
        }
        true
    }

    pub unsafe fn ScanDecimalAsSmiWithNumericSeparators(this: *mut Self, value: *mut usize) -> bool {
        let mut separator_seen = false;
        while IsDecimalDigit((*this).c0_) || (*this).c0_ == b'_' as u32 {
            if (*this).c0_ == b'_' as u32 {
                Self::Advance_0(this);
                if (*this).c0_ == b'_' as u32 {
                    Self::ReportScannerError_Location_ref(
                        this,
                        &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        message_template::kContinuousNumericSeparator,
                    );
                    return false;
                }
                separator_seen = true;
                continue;
            }
            separator_seen = false;
            *value = 10usize.wrapping_mul(*value).wrapping_add((*this).c0_.wrapping_sub(b'0' as u32) as usize);
            let first_char = (*this).c0_;
            Self::Advance_0(this);
            Self::AddLiteralChar_u32(this, first_char);
        }
        if separator_seen {
            Self::ReportScannerError_Location_ref(
                this,
                &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                message_template::kTrailingNumericSeparator,
            );
            return false;
        }
        true
    }

    /// Optimized function to scan decimal number as Smi.
    pub unsafe fn ScanDecimalAsSmi(this: *mut Self, value: *mut usize, allow_numeric_separator: bool) -> bool {
        if allow_numeric_separator {
            return Self::ScanDecimalAsSmiWithNumericSeparators(this, value);
        }
        while IsDecimalDigit((*this).c0_) {
            *value = 10usize.wrapping_mul(*value).wrapping_add((*this).c0_.wrapping_sub(b'0' as u32) as usize);
            let first_char = (*this).c0_;
            Self::Advance_0(this);
            Self::AddLiteralChar_u32(this, first_char);
        }
        true
    }

    pub unsafe fn ScanBinaryDigits(this: *mut Self) -> bool {
        Self::ScanDigitsWithNumericSeparators(this, Some(IsBinaryDigit), true)
    }

    pub unsafe fn ScanOctalDigits(this: *mut Self) -> bool {
        Self::ScanDigitsWithNumericSeparators(this, Some(IsOctalDigit), true)
    }

    pub unsafe fn ScanImplicitOctalDigits(this: *mut Self, start_pos: i32, kind: *mut Scanner_NumberKind) -> bool {
        loop {
            // (possible) octal number
            if IsNonOctalDecimalDigit((*this).c0_) {
                *kind = Self::DECIMAL_WITH_LEADING_ZERO;
                return true;
            }
            if !IsOctalDigit((*this).c0_) {
                // Octal literal finished.
                (*this).octal_pos_ = Scanner_Location::new_i32(start_pos, Self::source_pos(this));
                (*this).octal_message_ = message_template::kStrictOctalLiteral;
                return true;
            }
            Self::AddLiteralCharAdvance(this);
        }
    }

    pub unsafe fn ScanHexDigits(this: *mut Self) -> bool {
        Self::ScanDigitsWithNumericSeparators(this, Some(IsHexDigit), true)
    }

    pub unsafe fn ScanSignedInteger(this: *mut Self) -> bool {
        if (*this).c0_ == b'+' as u32 || (*this).c0_ == b'-' as u32 {
            Self::AddLiteralCharAdvance(this);
        }
        // we must have at least one decimal digit after 'e'/'E'
        if !IsDecimalDigit((*this).c0_) {
            return false;
        }
        Self::ScanDecimalDigits(this, true)
    }

    pub unsafe fn ScanNumber(this: *mut Self, mut seen_period: bool) -> Token_Value {
        let mut kind = Self::DECIMAL;
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        let mut at_start = !seen_period;
        let start_pos = Self::source_pos(this); // For reporting octal positions.
        if seen_period {
            // we have already seen a decimal point of the float
            Self::AddLiteralChar(this, b'.' as i8);
            if (*this).c0_ == b'_' as u32 {
                return Token::kIllegal;
            }
            // we know we have at least one digit
            if !Self::ScanDecimalDigits(this, true) {
                return Token::kIllegal;
            }
        } else {
            // if the first character is '0' we must check for octals and hex
            if (*this).c0_ == b'0' as u32 {
                Self::AddLiteralCharAdvance(this);
                // either 0, 0exxx, 0Exxx, 0.xxx, a hex number, a binary number or
                // an octal number.
                if AsciiAlphaToLower((*this).c0_) == b'x' as i32 {
                    Self::AddLiteralCharAdvance(this);
                    kind = Self::HEX;
                    if !Self::ScanHexDigits(this) {
                        return Token::kIllegal;
                    }
                } else if AsciiAlphaToLower((*this).c0_) == b'o' as i32 {
                    Self::AddLiteralCharAdvance(this);
                    kind = Self::OCTAL;
                    if !Self::ScanOctalDigits(this) {
                        return Token::kIllegal;
                    }
                } else if AsciiAlphaToLower((*this).c0_) == b'b' as i32 {
                    Self::AddLiteralCharAdvance(this);
                    kind = Self::BINARY;
                    if !Self::ScanBinaryDigits(this) {
                        return Token::kIllegal;
                    }
                } else if IsOctalDigit((*this).c0_) {
                    kind = Self::IMPLICIT_OCTAL;
                    if !Self::ScanImplicitOctalDigits(this, start_pos, &raw mut kind) {
                        return Token::kIllegal;
                    }
                    if kind == Self::DECIMAL_WITH_LEADING_ZERO {
                        at_start = false;
                    }
                } else if IsNonOctalDecimalDigit((*this).c0_) {
                    kind = Self::DECIMAL_WITH_LEADING_ZERO;
                } else if (*this).c0_ == b'_' as u32 {
                    Self::ReportScannerError_Location_ref(
                        this,
                        &Scanner_Location::new_i32(Self::source_pos(this), Self::source_pos(this).wrapping_add(1)),
                        message_template::kZeroDigitNumericSeparator,
                    );
                    return Token::kIllegal;
                }
            }
            // Parse decimal digits and allow trailing fractional part.
            if Self::IsDecimalNumberKind(this, kind) {
                let allow_numeric_separator = kind != Self::DECIMAL_WITH_LEADING_ZERO;
                // This is an optimization for parsing Decimal numbers as Smi's.
                if at_start {
                    let mut value: usize = 0;
                    // scan subsequent decimal digits
                    if !Self::ScanDecimalAsSmi(this, &raw mut value, allow_numeric_separator) {
                        return Token::kIllegal;
                    }
                    if LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars).length() <= 10
                        && value <= Smi::kMaxValue as usize
                        && (*this).c0_ != b'.' as u32
                        && !IsIdentifierStart((*this).c0_)
                    {
                        (*Self::next(this)).smi_value = value as u32;
                        if kind == Self::DECIMAL_WITH_LEADING_ZERO {
                            (*this).octal_pos_ = Scanner_Location::new_i32(start_pos, Self::source_pos(this));
                            (*this).octal_message_ = message_template::kStrictDecimalWithLeadingZero;
                        }
                        return Token::kSmi;
                    }
                }
                if !Self::ScanDecimalDigits(this, allow_numeric_separator) {
                    return Token::kIllegal;
                }
                if (*this).c0_ == b'.' as u32 {
                    seen_period = true;
                    Self::AddLiteralCharAdvance(this);
                    if (*this).c0_ == b'_' as u32 {
                        return Token::kIllegal;
                    }
                    if !Self::ScanDecimalDigits(this, true) {
                        return Token::kIllegal;
                    }
                }
            }
        }
        let mut is_bigint = false;
        if (*this).c0_ == b'n' as u32 && !seen_period && Self::IsValidBigIntKind(this, kind) {
            // Check that the literal is within our limits for BigInt length.
            // For simplicity, use 4 bits per character to calculate the maximum
            // allowed literal length.
            let length =
                Self::source_pos(this).wrapping_sub(start_pos).wrapping_sub(if kind != Self::DECIMAL { 2 } else { 0 });
            if length > Scanner_ScanNumber_kMaxBigIntCharacters {
                Self::ReportScannerError_Location_ref(
                    this,
                    &Scanner_Location::new_i32(start_pos, Self::source_pos(this)),
                    message_template::kBigIntTooBig,
                );
                return Token::kIllegal;
            }
            is_bigint = true;
            Self::Advance_0(this);
        } else if AsciiAlphaToLower((*this).c0_) == b'e' as i32 {
            // scan exponent, if any
            if !Self::IsDecimalNumberKind(this, kind) {
                return Token::kIllegal;
            }
            // scan exponent
            Self::AddLiteralCharAdvance(this);
            if !Self::ScanSignedInteger(this) {
                return Token::kIllegal;
            }
        }
        // The source character immediately following a numeric literal must
        // not be an identifier start or a decimal digit; see ECMA-262
        // section 7.8.3, page 17 (note that we read only one decimal digit
        // if the value is 0).
        if IsDecimalDigit((*this).c0_) || IsIdentifierStart((*this).c0_) {
            return Token::kIllegal;
        }
        if kind == Self::DECIMAL_WITH_LEADING_ZERO {
            (*this).octal_pos_ = Scanner_Location::new_i32(start_pos, Self::source_pos(this));
            (*this).octal_message_ = message_template::kStrictDecimalWithLeadingZero;
        }
        (*Self::next(this)).number_kind = kind;
        if is_bigint { Token::kBigInt } else { Token::kNumber }
    }
}

/// Check that the literal is within our limits for BigInt length.
/// For simplicity, use 4 bits per character to calculate the maximum
/// allowed literal length.
pub const Scanner_ScanNumber_kMaxBigIntCharacters: i32 = (BigIntBase::kMaxBits / 4) as i32;

impl Scanner {
    /// Decodes a Unicode escape-sequence which is part of an identifier.
    /// If the escape sequence cannot be decoded the result is kBadChar.
    pub unsafe fn ScanIdentifierUnicodeEscape(this: *mut Self) -> u32 {
        Self::Advance_0(this);
        if (*this).c0_ != b'u' as u32 {
            return Self::Invalid();
        }
        Self::Advance_0(this);
        Self::ScanUnicodeEscape_0(this)
    }

    /// Helper for the above functions.
    pub unsafe fn ScanUnicodeEscape_0(this: *mut Self) -> u32 {
        // Accept both \uxxxx and \u{xxxxxx}. In the latter case, the number of
        // hex digits between { } is arbitrary. \ and u have already been read.
        if (*this).c0_ == b'{' as u32 {
            let begin = Self::source_pos(this).wrapping_sub(2);
            Self::Advance_0(this);
            let cp = Self::ScanUnlimitedLengthHexNumber_0(this, String_::kMaxCodePoint, begin);
            if cp == Self::kInvalidSequence || (*this).c0_ != b'}' as u32 {
                Self::ReportScannerError(this, Self::source_pos(this), message_template::kInvalidUnicodeEscapeSequence);
                return Self::Invalid();
            }
            Self::Advance_0(this);
            return cp;
        }
        Self::internal_ScanHexNumber_i32_121_f58a5::<{ message_template::kInvalidUnicodeEscapeSequence }>(this, 4)
    }

    pub unsafe fn ScanUnicodeEscape_1(this: *mut Self) -> u32 {
        // Accept both \uxxxx and \u{xxxxxx}. In the latter case, the number of
        // hex digits between { } is arbitrary. \ and u have already been read.
        if (*this).c0_ == b'{' as u32 {
            let begin = Self::source_pos(this).wrapping_sub(2);
            Self::Advance_1(this);
            let cp = Self::ScanUnlimitedLengthHexNumber_1(this, String_::kMaxCodePoint, begin);
            if cp == Self::kInvalidSequence || (*this).c0_ != b'}' as u32 {
                Self::ReportScannerError(this, Self::source_pos(this), message_template::kInvalidUnicodeEscapeSequence);
                return Self::Invalid();
            }
            Self::Advance_1(this);
            return cp;
        }
        Self::internal_ScanHexNumber_i32_121_5a1db::<{ message_template::kInvalidUnicodeEscapeSequence }>(this, 4)
    }

    pub unsafe fn ScanIdentifierOrKeywordInnerSlow(
        this: *mut Self,
        mut escaped: bool,
        mut can_be_keyword: bool,
    ) -> Token_Value {
        loop {
            if (*this).c0_ == 92 {
                escaped = true;
                let c = Self::ScanIdentifierUnicodeEscape(this);
                // Only allow legal identifier part characters.
                // TODO(verwaest): Make this true.
                // DCHECK(!IsIdentifierPart('\'));
                if c == 92 || !IsIdentifierPart(c) {
                    return Token::kIllegal;
                }
                can_be_keyword = can_be_keyword && CharCanBeKeyword(c);
                Self::AddLiteralChar_u32(this, c);
            } else if IsIdentifierPart((*this).c0_)
                || (Self::CombineSurrogatePair(this) && IsIdentifierPart((*this).c0_))
            {
                can_be_keyword = can_be_keyword && CharCanBeKeyword((*this).c0_);
                Self::AddLiteralCharAdvance(this);
            } else {
                break;
            }
        }
        if can_be_keyword && LiteralBuffer::is_one_byte(&raw const (*Self::next(this)).literal_chars) {
            let chars = LiteralBuffer::one_byte_literal(&raw const (*Self::next(this)).literal_chars);
            let token = KeywordOrIdentifierToken(chars.begin(), chars.length());
            if !escaped {
                return token;
            }
            if base_IsInRange_T_T_T_20_971a3(token, Token::kIdentifier, Token::kAsync) {
                return Token::kIdentifier;
            }
            if base_IsInRange_T_T_T_20_971a3(token, Token::kAwait, Token::kYield) {
                return token;
            }
            const { assert!(Token::kLet as i32 + 1 == Token::kStatic as i32) };
            const { assert!(Token::kStatic as i32 + 1 == Token::kFutureStrictReservedWord as i32) };
            if base_IsInRange_T_T_T_20_971a3(token, Token::kLet, Token::kFutureStrictReservedWord) {
                return Token::kEscapedStrictReservedWord;
            }
            return Token::kEscapedKeyword;
        }
        Token::kIdentifier
    }

    /// Scans the input as a regular expression pattern, next token must be /(=).
    /// Returns true if a pattern is scanned.
    pub unsafe fn ScanRegExpPattern(this: *mut Self) -> bool {
        // Scan: ('/' | '/=') RegularExpressionBody '/' RegularExpressionFlags
        let mut in_character_class = false;
        // Scan regular expression body: According to ECMA-262, 3rd, 7.8.5,
        // the scanner should pass uninterpreted bodies to the RegExp
        // constructor.
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        if (*Self::next(this)).token == Token::kAssignDiv {
            Self::AddLiteralChar(this, b'=' as i8);
        }
        while (*this).c0_ != b'/' as u32 || in_character_class {
            if (*this).c0_ == Self::kEndOfInput || IsLineTerminator((*this).c0_) {
                return false;
            }
            if (*this).c0_ == 92 {
                // Escape sequence.
                Self::AddLiteralCharAdvance(this);
                if (*this).c0_ == Self::kEndOfInput || IsLineTerminator((*this).c0_) {
                    return false;
                }
                Self::AddLiteralCharAdvance(this);
                // If the escape allows more characters, i.e., \x??, \u????, or \c?,
                // only "safe" characters are allowed (letters, digits, underscore),
                // otherwise the escape isn't valid and the invalid character has
                // its normal meaning. I.e., we can just continue scanning without
                // worrying whether the following characters are part of the escape
                // or not, since any '/', '\\' or '[' is guaranteed to not be part
                // of the escape sequence.
            } else {
                // Unescaped character.
                if (*this).c0_ == b'[' as u32 {
                    in_character_class = true;
                }
                if (*this).c0_ == b']' as u32 {
                    in_character_class = false;
                }
                Self::AddLiteralCharAdvance(this);
            }
        }
        Self::Advance_0(this); // consume '/'
        (*Self::next(this)).token = Token::kRegExpLiteral;
        true
    }

    /// Scans the input as regular expression flags. Returns the flags on success.
    pub unsafe fn ScanRegExpFlags(this: *mut Self) -> __Cr_optional_15d95<Flags<i32>> {
        let mut flags = <Flags<i32>>::base_new_c6769();
        LiteralBuffer::Start(&raw mut (*Self::next(this)).literal_chars);
        while IsIdentifierPart((*this).c0_) {
            let mut maybe_flag = JSRegExp::FlagFromChar((*this).c0_ as i8);
            if !maybe_flag.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return __Cr_optional_15d95::<Flags<i32>>::__Cr_new_0c043();
            }
            let flag = *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut maybe_flag);
            if base_op_and_T_T_10d27(flags, flag).to_i32() != 0 {
                return __Cr_optional_15d95::<Flags<i32>>::__Cr_new_0c043();
            }
            Self::AddLiteralCharAdvance(this);
            <Flags<i32>>::base_op_or_assign_T_4c4fb(&raw mut flags, flag);
        }
        (*Self::next(this)).location.end_pos = Self::source_pos(this);
        __Cr_optional_15d95::<Flags<i32>>::__Cr_new_T_389_124fd(flags)
    }

    pub unsafe fn CurrentSymbol(this: *const Self, ast_value_factory: *mut AstValueFactory) -> *const AstRawString {
        if Self::is_literal_one_byte(this) {
            return AstValueFactory::GetOneByteString_Vector_const_u8(
                ast_value_factory,
                Self::literal_one_byte_string(this),
            );
        }
        AstValueFactory::GetTwoByteString(ast_value_factory, Self::literal_two_byte_string(this))
    }

    pub unsafe fn NextSymbol(this: *const Self, ast_value_factory: *mut AstValueFactory) -> *const AstRawString {
        if Self::is_next_literal_one_byte(this) {
            return AstValueFactory::GetOneByteString_Vector_const_u8(
                ast_value_factory,
                Self::next_literal_one_byte_string(this),
            );
        }
        AstValueFactory::GetTwoByteString(ast_value_factory, Self::next_literal_two_byte_string(this))
    }

    pub unsafe fn CurrentRawSymbol(this: *const Self, ast_value_factory: *mut AstValueFactory) -> *const AstRawString {
        if Self::is_raw_literal_one_byte(this) {
            return AstValueFactory::GetOneByteString_Vector_const_u8(
                ast_value_factory,
                Self::raw_literal_one_byte_string(this),
            );
        }
        AstValueFactory::GetTwoByteString(ast_value_factory, Self::raw_literal_two_byte_string(this))
    }

    pub unsafe fn DoubleValue(this: *mut Self) -> f64 {
        match (*Self::current(this)).number_kind {
            Self::IMPLICIT_OCTAL => return ImplicitOctalStringToDouble(Self::literal_one_byte_string(this)),
            Self::BINARY => return BinaryStringToDouble(Self::literal_one_byte_string(this)),
            Self::OCTAL => return OctalStringToDouble(Self::literal_one_byte_string(this)),
            Self::HEX => return HexStringToDouble(Self::literal_one_byte_string(this)),
            Self::DECIMAL | Self::DECIMAL_WITH_LEADING_ZERO => {
                return StringToDouble_Vector_const_u8(Self::literal_one_byte_string(this), NO_CONVERSION_FLAG, 0.0);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn CurrentLiteralAsCString(this: *const Self, zone: *mut Zone) -> *const i8 {
        let vector = Self::literal_one_byte_string(this);
        let length = vector.length();
        let buffer = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(zone, length.wrapping_add(1) as usize);
        rt::memcpy(buffer as *mut rt::c_void, vector.begin() as *const rt::c_void, length as usize);
        *buffer.offset(length as isize) = 0;
        buffer
    }

    /// Seek to the next_ token at the given position.
    pub unsafe fn SeekNext(this: *mut Self, position: usize) {
        // Use with care: This cleanly resets most, but not all scanner state.
        // TODO(vogelheim): Fix this, or at least DCHECK the relevant conditions.

        // To re-scan from a given character position, we need to:
        // 1, Reset the current_, next_ and next_next_ tokens
        //    (next_ + next_next_ will be overwrittem by Next(),
        //     current_ will remain unchanged, so overwrite it fully.)
        for token in rt::each_in(&raw mut (*this).token_storage_) {
            (*token).token = Token::kUninitialized;
            (*token).invalid_template_escape_message = message_template::kNone;
        }
        // 2, reset the source to the desired position,
        Utf16CharacterStream::Seek((*this).source_, position);
        // 3, re-scan, by scanning the look-ahead char + 1 token (next_).
        (*this).c0_ = Utf16CharacterStream::Advance((*this).source_);
        (*Self::next(this)).after_line_terminator = false;
        Self::Scan(this);
    }
}

/// ---------------------------------------------------------------------
/// Buffered stream of UTF-16 code units, using an internal UTF-16 buffer.
/// A code unit is a 16 bit value representing either a 16 bit code point
/// or one part of a surrogate pair that make a single 21 bit code point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream_vtable {
    pub destroy: unsafe fn(*mut Utf16CharacterStream),
    pub delete: unsafe fn(*mut Utf16CharacterStream),
    pub can_be_cloned: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub Clone_: unsafe fn(*const Utf16CharacterStream) -> unique_ptr_Utf16CharacterStream,
    pub can_access_heap: unsafe fn(*const Utf16CharacterStream) -> bool,
    pub ReadBlock: unsafe fn(*mut Utf16CharacterStream, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream {
    pub vptr: *const rt::Table,
    /// Fields describing the location of the current buffer physically in memory,
    /// and semantically within the source string.
    ///
    ///                  0              buffer_pos_   pos()
    ///                  |                        |   |
    ///                  v________________________v___v_____________
    ///                  |                        |        |        |
    ///   Source string: |                        | Buffer |        |
    ///                  |________________________|________|________|
    ///                                           ^   ^    ^
    ///                                           |   |    |
    ///                   Pointers:   buffer_start_   |    buffer_end_
    ///                                         buffer_cursor_
    pub buffer_start_: *const u16,
    pub buffer_cursor_: *const u16,
    pub buffer_end_: *const u16,
    pub buffer_pos_: usize,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub has_parser_error_: bool,
}

pub static Utf16CharacterStream_VTABLE: rt::Const<(rt::VTable<Utf16CharacterStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Utf16CharacterStream_vtable {
            destroy: Utf16CharacterStream::dtor,
            delete: |p0| unsafe {
                Utf16CharacterStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            can_be_cloned: |p0| rt::pure_virtual(),
            Clone_: |p0| rt::pure_virtual(),
            can_access_heap: |p0| rt::pure_virtual(),
            ReadBlock: |p0, p1| rt::pure_virtual(),
        },
    },));

impl Utf16CharacterStream {
    pub const kEndOfInput: u32 = u32::MAX;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn set_parser_error(this: *mut Self) {
        // source_pos() returns one previous position of the cursor.
        // Offset 1 cancels this out and makes it return exactly buffer_end_.
        (*this).buffer_cursor_ = (*this).buffer_end_.add(1);
        (*this).has_parser_error_ = true;
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(this: *mut Self) { (*this).has_parser_error_ = false; }

    #[inline(always)]
    pub unsafe fn has_parser_error(this: *const Self) -> bool { (*this).has_parser_error_ }

    #[inline]
    pub unsafe fn Peek(this: *mut Self) -> u32 {
        if (*this).buffer_cursor_ < (*this).buffer_end_ {
            *(*this).buffer_cursor_ as u32
        } else if Self::ReadBlockChecked(this, Self::pos(this)) {
            *(*this).buffer_cursor_ as u32
        } else {
            Self::kEndOfInput
        }
    }

    /// Returns and advances past the next UTF-16 code unit in the input
    /// stream. If there are no more code units it returns kEndOfInput.
    #[inline]
    pub unsafe fn Advance(this: *mut Self) -> u32 {
        let result = Self::Peek(this);
        (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
        result
    }

    /// Returns and advances past the next UTF-16 code unit in the input stream
    /// that meets the checks requirement. If there are no more code units it
    /// returns kEndOfInput.
    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_f2077(
        this: *mut Self,
        mut check: Scanner_SkipWhiteSpace_Lambda,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_d24c3(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipWhiteSpace_Lambda> { check: &raw mut check },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_4134b(
        this: *mut Self,
        mut check: Scanner_SkipSingleLineComment_Lambda,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9e6d5(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipSingleLineComment_Lambda> {
                    check: &raw mut check,
                },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_591b2(
        this: *mut Self,
        mut check: Scanner_SkipMultiLineComment_Lambda_392,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_0ffc3(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipMultiLineComment_Lambda_392> {
                    check: &raw mut check,
                },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_77_d298f(
        this: *mut Self,
        mut check: Scanner_SkipMultiLineComment_Lambda_417,
    ) -> u32 {
        loop {
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_9beeb(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipMultiLineComment_Lambda_417> {
                    check: &raw mut check,
                },
            );
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream_AdvanceUntil_Lambda<FunctionType> {
    pub check: *mut FunctionType,
}

impl Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipWhiteSpace_Lambda> {
    #[inline]
    pub unsafe fn internal_call_u16_const_cfb48(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_SkipWhiteSpace_Lambda::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipSingleLineComment_Lambda> {
    #[inline]
    pub unsafe fn internal_call_u16_const_41373(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_SkipSingleLineComment_Lambda::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_392> {
    #[inline]
    pub unsafe fn internal_call_u16_const_ac112(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_SkipMultiLineComment_Lambda_392::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_417> {
    #[inline]
    pub unsafe fn internal_call_u16_const_46800(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_SkipMultiLineComment_Lambda_417::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream {
    /// Like AdvanceUntil, but additionally reports each contiguous range of
    /// skipped-over (i.e. {check} returned false) code units via
    /// {on_range}(start, end) before the underlying buffer is refilled and
    /// before returning. The code unit that terminated the scan is not part of
    /// the range. This lets callers bulk-process consumed characters instead of
    /// handling them one by one inside {check}.
    #[inline(always)]
    pub unsafe fn internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_105_47a92(
        this: *mut Self,
        mut check: Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        on_range: Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    ) -> u32 {
        loop {
            let range_start = (*this).buffer_cursor_;
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_ba638(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntilRange_Lambda::<
                    Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
                    Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
                > {
                    check: &raw mut check,
                    _of: std::marker::PhantomData,
                },
            );
            if next_cursor_pos != range_start {
                Scanner_ScanIdentifierOrKeywordInner_Lambda_300::call(
                    &raw const on_range,
                    range_start,
                    next_cursor_pos,
                );
            }
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_105_ae23f(
        this: *mut Self,
        mut check: Scanner_ScanString_Lambda_576,
        on_range: Scanner_ScanString_Lambda_580,
    ) -> u32 {
        loop {
            let range_start = (*this).buffer_cursor_;
            let next_cursor_pos = __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_b91a4(
                (*this).buffer_cursor_,
                (*this).buffer_end_,
                Utf16CharacterStream_AdvanceUntilRange_Lambda::<
                    Scanner_ScanString_Lambda_576,
                    Scanner_ScanString_Lambda_580,
                > {
                    check: &raw mut check,
                    _of: std::marker::PhantomData,
                },
            );
            if next_cursor_pos != range_start {
                Scanner_ScanString_Lambda_580::call(&raw const on_range, range_start, next_cursor_pos);
            }
            if next_cursor_pos == (*this).buffer_end_ {
                (*this).buffer_cursor_ = (*this).buffer_end_;
                if !Self::ReadBlockChecked(this, Self::pos(this)) {
                    (*this).buffer_cursor_ = (*this).buffer_cursor_.add(1);
                    return Self::kEndOfInput;
                }
            } else {
                (*this).buffer_cursor_ = next_cursor_pos.add(1);
                return *next_cursor_pos as u32;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf16CharacterStream_AdvanceUntilRange_Lambda<FunctionType, RangeCallback> {
    pub check: *mut FunctionType,
    pub _of: std::marker::PhantomData<RangeCallback>,
}

impl
    Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    >
{
    #[inline]
    pub unsafe fn internal_call_u16_const_08489(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream_AdvanceUntilRange_Lambda<Scanner_ScanString_Lambda_576, Scanner_ScanString_Lambda_580> {
    #[inline]
    pub unsafe fn internal_call_u16_const_2f183(this: *const Self, raw_c0_: u16) -> bool {
        let c0_ = raw_c0_ as u32;
        Scanner_ScanString_Lambda_576::call((*this).check, c0_)
    }
}

impl Utf16CharacterStream {
    /// Go back one by one character in the input stream.
    /// This undoes the most recent Advance().
    #[inline]
    pub unsafe fn Back(this: *mut Self) {
        // The common case - if the previous character is within
        // buffer_start_ .. buffer_end_ will be handles locally.
        // Otherwise, a new block is requested.
        if (*this).buffer_cursor_ > (*this).buffer_start_ {
            (*this).buffer_cursor_ = (*this).buffer_cursor_.sub(1);
        } else {
            Self::ReadBlockChecked(this, Self::pos(this).wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> usize {
        (*this).buffer_pos_.wrapping_add(rt::ptr_diff((*this).buffer_cursor_, (*this).buffer_start_) as usize)
    }

    #[inline]
    pub unsafe fn Seek(this: *mut Self, pos: usize) {
        if pos >= (*this).buffer_pos_
            && pos < (*this).buffer_pos_.wrapping_add(rt::ptr_diff((*this).buffer_end_, (*this).buffer_start_) as usize)
        {
            (*this).buffer_cursor_ = (*this).buffer_start_.add(pos.wrapping_sub((*this).buffer_pos_));
        } else {
            Self::ReadBlockChecked(this, pos);
        }
    }

    /// Returns true if the stream could access the V8 heap after construction.
    #[inline]
    pub unsafe fn can_be_cloned_for_parallel_access(this: *const Self) -> bool {
        ((**(this as *const *const Utf16CharacterStream_vtable)).can_be_cloned)(this)
            && !((**(this as *const *const Utf16CharacterStream_vtable)).can_access_heap)(this)
    }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *const Self) -> *mut RuntimeCallStats { (*this).runtime_call_stats_ }

    #[inline]
    pub unsafe fn set_runtime_call_stats(this: *mut Self, runtime_call_stats: *mut RuntimeCallStats) {
        (*this).runtime_call_stats_ = runtime_call_stats;
    }

    #[inline]
    pub unsafe fn new_u16_ptr(
        buffer_start: *const u16,
        buffer_cursor: *const u16,
        buffer_end: *const u16,
        buffer_pos: usize,
    ) -> Self {
        Self {
            vptr: &raw const Utf16CharacterStream_VTABLE.0.0.slots as *const rt::Table,
            buffer_start_: buffer_start,
            buffer_cursor_: buffer_cursor,
            buffer_end_: buffer_end,
            buffer_pos_: buffer_pos,
            runtime_call_stats_: std::ptr::null_mut::<RuntimeCallStats>(),
            has_parser_error_: false,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self::new_u16_ptr(std::ptr::null::<u16>(), std::ptr::null::<u16>(), std::ptr::null::<u16>(), 0)
    }

    #[inline]
    pub unsafe fn ReadBlockChecked(this: *mut Self, position: usize) -> bool {
        // The callers of this method (Back/Back2/Seek) should handle the easy
        // case (seeking within the current buffer), and we should only get here
        // if we actually require new data.
        // (This is really an efficiency check, not a correctness invariant.)
        let success = !Self::has_parser_error(this)
            && ((**(this as *const *const Utf16CharacterStream_vtable)).ReadBlock)(this, position);
        // Post-conditions: 1, We should always be at the right position.
        //                  2, Cursor should be inside the buffer.
        //                  3, We should have more characters available iff success.
        success
    }
}

// ----------------------------------------------------------------------------
// JavaScript Scanner.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner {
    pub flags_: UnoptimizedCompileFlags,
    /// desc for current token (as returned by Next())
    pub current_: *mut Scanner_TokenDesc,
    /// desc for next token (one token look-ahead)
    pub next_: *mut Scanner_TokenDesc,
    /// desc for the token after next (after peek())
    pub next_next_: *mut Scanner_TokenDesc,
    /// desc for the token after next of next (after
    /// PeekAhead())
    pub next_next_next_: *mut Scanner_TokenDesc,
    /// Input stream. Must be initialized to an Utf16CharacterStream.
    pub source_: *mut Utf16CharacterStream,
    /// One Unicode character look-ahead; c0_ < 0 at the end of the input.
    pub c0_: u32,
    pub token_storage_: [Scanner_TokenDesc; 4],
    /// Whether this scanner encountered an HTML comment.
    pub found_html_comment_: bool,
    pub debug_magic_comment_locations_: Scanner_DebugMagicCommentLocations,
    pub saw_source_mapping_url_magic_comment_at_sign_: bool,
    pub saw_magic_comment_compile_hints_all_: bool,
    pub saw_non_comment_: bool,
    pub per_function_compile_hint_positions_: vector_i32,
    pub per_function_compile_hint_positions_idx_: usize,
    /// Last-seen positions of potentially problematic tokens.
    pub octal_pos_: Scanner_Location,
    pub octal_message_: MessageTemplate,
    pub scanner_error_: MessageTemplate,
    pub scanner_error_location_: Scanner_Location,
}

impl rt::Destroy for Scanner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scanner) { Scanner::dtor(this) }
}

impl Scanner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).per_function_compile_hint_positions_);
        rt::destroy_array(
            &raw mut (*this).token_storage_ as *mut Scanner_TokenDesc,
            rt::len(&raw const (*this).token_storage_),
        );
    }
}

/// Scoped helper for a re-settable bookmark.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_BookmarkScope {
    pub scanner_: *mut Scanner,
    pub bookmark_: usize,
    pub had_parser_error_: bool,
}

impl Scanner_BookmarkScope {
    #[inline]
    pub unsafe fn new(scanner: *mut Scanner) -> Self {
        Self {
            scanner_: scanner,
            bookmark_: *Scanner_BookmarkScope_kNoBookmark.p(),
            had_parser_error_: Scanner::has_parser_error(scanner),
        }
    }
}

impl Scanner {
    /// Sets the Scanner into an error state to stop further scanning and terminate
    /// the parsing by only returning kIllegal tokens after that.
    #[inline(always)]
    pub unsafe fn set_parser_error(this: *mut Self) {
        if !Self::has_parser_error(this) {
            (*this).c0_ = Self::kEndOfInput;
            Utf16CharacterStream::set_parser_error((*this).source_);
            for desc in rt::each_in(&raw mut (*this).token_storage_) {
                if (*desc).token != Token::kUninitialized {
                    (*desc).token = Token::kIllegal;
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn reset_parser_error_flag(this: *mut Self) {
        Utf16CharacterStream::reset_parser_error_flag((*this).source_);
    }

    #[inline(always)]
    pub unsafe fn has_parser_error(this: *const Self) -> bool {
        Utf16CharacterStream::has_parser_error((*this).source_)
    }
}

/// Representation of an interval of source positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_Location {
    pub beg_pos: i32,
    pub end_pos: i32,
}

impl Scanner_Location {
    #[inline]
    pub unsafe fn new_i32(b: i32, e: i32) -> Self { Self { beg_pos: b, end_pos: e } }

    #[inline]
    pub unsafe fn new() -> Self { Self { beg_pos: 0, end_pos: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.end_pos.wrapping_sub(self.beg_pos) }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.beg_pos >= 0 && self.beg_pos <= self.end_pos }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new_i32(-1, -1) }
}

impl Scanner {
    /// -1 is outside of the range of any real source code.
    pub const kEndOfInput: u32 = Utf16CharacterStream::kEndOfInput;

    pub const kInvalidSequence: u32 = u32::MAX;

    #[inline]
    pub unsafe fn Invalid() -> u32 { Self::kInvalidSequence }

    /// Checks the character after peek(); declines if lookahead is buffered.
    #[inline]
    pub unsafe fn HasImmediateCommaOrRightBracket(this: *const Self) -> bool {
        (*Self::next_next(this)).token == Token::kUninitialized
            && ((*this).c0_ == b',' as u32 || (*this).c0_ == b']' as u32)
    }

    /// Returns the current token again.
    #[inline]
    pub unsafe fn current_token(this: *const Self) -> Token_Value { (*Self::current(this)).token }

    /// Returns the location information for the current token
    /// (the token last returned by Next()).
    #[inline]
    pub unsafe fn location(this: *const Self) -> *const Scanner_Location { &raw const (*Self::current(this)).location }

    /// This error is specifically an invalid hex or unicode escape sequence.
    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).scanner_error_ != message_template::kNone }

    #[inline]
    pub unsafe fn error(this: *const Self) -> MessageTemplate { (*this).scanner_error_ }

    #[inline]
    pub unsafe fn error_location(this: *const Self) -> *const Scanner_Location {
        &raw const (*this).scanner_error_location_
    }

    #[inline]
    pub unsafe fn has_invalid_template_escape(this: *const Self) -> bool {
        (*Self::current(this)).invalid_template_escape_message != message_template::kNone
    }

    #[inline]
    pub unsafe fn invalid_template_escape_message(this: *const Self) -> MessageTemplate {
        (*Self::current(this)).invalid_template_escape_message
    }

    #[inline]
    pub unsafe fn clear_invalid_template_escape_message(this: *mut Self) {
        (*(*this).current_).invalid_template_escape_message = message_template::kNone;
    }

    #[inline]
    pub unsafe fn invalid_template_escape_location(this: *const Self) -> Scanner_Location {
        (*Self::current(this)).invalid_template_escape_location
    }

    // Similar functions for the upcoming token.

    /// One token look-ahead (past the token returned by Next()).
    #[inline]
    pub unsafe fn peek(this: *const Self) -> Token_Value { (*Self::next_const(this)).token }

    #[inline]
    pub unsafe fn peek_location(this: *const Self) -> *const Scanner_Location {
        &raw const (*Self::next_const(this)).location
    }

    #[inline]
    pub unsafe fn literal_contains_escapes(this: *const Self) -> bool {
        Self::LiteralContainsEscapes(Self::current(this))
    }

    #[inline]
    pub unsafe fn next_literal_contains_escapes(this: *const Self) -> bool {
        Self::LiteralContainsEscapes(Self::next_const(this))
    }

    #[inline]
    pub unsafe fn BigIntLiteral(this: *const Self) -> base_Vector_d161b<u8> { Self::literal_one_byte_string(this) }

    #[inline]
    pub unsafe fn NextLiteralExactlyEquals_11(this: *mut Self, s: *const [i8; 11]) -> bool {
        // The length of the token is used to make sure the literal equals without
        // taking escape sequences (e.g., "use \x73trict") or line continuations
        // (e.g., "use \(newline) strict") into account.
        if !Self::is_next_literal_one_byte(this) {
            return false;
        }
        if (*Self::peek_location(this)).length() as usize != 11 + 1 {
            return false;
        }
        let next = Self::next_literal_one_byte_string(this);
        let chars = next.begin() as *const i8;
        next.length() as usize == 11 - 1 && strncmp(s as *const i8, chars, 11 - 1) == 0
    }

    #[inline]
    pub unsafe fn CurrentLiteralEquals_10(this: *mut Self, s: *const [i8; 10]) -> bool {
        if !Self::is_literal_one_byte(this) {
            return false;
        }
        let current = Self::literal_one_byte_string(this);
        let chars = current.begin() as *const i8;
        current.length() as usize == 10 - 1 && strncmp(s as *const i8, chars, 10 - 1) == 0
    }

    /// Returns the location of the last seen octal literal.
    #[inline]
    pub unsafe fn octal_position(this: *const Self) -> Scanner_Location { (*this).octal_pos_ }

    #[inline]
    pub unsafe fn clear_octal_position(this: *mut Self) {
        (*this).octal_pos_ = Scanner_Location::invalid();
        (*this).octal_message_ = message_template::kNone;
    }

    #[inline]
    pub unsafe fn octal_message(this: *const Self) -> MessageTemplate { (*this).octal_message_ }

    /// Returns the value of the last smi that was scanned.
    #[inline]
    pub unsafe fn smi_value(this: *const Self) -> u32 { (*Self::current(this)).smi_value }

    /// Returns true if there was a line terminator before the peek'ed token,
    /// possibly inside a multi-line comment.
    #[inline]
    pub unsafe fn HasLineTerminatorBeforeNext(this: *const Self) -> bool {
        (*Self::next_const(this)).after_line_terminator
    }

    #[inline]
    pub unsafe fn HasLineTerminatorAfterNext(this: *mut Self) -> bool {
        Self::PeekAhead(this);
        (*Self::next_next(this)).after_line_terminator
    }

    #[inline]
    pub unsafe fn HasLineTerminatorAfterNextNext(this: *mut Self) -> bool {
        Self::PeekAheadAhead(this);
        (*Self::next_next_next(this)).after_line_terminator
    }

    /// Scans the input as a template literal
    #[inline]
    pub unsafe fn ScanTemplateContinuation(this: *mut Self) -> Token_Value { Self::ScanTemplateSpan(this) }
}

/// Source locations of the values of the debug magic comments. A location is
/// invalid if there was no such comment, or if the last one was malformed; it
/// is empty if the last one had an empty value. In both cases there is no
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_DebugMagicCommentLocations {
    pub source_url: Scanner_Location,
    pub source_mapping_url: Scanner_Location,
    pub debug_id: Scanner_Location,
}

impl Scanner_DebugMagicCommentLocations {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            source_url: Scanner_Location::invalid(),
            source_mapping_url: Scanner_Location::invalid(),
            debug_id: Scanner_Location::invalid(),
        }
    }
}

impl Scanner {
    #[inline]
    pub unsafe fn debug_magic_comment_locations(this: *const Self) -> *const Scanner_DebugMagicCommentLocations {
        &raw const (*this).debug_magic_comment_locations_
    }

    #[inline]
    pub unsafe fn SawSourceMappingUrlMagicCommentAtSign(this: *const Self) -> bool {
        (*this).saw_source_mapping_url_magic_comment_at_sign_
    }

    #[inline]
    pub unsafe fn SawMagicCommentCompileHintsAll(this: *const Self) -> bool {
        (*this).saw_magic_comment_compile_hints_all_
    }

    #[inline]
    pub unsafe fn FoundHtmlComment(this: *const Self) -> bool { (*this).found_html_comment_ }

    #[inline]
    pub unsafe fn stream(this: *const Self) -> *const Utf16CharacterStream { (*this).source_ }
}

pub type Scanner_NumberKind = u32;
impl Scanner {
    pub const IMPLICIT_OCTAL: Scanner_NumberKind = 0;
    pub const BINARY: Scanner_NumberKind = 1;
    pub const OCTAL: Scanner_NumberKind = 2;
    pub const HEX: Scanner_NumberKind = 3;
    pub const DECIMAL: Scanner_NumberKind = 4;
    pub const DECIMAL_WITH_LEADING_ZERO: Scanner_NumberKind = 5;
}

/// The current and look-ahead tokens.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scanner_TokenDesc {
    pub location: Scanner_Location,
    pub literal_chars: LiteralBuffer,
    pub raw_literal_chars: LiteralBuffer,
    pub token: Token_Value,
    pub invalid_template_escape_message: MessageTemplate,
    pub invalid_template_escape_location: Scanner_Location,
    pub number_kind: Scanner_NumberKind,
    pub smi_value: u32,
    pub after_line_terminator: bool,
}

impl rt::Destroy for Scanner_TokenDesc {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scanner_TokenDesc) { Scanner_TokenDesc::dtor(this) }
}

impl Scanner_TokenDesc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            location: Scanner_Location::new_i32(0, 0),
            literal_chars: LiteralBuffer::new(),
            raw_literal_chars: LiteralBuffer::new(),
            token: Token::kUninitialized,
            invalid_template_escape_message: message_template::kNone,
            invalid_template_escape_location: Scanner_Location::new(),
            number_kind: 0,
            smi_value: 0,
            after_line_terminator: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LiteralBuffer::dtor(&raw mut (*this).raw_literal_chars);
        LiteralBuffer::dtor(&raw mut (*this).literal_chars);
    }
}

impl Scanner {
    #[inline]
    pub unsafe fn IsValidBigIntKind(this: *mut Self, kind: Scanner_NumberKind) -> bool {
        base_IsInRange_T_T_T_20_3e54d(kind, Self::BINARY, Self::DECIMAL)
    }

    #[inline]
    pub unsafe fn IsDecimalNumberKind(this: *mut Self, kind: Scanner_NumberKind) -> bool {
        base_IsInRange_T_T_T_20_3e54d(kind, Self::DECIMAL, Self::DECIMAL_WITH_LEADING_ZERO)
    }

    pub const kCharacterLookaheadBufferSize: i32 = 1;

    pub const kMaxAscii: i32 = 127;

    /// Call this after setting source_ to the input.
    #[inline]
    pub unsafe fn Init(this: *mut Self) {
        // Set c0_ (one character ahead)
        const { assert!(Self::kCharacterLookaheadBufferSize == 1) };
        Self::Advance_0(this);
        (*this).current_ = &raw mut (*this).token_storage_[0];
        (*this).next_ = &raw mut (*this).token_storage_[1];
        (*this).next_next_ = &raw mut (*this).token_storage_[2];
        (*this).next_next_next_ = &raw mut (*this).token_storage_[3];
        (*this).found_html_comment_ = false;
        (*this).scanner_error_ = message_template::kNone;
    }

    #[inline]
    pub unsafe fn ReportScannerError_Location_ref(
        this: *mut Self,
        location: *const Scanner_Location,
        error: MessageTemplate,
    ) {
        if Self::has_error(this) {
            return;
        }
        (*this).scanner_error_ = error;
        (*this).scanner_error_location_ = *location;
    }

    #[inline]
    pub unsafe fn ReportScannerError(this: *mut Self, pos: i32, error: MessageTemplate) {
        if Self::has_error(this) {
            return;
        }
        (*this).scanner_error_ = error;
        (*this).scanner_error_location_ = Scanner_Location::new_i32(pos, pos.wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn AddLiteralChar_u32(this: *mut Self, c: u32) {
        LiteralBuffer::AddChar_u32(&raw mut (*Self::next(this)).literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn AddLiteralChar(this: *mut Self, c: i8) {
        LiteralBuffer::AddChar(&raw mut (*Self::next(this)).literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn AddRawLiteralChar(this: *mut Self, c: u32) {
        LiteralBuffer::AddChar_u32(&raw mut (*Self::next(this)).raw_literal_chars, c);
    }

    #[inline(always)]
    pub unsafe fn AddLiteralCharAdvance(this: *mut Self) {
        Self::AddLiteralChar_u32(this, (*this).c0_);
        Self::Advance_0(this);
    }

    /// Low-level scanning support.
    #[inline]
    pub unsafe fn Advance_0(this: *mut Self) { (*this).c0_ = Utf16CharacterStream::Advance((*this).source_); }

    #[inline]
    pub unsafe fn Advance_1(this: *mut Self) {
        Self::AddRawLiteralChar(this, (*this).c0_);
        (*this).c0_ = Utf16CharacterStream::Advance((*this).source_);
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_607_37418(this: *mut Self, check: Scanner_SkipWhiteSpace_Lambda) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_f2077((*this).source_, check);
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_607_cf790(
        this: *mut Self,
        check: Scanner_SkipSingleLineComment_Lambda,
    ) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_4134b((*this).source_, check);
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_607_3241a(
        this: *mut Self,
        check: Scanner_SkipMultiLineComment_Lambda_392,
    ) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_591b2((*this).source_, check);
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntil_Lambda_Lambda_607_db8c4(
        this: *mut Self,
        check: Scanner_SkipMultiLineComment_Lambda_417,
    ) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntil_Lambda_Lambda_77_d298f((*this).source_, check);
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_612_d6217(
        this: *mut Self,
        check: Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        on_range: Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    ) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_105_47a92(
            (*this).source_,
            check,
            on_range,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_612_83ca4(
        this: *mut Self,
        check: Scanner_ScanString_Lambda_576,
        on_range: Scanner_ScanString_Lambda_580,
    ) {
        (*this).c0_ = Utf16CharacterStream::internal_AdvanceUntilRange_Lambda_Lambda_Lambda_Lambda_105_ae23f(
            (*this).source_,
            check,
            on_range,
        );
    }

    #[inline]
    pub unsafe fn CombineSurrogatePair(this: *mut Self) -> bool {
        if Utf16::IsLeadSurrogate((*this).c0_ as i32) {
            let c1 = Utf16CharacterStream::Advance((*this).source_);
            if Utf16::IsTrailSurrogate(c1 as i32) {
                (*this).c0_ = Utf16::CombineSurrogatePair((*this).c0_, c1) as u32;
                return true;
            }
            Utf16CharacterStream::Back((*this).source_);
        }
        false
    }

    #[inline]
    pub unsafe fn PushBack(this: *mut Self, ch: u32) {
        Utf16CharacterStream::Back((*this).source_);
        (*this).c0_ = ch;
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self) -> u32 { Utf16CharacterStream::Peek((*this).source_) }

    #[inline]
    pub unsafe fn Select(this: *mut Self, tok: Token_Value) -> Token_Value {
        Self::Advance_0(this);
        tok
    }

    #[inline]
    pub unsafe fn Select_u32(this: *mut Self, next: u32, then: Token_Value, else_: Token_Value) -> Token_Value {
        Self::Advance_0(this);
        if (*this).c0_ == next {
            Self::Advance_0(this);
            then
        } else {
            else_
        }
    }

    /// Returns the literal string, if any, for the current token (the
    /// token last returned by Next()). The string is 0-terminated.
    /// Literal strings are collected for identifiers, strings, numbers as well
    /// as for template literals. For template literals we also collect the raw
    /// form.
    /// These functions only give the correct result if the literal was scanned
    /// when a LiteralScope object is alive.
    ///
    /// Current usage of these functions is unfortunately a little undisciplined,
    /// and is_literal_one_byte() + is_literal_one_byte_string() is also
    /// requested for tokens that do not have a literal. Hence, we treat any
    /// token as a one-byte literal. E.g. Token::kFunction pretends to have a
    /// literal "function".
    #[inline]
    pub unsafe fn literal_one_byte_string(this: *const Self) -> base_Vector_d161b<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::current(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn literal_two_byte_string(this: *const Self) -> base_Vector_d161b<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::current(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn is_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::current(this)).literal_chars)
    }

    /// Returns the literal string for the next token (the token that
    /// would be returned if Next() were called).
    #[inline]
    pub unsafe fn next_literal_one_byte_string(this: *const Self) -> base_Vector_d161b<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn next_literal_two_byte_string(this: *const Self) -> base_Vector_d161b<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn is_next_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::next_const(this)).literal_chars)
    }

    #[inline]
    pub unsafe fn raw_literal_one_byte_string(this: *const Self) -> base_Vector_d161b<u8> {
        LiteralBuffer::one_byte_literal(&raw const (*Self::current(this)).raw_literal_chars)
    }

    #[inline]
    pub unsafe fn raw_literal_two_byte_string(this: *const Self) -> base_Vector_d161b<u16> {
        LiteralBuffer::two_byte_literal(&raw const (*Self::current(this)).raw_literal_chars)
    }

    #[inline]
    pub unsafe fn is_raw_literal_one_byte(this: *const Self) -> bool {
        LiteralBuffer::is_one_byte(&raw const (*Self::current(this)).raw_literal_chars)
    }

    /// Return the current source position.
    #[inline]
    pub unsafe fn source_pos(this: *mut Self) -> i32 {
        (Utf16CharacterStream::pos((*this).source_) as i32).wrapping_sub(Self::kCharacterLookaheadBufferSize)
    }

    #[inline]
    pub unsafe fn LiteralContainsEscapes(token: *const Scanner_TokenDesc) -> bool {
        let location = (*token).location;
        let mut source_length = location.end_pos.wrapping_sub(location.beg_pos);
        if (*token).token == Token::kString {
            // Subtract delimiters.
            source_length = source_length.wrapping_sub(2);
        }
        LiteralBuffer::length(&raw const (*token).literal_chars) != source_length
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut Scanner_TokenDesc { (*this).next_ }

    #[inline]
    pub unsafe fn current(this: *const Self) -> *const Scanner_TokenDesc { (*this).current_ }

    #[inline]
    pub unsafe fn next_const(this: *const Self) -> *const Scanner_TokenDesc { (*this).next_ }

    #[inline]
    pub unsafe fn next_next(this: *const Self) -> *const Scanner_TokenDesc { (*this).next_next_ }

    #[inline]
    pub unsafe fn next_next_next(this: *const Self) -> *const Scanner_TokenDesc { (*this).next_next_next_ }
}
