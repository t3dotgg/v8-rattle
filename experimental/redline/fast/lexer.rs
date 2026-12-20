// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/lexer.cc, experimental/redline/fast/lexer.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::src::numbers::conversions::{ALLOW_NON_DECIMAL_PREFIX, NO_CONVERSION_FLAG, StringToDouble};
use crate::src::strings::char_predicates::{IsIdentifierPart, IsIdentifierStart, IsWhiteSpace};

pub const kEndOfInput: u32 = 0xFFFFFFFF;

pub unsafe fn IsLineTerminator(c: u32) -> bool { c == b'\n' as u32 || c == 13 || c == 0x2028 || c == 0x2029 }

pub unsafe fn IsAsciiIdentifierStart(c: u32) -> bool {
    (c >= b'a' as u32 && c <= b'z' as u32)
        || (c >= b'A' as u32 && c <= b'Z' as u32)
        || c == b'_' as u32
        || c == b'$' as u32
}

pub unsafe fn IsAsciiIdentifierPart(c: u32) -> bool {
    IsAsciiIdentifierStart(c) || (c >= b'0' as u32 && c <= b'9' as u32)
}

pub unsafe fn IsIdStart(c: u32) -> bool {
    if c < 128 {
        return IsAsciiIdentifierStart(c);
    }
    if c == kEndOfInput {
        return false;
    }
    IsIdentifierStart(c)
}

pub unsafe fn IsIdPart(c: u32) -> bool {
    if c < 128 {
        return IsAsciiIdentifierPart(c);
    }
    if c == kEndOfInput {
        return false;
    }
    IsIdentifierPart(c)
}

pub unsafe fn IsJsWhiteSpace(c: u32) -> bool {
    if c == b' ' as u32 || c == 9 || c == 0x0B || c == 0x0C {
        return true;
    }
    if c < 128 || c == kEndOfInput {
        return false;
    }
    IsWhiteSpace(c)
}

pub unsafe fn HexValue(c: u32) -> i32 {
    if c >= b'0' as u32 && c <= b'9' as u32 {
        return c.wrapping_sub(b'0' as u32) as i32;
    }
    if c >= b'a' as u32 && c <= b'f' as u32 {
        return c.wrapping_sub(b'a' as u32).wrapping_add(10) as i32;
    }
    if c >= b'A' as u32 && c <= b'F' as u32 {
        return c.wrapping_sub(b'A' as u32).wrapping_add(10) as i32;
    }
    -1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeywordEntry {
    pub text: *const i8,
    pub tok: Tok,
}

pub static kKeywords: rt::Const<[KeywordEntry; 36]> = rt::Const::new([
    KeywordEntry { text: c"break".as_ptr(), tok: tok::kBreak },
    KeywordEntry { text: c"case".as_ptr(), tok: tok::kCase },
    KeywordEntry { text: c"catch".as_ptr(), tok: tok::kCatch },
    KeywordEntry { text: c"class".as_ptr(), tok: tok::kClass },
    KeywordEntry { text: c"const".as_ptr(), tok: tok::kConst },
    KeywordEntry { text: c"continue".as_ptr(), tok: tok::kContinue },
    KeywordEntry { text: c"debugger".as_ptr(), tok: tok::kDebugger },
    KeywordEntry { text: c"default".as_ptr(), tok: tok::kDefault },
    KeywordEntry { text: c"delete".as_ptr(), tok: tok::kDelete },
    KeywordEntry { text: c"do".as_ptr(), tok: tok::kDo },
    KeywordEntry { text: c"else".as_ptr(), tok: tok::kElse },
    KeywordEntry { text: c"enum".as_ptr(), tok: tok::kEnum },
    KeywordEntry { text: c"export".as_ptr(), tok: tok::kExport },
    KeywordEntry { text: c"extends".as_ptr(), tok: tok::kExtends },
    KeywordEntry { text: c"false".as_ptr(), tok: tok::kFalse },
    KeywordEntry { text: c"finally".as_ptr(), tok: tok::kFinally },
    KeywordEntry { text: c"for".as_ptr(), tok: tok::kFor },
    KeywordEntry { text: c"function".as_ptr(), tok: tok::kFunction },
    KeywordEntry { text: c"if".as_ptr(), tok: tok::kIf },
    KeywordEntry { text: c"import".as_ptr(), tok: tok::kImport },
    KeywordEntry { text: c"in".as_ptr(), tok: tok::kIn },
    KeywordEntry { text: c"instanceof".as_ptr(), tok: tok::kInstanceof },
    KeywordEntry { text: c"new".as_ptr(), tok: tok::kNew },
    KeywordEntry { text: c"null".as_ptr(), tok: tok::kNull },
    KeywordEntry { text: c"return".as_ptr(), tok: tok::kReturn },
    KeywordEntry { text: c"super".as_ptr(), tok: tok::kSuper },
    KeywordEntry { text: c"switch".as_ptr(), tok: tok::kSwitch },
    KeywordEntry { text: c"this".as_ptr(), tok: tok::kThis },
    KeywordEntry { text: c"throw".as_ptr(), tok: tok::kThrow },
    KeywordEntry { text: c"true".as_ptr(), tok: tok::kTrue },
    KeywordEntry { text: c"try".as_ptr(), tok: tok::kTry },
    KeywordEntry { text: c"typeof".as_ptr(), tok: tok::kTypeof },
    KeywordEntry { text: c"var".as_ptr(), tok: tok::kVar },
    KeywordEntry { text: c"void".as_ptr(), tok: tok::kVoid },
    KeywordEntry { text: c"while".as_ptr(), tok: tok::kWhile },
    KeywordEntry { text: c"with".as_ptr(), tok: tok::kWith },
]);

pub unsafe fn LookupKeyword(text: basic_string_view<i8, char_traits_i8>) -> Tok {
    if text.size() < 2 || text.size() > 10 {
        return tok::kName;
    }
    for entry in rt::each_in(kKeywords.p()) {
        if op_eq_i8_char_traits_i8_1(
            text,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*entry).text),
        ) {
            return (*entry).tok;
        }
    }
    tok::kName
}

pub unsafe fn TokName(tok: Tok) -> *const i8 {
    match tok {
        tok::kLeftBrace => return c"{".as_ptr(),
        tok::kRightBrace => return c"}".as_ptr(),
        tok::kLeftParen => return c"(".as_ptr(),
        tok::kRightParen => return c")".as_ptr(),
        tok::kLeftBracket => return c"[".as_ptr(),
        tok::kRightBracket => return c"]".as_ptr(),
        tok::kPeriod => return c".".as_ptr(),
        tok::kEllipsis => return c"...".as_ptr(),
        tok::kSemicolon => return c";".as_ptr(),
        tok::kComma => return c",".as_ptr(),
        tok::kLessThan => return c"<".as_ptr(),
        tok::kGreaterThan => return c">".as_ptr(),
        tok::kLessThanEq => return c"<=".as_ptr(),
        tok::kGreaterThanEq => return c">=".as_ptr(),
        tok::kEq => return c"==".as_ptr(),
        tok::kNotEq => return c"!=".as_ptr(),
        tok::kStrictEq => return c"===".as_ptr(),
        tok::kStrictNotEq => return c"!==".as_ptr(),
        tok::kAdd => return c"+".as_ptr(),
        tok::kSub => return c"-".as_ptr(),
        tok::kMul => return c"*".as_ptr(),
        tok::kDiv => return c"/".as_ptr(),
        tok::kMod => return c"%".as_ptr(),
        tok::kExp => return c"**".as_ptr(),
        tok::kInc => return c"++".as_ptr(),
        tok::kDec => return c"--".as_ptr(),
        tok::kShl => return c"<<".as_ptr(),
        tok::kSar => return c">>".as_ptr(),
        tok::kShr => return c">>>".as_ptr(),
        tok::kBitAnd => return c"&".as_ptr(),
        tok::kBitOr => return c"|".as_ptr(),
        tok::kBitXor => return c"^".as_ptr(),
        tok::kNot => return c"!".as_ptr(),
        tok::kBitNot => return c"~".as_ptr(),
        tok::kAnd => return c"&&".as_ptr(),
        tok::kOr => return c"||".as_ptr(),
        tok::kNullish => return c"??".as_ptr(),
        tok::kQuestion => return c"?".as_ptr(),
        tok::kQuestionPeriod => return c"?.".as_ptr(),
        tok::kColon => return c":".as_ptr(),
        tok::kAssign => return c"=".as_ptr(),
        tok::kAssignAdd => return c"+=".as_ptr(),
        tok::kAssignSub => return c"-=".as_ptr(),
        tok::kAssignMul => return c"*=".as_ptr(),
        tok::kAssignDiv => return c"/=".as_ptr(),
        tok::kAssignMod => return c"%=".as_ptr(),
        tok::kAssignExp => return c"**=".as_ptr(),
        tok::kAssignShl => return c"<<=".as_ptr(),
        tok::kAssignSar => return c">>=".as_ptr(),
        tok::kAssignShr => return c">>>=".as_ptr(),
        tok::kAssignBitAnd => return c"&=".as_ptr(),
        tok::kAssignBitOr => return c"|=".as_ptr(),
        tok::kAssignBitXor => return c"^=".as_ptr(),
        tok::kAssignAnd => return c"&&=".as_ptr(),
        tok::kAssignOr => return c"||=".as_ptr(),
        tok::kAssignNullish => return c"??=".as_ptr(),
        tok::kArrow => return c"=>".as_ptr(),
        tok::kAt => return c"@".as_ptr(),
        tok::kBreak => return c"break".as_ptr(),
        tok::kCase => return c"case".as_ptr(),
        tok::kCatch => return c"catch".as_ptr(),
        tok::kClass => return c"class".as_ptr(),
        tok::kConst => return c"const".as_ptr(),
        tok::kContinue => return c"continue".as_ptr(),
        tok::kDebugger => return c"debugger".as_ptr(),
        tok::kDefault => return c"default".as_ptr(),
        tok::kDelete => return c"delete".as_ptr(),
        tok::kDo => return c"do".as_ptr(),
        tok::kElse => return c"else".as_ptr(),
        tok::kEnum => return c"enum".as_ptr(),
        tok::kExport => return c"export".as_ptr(),
        tok::kExtends => return c"extends".as_ptr(),
        tok::kFalse => return c"false".as_ptr(),
        tok::kFinally => return c"finally".as_ptr(),
        tok::kFor => return c"for".as_ptr(),
        tok::kFunction => return c"function".as_ptr(),
        tok::kIf => return c"if".as_ptr(),
        tok::kImport => return c"import".as_ptr(),
        tok::kIn => return c"in".as_ptr(),
        tok::kInstanceof => return c"instanceof".as_ptr(),
        tok::kNew => return c"new".as_ptr(),
        tok::kNull => return c"null".as_ptr(),
        tok::kReturn => return c"return".as_ptr(),
        tok::kSuper => return c"super".as_ptr(),
        tok::kSwitch => return c"switch".as_ptr(),
        tok::kThis => return c"this".as_ptr(),
        tok::kThrow => return c"throw".as_ptr(),
        tok::kTrue => return c"true".as_ptr(),
        tok::kTry => return c"try".as_ptr(),
        tok::kTypeof => return c"typeof".as_ptr(),
        tok::kVar => return c"var".as_ptr(),
        tok::kVoid => return c"void".as_ptr(),
        tok::kWhile => return c"while".as_ptr(),
        tok::kWith => return c"with".as_ptr(),
        tok::kName => return c"identifier".as_ptr(),
        tok::kPrivateName => return c"private name".as_ptr(),
        tok::kNumber => return c"number".as_ptr(),
        tok::kBigInt => return c"bigint".as_ptr(),
        tok::kString => return c"string".as_ptr(),
        tok::kTemplateHead | tok::kNoSubstitutionTemplate | tok::kTemplateMiddle | tok::kTemplateTail => {
            return c"template".as_ptr();
        }
        tok::kRegExp => return c"regexp".as_ptr(),
        tok::kEOF => return c"end of input".as_ptr(),
        tok::kIllegal => return c"illegal token".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn IsKeyword(tok: Tok) -> bool { tok >= tok::kBreak && tok <= tok::kWith }

pub unsafe fn IsAssignmentOperator(tok: Tok) -> bool { tok >= tok::kAssign && tok <= tok::kAssignNullish }

/// UTF-8 helpers shared with the printer.
pub unsafe fn AppendUtf8(out: *mut basic_string<i8>, c: u32) {
    if c < 0x80 {
        <basic_string<i8>>::push_back(out, c as i8);
    } else if c < 0x800 {
        <basic_string<i8>>::push_back(out, (0xC0 | (c >> 6)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | (c & 0x3F)) as i8);
    } else if c < 0x10000 {
        // Includes lone surrogates (WTF-8).
        <basic_string<i8>>::push_back(out, (0xE0 | (c >> 12)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | ((c >> 6) & 0x3F)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | (c & 0x3F)) as i8);
    } else {
        <basic_string<i8>>::push_back(out, (0xF0 | (c >> 18)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | ((c >> 12) & 0x3F)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | ((c >> 6) & 0x3F)) as i8);
        <basic_string<i8>>::push_back(out, (0x80 | (c & 0x3F)) as i8);
    }
}

/// Decodes one code point at `pos` (returns U+FFFD for malformed input and
/// consumes one byte).
pub unsafe fn DecodeUtf8(text: basic_string_view<i8, char_traits_i8>, pos: usize, length: *mut usize) -> u32 {
    if pos >= text.size() {
        *length = 0;
        return kEndOfInput;
    }
    let b0 = *text.op_index(pos) as u8;
    if b0 < 0x80 {
        *length = 1;
        return b0 as u32;
    }
    let extra: i32;
    let mut c: u32;
    if (b0 & 0xE0) == 0xC0 {
        extra = 1;
        c = (b0 & 0x1F) as u32;
    } else if (b0 & 0xF0) == 0xE0 {
        extra = 2;
        c = (b0 & 0x0F) as u32;
    } else if (b0 & 0xF8) == 0xF0 {
        extra = 3;
        c = (b0 & 7) as u32;
    } else {
        *length = 1;
        return 0xFFFD;
    }
    let mut i: i32 = 1;
    while i <= extra {
        if pos.wrapping_add(i as usize) >= text.size() {
            *length = 1;
            return 0xFFFD;
        }
        let b = *text.op_index(pos.wrapping_add(i as usize)) as u8;
        if (b & 0xC0) != 0x80 {
            *length = 1;
            return 0xFFFD;
        }
        c = (c << 6) | (b & 0x3F) as u32;
        i = i.wrapping_add(1);
    }
    let min_code: u32 = if extra == 1 {
        0x80
    } else if extra == 2 {
        0x800
    } else {
        0x10000
    };
    if c < min_code || c > 0x10FFFF {
        *length = 1;
        return 0xFFFD;
    }
    *length = (extra as usize).wrapping_add(1);
    c
}

impl Lexer {
    pub unsafe fn ctor(this: *mut Self, source: basic_string_view<i8, char_traits_i8>) {
        (*this).source_ = source;
        (*this).pos_ = 0;
        (*this).token_start_ = 0;
        (*this).at_line_start_ = true;
        Token::ctor(&raw mut (*this).token_);
        <basic_string<i8>>::ctor(&raw mut (*this).error_);
        (*this).error_pos_ = -1;
        // Skip a UTF-8 BOM.
        if (*this).source_.size() >= 3
            && *(*this).source_.op_index(0) as u8 == 0xEF
            && *(*this).source_.op_index(1) as u8 == 0xBB
            && *(*this).source_.op_index(2) as u8 == 0xBF
        {
            (*this).pos_ = 3;
        }
        // Hashbang comment.
        if op_eq_i8_char_traits_i8_1(
            (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"#!".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ) {
            let mut len: usize = 0;
            while (*this).pos_ < (*this).source_.size() {
                let c = Self::Peek(this, &raw mut len);
                if IsLineTerminator(c) {
                    break;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(len);
            }
        }
    }

    /// Returns the code point at pos_ and its length in bytes (0 at EOF).
    pub unsafe fn Peek(this: *const Self, length: *mut usize) -> u32 {
        DecodeUtf8((*this).source_, (*this).pos_, length)
    }

    pub unsafe fn PeekAt(this: *const Self, pos: usize, length: *mut usize) -> u32 {
        DecodeUtf8((*this).source_, pos, length)
    }

    pub unsafe fn SetError(this: *mut Self, message: *const basic_string<i8>, pos: usize) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).error_) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).error_, message);
            (*this).error_pos_ = pos as i32;
        }
    }

    pub unsafe fn SkipWhitespaceAndComments(this: *mut Self, newline_seen: *mut bool) {
        let mut len: usize = 0;
        while (*this).pos_ < (*this).source_.size() {
            let mut c = Self::Peek(this, &raw mut len);
            if IsLineTerminator(c) {
                *newline_seen = true;
                (*this).at_line_start_ = true;
                (*this).pos_ = (*this).pos_.wrapping_add(len);
                continue;
            }
            if IsJsWhiteSpace(c) || c == 0xA0 || c == 0xFEFF {
                (*this).pos_ = (*this).pos_.wrapping_add(len);
                continue;
            }
            if c == b'/' as u32 {
                let mut len2: usize = 0;
                let c2 = Self::PeekAt(this, (*this).pos_.wrapping_add(1), &raw mut len2);
                if c2 == b'/' as u32 {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    while (*this).pos_ < (*this).source_.size() {
                        c = Self::Peek(this, &raw mut len);
                        if IsLineTerminator(c) {
                            break;
                        }
                        (*this).pos_ = (*this).pos_.wrapping_add(len);
                    }
                    continue;
                }
                if c2 == b'*' as u32 {
                    let comment_start = (*this).pos_;
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    let mut closed = false;
                    while (*this).pos_ < (*this).source_.size() {
                        c = Self::Peek(this, &raw mut len);
                        if c == b'*' as u32
                            && (*this).pos_.wrapping_add(1) < (*this).source_.size()
                            && *(*this).source_.op_index((*this).pos_.wrapping_add(1)) as u8 == b'/'
                        {
                            (*this).pos_ = (*this).pos_.wrapping_add(2);
                            closed = true;
                            break;
                        }
                        if IsLineTerminator(c) {
                            *newline_seen = true;
                            (*this).at_line_start_ = true;
                        }
                        (*this).pos_ = (*this).pos_.wrapping_add(len);
                    }
                    if !closed {
                        {
                            rt::temp!(t_1, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_1.p(),
                                c"Unterminated comment".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::SetError(this, t_1.live(), comment_start);
                        }
                    }
                    continue;
                }
                return;
            }
            // Annex B HTML-like comments (script goal only).
            if c == b'<' as u32
                && op_eq_i8_char_traits_i8_1(
                    (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 4),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<!--".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                (*this).pos_ = (*this).pos_.wrapping_add(4);
                while (*this).pos_ < (*this).source_.size() {
                    c = Self::Peek(this, &raw mut len);
                    if IsLineTerminator(c) {
                        break;
                    }
                    (*this).pos_ = (*this).pos_.wrapping_add(len);
                }
                continue;
            }
            if c == b'-' as u32
                && (*this).at_line_start_
                && op_eq_i8_char_traits_i8_1(
                    (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"-->".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                (*this).pos_ = (*this).pos_.wrapping_add(3);
                while (*this).pos_ < (*this).source_.size() {
                    c = Self::Peek(this, &raw mut len);
                    if IsLineTerminator(c) {
                        break;
                    }
                    (*this).pos_ = (*this).pos_.wrapping_add(len);
                }
                continue;
            }
            return;
        }
    }

    /// Scans the next token; '/' and '/=' are returned as division operators.
    pub unsafe fn Next(this: *mut Self) -> *const Token {
        let mut newline_seen = false;
        Self::SkipWhitespaceAndComments(this, &raw mut newline_seen);
        {
            rt::temp!(t_1, Token);
            Token::ctor(t_1.p());
            Token::fast_op_assign_Token_ref_ea357(&raw mut (*this).token_, t_1.live());
        }
        (*this).token_.newline_before = newline_seen;
        (*this).token_start_ = (*this).pos_;
        (*this).token_.start = (*this).pos_ as i32;
        if (*this).pos_ >= (*this).source_.size() {
            (*this).token_.type_ = tok::kEOF;
            (*this).token_.end = (*this).token_.start;
            return &raw const (*this).token_;
        }
        Self::ScanToken(this);
        (*this).at_line_start_ = false;
        &raw const (*this).token_
    }

    pub unsafe fn Finish(this: *mut Self, type_: Tok) {
        (*this).token_.type_ = type_;
        (*this).token_.end = (*this).pos_ as i32;
    }

    pub unsafe fn ScanToken(this: *mut Self) {
        let mut len: usize = 0;
        let c = Self::Peek(this, &raw mut len);
        match c {
            123 /* '{' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kLeftBrace);
                return;
            }
            125 /* '}' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kRightBrace);
                return;
            }
            40 /* '(' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kLeftParen);
                return;
            }
            41 /* ')' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kRightParen);
                return;
            }
            91 /* '[' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kLeftBracket);
                return;
            }
            93 /* ']' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kRightBracket);
                return;
            }
            59 /* ';' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kSemicolon);
                return;
            }
            44 /* ',' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kComma);
                return;
            }
            58 /* ':' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kColon);
                return;
            }
            126 /* '~' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kBitNot);
                return;
            }
            64 /* '@' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kAt);
                return;
            }
            46 /* '.' */ => {
                let mut l2: usize = 0;
                let c2 = Self::PeekAt(this, (*this).pos_.wrapping_add(1), &raw mut l2);
                if c2 >= b'0' as u32 && c2 <= b'9' as u32 {
                    Self::ScanNumber(this, c);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"...".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kEllipsis);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kPeriod);
                return;
            }
            63 /* '?' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"??=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignNullish);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"??".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kNullish);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"?.".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    let mut l2: usize = 0;
                    let c2 = Self::PeekAt(this, (*this).pos_.wrapping_add(2), &raw mut l2);
                    if !(c2 >= b'0' as u32 && c2 <= b'9' as u32) {
                        (*this).pos_ = (*this).pos_.wrapping_add(2);
                        Self::Finish(this, tok::kQuestionPeriod);
                        return;
                    }
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kQuestion);
                return;
            }
            60 /* '<' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"<<=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignShl);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"<<".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kShl);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"<=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kLessThanEq);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kLessThan);
                return;
            }
            62 /* '>' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 4), basic_string_view::<i8, char_traits_i8> { __data_: c">>>=".as_ptr(), __size_: 4, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(4);
                    Self::Finish(this, tok::kAssignShr);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c">>>".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kShr);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c">>=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignSar);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c">>".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kSar);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c">=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kGreaterThanEq);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kGreaterThan);
                return;
            }
            61 /* '=' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"===".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kStrictEq);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"==".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kEq);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"=>".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kArrow);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kAssign);
                return;
            }
            33 /* '!' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"!==".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kStrictNotEq);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"!=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kNotEq);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kNot);
                return;
            }
            43 /* '+' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"++".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kInc);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"+=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignAdd);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kAdd);
                return;
            }
            45 /* '-' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"--".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kDec);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"-=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignSub);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kSub);
                return;
            }
            42 /* '*' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"**=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignExp);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"**".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kExp);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"*=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignMul);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kMul);
                return;
            }
            47 /* '/' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"/=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignDiv);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kDiv);
                return;
            }
            37 /* '%' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"%=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignMod);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kMod);
                return;
            }
            38 /* '&' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"&&=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignAnd);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"&&".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAnd);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"&=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignBitAnd);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kBitAnd);
                return;
            }
            124 /* '|' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 3), basic_string_view::<i8, char_traits_i8> { __data_: c"||=".as_ptr(), __size_: 3, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(3);
                    Self::Finish(this, tok::kAssignOr);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"||".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kOr);
                    return;
                }
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"|=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignBitOr);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kBitOr);
                return;
            }
            94 /* '^' */ => {
                if op_eq_i8_char_traits_i8_1((*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2), basic_string_view::<i8, char_traits_i8> { __data_: c"^=".as_ptr(), __size_: 2, _of: std::marker::PhantomData }) {
                    (*this).pos_ = (*this).pos_.wrapping_add(2);
                    Self::Finish(this, tok::kAssignBitXor);
                    return;
                }
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::Finish(this, tok::kBitXor);
                return;
            }
            34 /* '"' */ | 39 /* '\'' */ => {
                Self::ScanString(this, c);
                return;
            }
            96 /* '`' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                Self::ScanTemplateSpan(this, true);
                return;
            }
            35 /* '#' */ => {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                let mut l2: usize = 0;
                let c2 = Self::Peek(this, &raw mut l2);
                if IsIdStart(c2) || c2 == 92 {
                    Self::ScanIdentifierOrKeyword(this, c2, l2, true);
                    return;
                }
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Invalid or unexpected token".as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::SetError(this, t_1.live(), (*this).token_start_);
                }
                Self::Finish(this, tok::kIllegal);
                return;
            }
            92 /* '\\' */ => {
                Self::ScanIdentifierOrKeyword(this, c, len, false);
                return;
            }
            _ => {}
        }
        if c >= b'0' as u32 && c <= b'9' as u32 {
            Self::ScanNumber(this, c);
            return;
        }
        if IsIdStart(c) {
            Self::ScanIdentifierOrKeyword(this, c, len, false);
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"Invalid or unexpected token".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::SetError(this, t_2.live(), (*this).token_start_);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(if len == 0 { 1 } else { len });
        Self::Finish(this, tok::kIllegal);
    }

    pub unsafe fn ScanUnicodeEscapeInIdentifier(this: *mut Self, code_point: *mut u32) -> bool {
        // pos_ is at the backslash.
        if (*this).pos_.wrapping_add(1) >= (*this).source_.size()
            || *(*this).source_.op_index((*this).pos_.wrapping_add(1)) as u8 != b'u'
        {
            return false;
        }
        let mut p = (*this).pos_.wrapping_add(2);
        let mut value: u32 = 0;
        if p < (*this).source_.size() && *(*this).source_.op_index(p) as u8 == b'{' {
            p = p.wrapping_add(1);
            let mut digits: i32 = 0;
            while p < (*this).source_.size() && *(*this).source_.op_index(p) as u8 != b'}' {
                let h = HexValue(*(*this).source_.op_index(p) as u8 as u32);
                if h < 0 {
                    return false;
                }
                value = value.wrapping_mul(16).wrapping_add(h as u32);
                if value > 0x10FFFF {
                    return false;
                }
                digits = digits.wrapping_add(1);
                p = p.wrapping_add(1);
            }
            if p >= (*this).source_.size() || digits == 0 {
                return false;
            }
            p = p.wrapping_add(1); // '}'
        } else {
            for _ in 0..4i32 {
                if p >= (*this).source_.size() {
                    return false;
                }
                let h = HexValue(*(*this).source_.op_index(p) as u8 as u32);
                if h < 0 {
                    return false;
                }
                value = value.wrapping_mul(16).wrapping_add(h as u32);
                p = p.wrapping_add(1);
            }
        }
        (*this).pos_ = p;
        *code_point = value;
        true
    }

    pub unsafe fn ScanIdentifierOrKeyword(this: *mut Self, first: u32, first_len: usize, is_private: bool) {
        rt::local!(name, basic_string<i8>);
        <basic_string<i8>>::ctor(name);
        let _name = rt::guard(name);
        let mut has_escape = false;
        let mut is_first = true;
        while (*this).pos_ < (*this).source_.size() {
            let mut len: usize = 0;
            let c = Self::Peek(this, &raw mut len);
            if c == 92 {
                let mut code_point: u32 = 0;
                if !Self::ScanUnicodeEscapeInIdentifier(this, &raw mut code_point)
                    || !if is_first { IsIdStart(code_point) } else { IsIdPart(code_point) }
                {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid Unicode escape sequence".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::SetError(this, t_1.live(), (*this).pos_);
                    }
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                    Self::Finish(this, tok::kIllegal);
                    return;
                }
                has_escape = true;
                AppendUtf8(name, code_point);
            } else if if is_first { IsIdStart(c) } else { IsIdPart(c) } {
                <basic_string<i8>>::append_string_view_0(
                    name,
                    (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
                );
                (*this).pos_ = (*this).pos_.wrapping_add(len);
            } else {
                break;
            }
            is_first = false;
        }
        (*this).token_.has_escape = has_escape;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.value, name);
        if is_private {
            Self::Finish(this, tok::kPrivateName);
            return;
        }
        let keyword: Tok = if has_escape {
            tok::kName
        } else {
            LookupKeyword(<basic_string<i8>>::to_string_view(&raw const (*this).token_.value))
        };
        Self::Finish(this, keyword);
    }

    pub unsafe fn ScanNumber(this: *mut Self, first: u32) {
        let start = (*this).pos_;
        rt::local!(digits, basic_string<i8>);
        <basic_string<i8>>::ctor(digits);
        let _digits = rt::guard(digits); // cleaned text for conversion
        let is_digit = Lexer_ScanNumber_Lambda_682 { _empty: 0 };
        let scan_digits = Lexer_ScanNumber_Lambda_683 { this_: this, digits };
        let check_no_trailing_id_or_digit = Lexer_ScanNumber_Lambda_710 { this_: this };
        let mut is_bigint_allowed = true;
        if first == b'0' as u32 && (*this).pos_.wrapping_add(1) < (*this).source_.size() {
            let p = *(*this).source_.op_index((*this).pos_.wrapping_add(1));
            let mut radix: i32 = 0;
            if p as u8 == b'x' || p as u8 == b'X' {
                radix = 16;
            }
            if p as u8 == b'o' || p as u8 == b'O' {
                radix = 8;
            }
            if p as u8 == b'b' || p as u8 == b'B' {
                radix = 2;
            }
            if radix != 0 {
                <basic_string<i8>>::append_string_view_0(
                    digits,
                    (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, 2),
                );
                (*this).pos_ = (*this).pos_.wrapping_add(2);
                let ok = Lexer_ScanNumber_Lambda_683::fast_call_Lambda_Lambda_bool_const_683_df896(
                    &raw const scan_digits,
                    Lexer_ScanNumber_Lambda_738 { radix },
                    true,
                );
                if !ok {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid or unexpected token".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::SetError(this, t_1.live(), start);
                    }
                    Self::Finish(this, tok::kIllegal);
                    return;
                }
                if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'n' {
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                    if !Lexer_ScanNumber_Lambda_710::call(&raw const check_no_trailing_id_or_digit) {
                        return;
                    }
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).token_.value, digits);
                    Self::Finish(this, tok::kBigInt);
                    return;
                }
                if !Lexer_ScanNumber_Lambda_710::call(&raw const check_no_trailing_id_or_digit) {
                    return;
                }
                // The const char* overload is the exported one (component builds).
                (*this).token_.number_value =
                    StringToDouble(<basic_string<i8>>::__Cr_c_str_const_e0295(digits), ALLOW_NON_DECIMAL_PREFIX, 0.0);
                Self::Finish(this, tok::kNumber);
                return;
            }
            if p as u8 == b'_' {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Numeric separator can not be used after leading 0".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::SetError(this, t_2.live(), (*this).pos_.wrapping_add(1));
                }
                Self::Finish(this, tok::kIllegal);
                return;
            }
            if Lexer_ScanNumber_Lambda_682::call(&raw const is_digit, p as u8 as u32) {
                // Legacy octal (017) or legacy decimal with leading zero (089).
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                let mut octal = true;
                rt::local!(legacy, basic_string<i8>);
                <basic_string<i8>>::ctor(legacy);
                let _legacy = rt::guard(legacy);
                while (*this).pos_ < (*this).source_.size()
                    && Lexer_ScanNumber_Lambda_682::call(
                        &raw const is_digit,
                        *(*this).source_.op_index((*this).pos_) as u8 as u32,
                    )
                {
                    if *(*this).source_.op_index((*this).pos_) >= b'8' as i8 {
                        octal = false;
                    }
                    <basic_string<i8>>::push_back(legacy, *(*this).source_.op_index((*this).pos_));
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                }
                if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'_' {
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"Numeric separator can not be used after leading 0".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::SetError(this, t_3.live(), (*this).pos_);
                    }
                    Self::Finish(this, tok::kIllegal);
                    return;
                }
                (*this).token_.legacy_octal = true;
                is_bigint_allowed = false;
                if octal {
                    if !Lexer_ScanNumber_Lambda_710::call(&raw const check_no_trailing_id_or_digit) {
                        return;
                    }
                    let mut value: f64 = 0.0;
                    for d in rt::values(
                        <basic_string<i8>>::__Cr_begin_97e26(legacy).__i_,
                        <basic_string<i8>>::end(legacy).__i_,
                    ) {
                        value = value * 8.0 + (d as i32).wrapping_sub(b'0' as i32) as f64;
                    }
                    (*this).token_.number_value = value;
                    Self::Finish(this, tok::kNumber);
                    return;
                }
                // Legacy decimal: may continue with a fraction/exponent.
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(digits, legacy);
            }
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(digits) && first != b'.' as u32 {
            Lexer_ScanNumber_Lambda_683::fast_call_Lambda_Lambda_bool_const_683_bca7e(
                &raw const scan_digits,
                is_digit,
                true,
            );
        }
        let mut integer_only = true;
        if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'.' {
            integer_only = false;
            <basic_string<i8>>::push_back(digits, b'.' as i8);
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            Lexer_ScanNumber_Lambda_683::fast_call_Lambda_Lambda_bool_const_683_bca7e(
                &raw const scan_digits,
                is_digit,
                true,
            );
        }
        if (*this).pos_ < (*this).source_.size()
            && (*(*this).source_.op_index((*this).pos_) as u8 == b'e'
                || *(*this).source_.op_index((*this).pos_) as u8 == b'E')
        {
            let save = (*this).pos_;
            rt::local!(exponent, basic_string<i8>);
            <basic_string<i8>>::ctor_0(exponent, c"e".as_ptr(), rt::zeroed!(allocator<i8>));
            let _exponent = rt::guard(exponent);
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            if (*this).pos_ < (*this).source_.size()
                && (*(*this).source_.op_index((*this).pos_) as u8 == b'+'
                    || *(*this).source_.op_index((*this).pos_) as u8 == b'-')
            {
                <basic_string<i8>>::push_back(exponent, *(*this).source_.op_index((*this).pos_));
                (*this).pos_ = (*this).pos_.wrapping_add(1);
            }
            rt::local!(saved_digits, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(saved_digits, digits);
            let _saved_digits = rt::guard(saved_digits);
            <basic_string<i8>>::clear(digits);
            if !Lexer_ScanNumber_Lambda_683::fast_call_Lambda_Lambda_bool_const_683_bca7e(
                &raw const scan_digits,
                is_digit,
                true,
            ) {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_4.p(),
                        c"Invalid or unexpected token".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::SetError(this, t_4.live(), save);
                }
                Self::Finish(this, tok::kIllegal);
                return;
            }
            <basic_string<i8>>::op_add_assign_string_ref(exponent, digits);
            {
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_5.p(), saved_digits, exponent);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(digits, t_5.live());
            }
            integer_only = false;
        }
        if integer_only
            && is_bigint_allowed
            && (*this).pos_ < (*this).source_.size()
            && *(*this).source_.op_index((*this).pos_) as u8 == b'n'
        {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            if !Lexer_ScanNumber_Lambda_710::call(&raw const check_no_trailing_id_or_digit) {
                return;
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).token_.value, digits);
            Self::Finish(this, tok::kBigInt);
            return;
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(digits)
            || op_eq_i8_char_traits_i8_allocator_i8(digits, c".".as_ptr())
        {
            {
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_6.p(),
                    c"Invalid or unexpected token".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::SetError(this, t_6.live(), start);
            }
            Self::Finish(this, tok::kIllegal);
            return;
        }
        if !Lexer_ScanNumber_Lambda_710::call(&raw const check_no_trailing_id_or_digit) {
            return;
        }
        // The const char* overload is the exported one (component builds).
        (*this).token_.number_value =
            StringToDouble(<basic_string<i8>>::__Cr_c_str_const_e0295(digits), NO_CONVERSION_FLAG, 0.0);
        Self::Finish(this, tok::kNumber);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_ScanNumber_Lambda_682 {
    pub _empty: u8,
}

impl Lexer_ScanNumber_Lambda_682 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u32) -> bool { c >= b'0' as u32 && c <= b'9' as u32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_ScanNumber_Lambda_683 {
    pub this_: *mut Lexer,
    pub digits: *mut basic_string<i8>,
}

impl Lexer_ScanNumber_Lambda_683 {
    #[inline]
    pub unsafe fn fast_call_Lambda_Lambda_bool_const_683_bca7e(
        this: *const Self,
        predicate: Lexer_ScanNumber_Lambda_682,
        allow_separator: bool,
    ) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while (*(*this).this_).pos_ < (*(*this).this_).source_.size() {
            let c = *(*(*this).this_).source_.op_index((*(*this).this_).pos_) as u8;
            if Lexer_ScanNumber_Lambda_682::call(&raw const predicate, c as u32) {
                <basic_string<i8>>::push_back((*this).digits, c as i8);
                any = true;
                last_was_separator = false;
                (*(*this).this_).pos_ = (*(*this).this_).pos_.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                (*(*this).this_).pos_ = (*(*this).this_).pos_.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            {
                rt::temp!(t_1, basic_string<i8>);
                Lexer::SetError(
                    (*this).this_,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    (*(*this).this_).pos_.wrapping_sub(1),
                );
            }
            return false;
        }
        any
    }

    #[inline]
    pub unsafe fn fast_call_Lambda_Lambda_bool_const_683_df896(
        this: *const Self,
        predicate: Lexer_ScanNumber_Lambda_738,
        allow_separator: bool,
    ) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while (*(*this).this_).pos_ < (*(*this).this_).source_.size() {
            let c = *(*(*this).this_).source_.op_index((*(*this).this_).pos_) as u8;
            if Lexer_ScanNumber_Lambda_738::call(&raw const predicate, c) {
                <basic_string<i8>>::push_back((*this).digits, c as i8);
                any = true;
                last_was_separator = false;
                (*(*this).this_).pos_ = (*(*this).this_).pos_.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                (*(*this).this_).pos_ = (*(*this).this_).pos_.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            {
                rt::temp!(t_1, basic_string<i8>);
                Lexer::SetError(
                    (*this).this_,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    (*(*this).this_).pos_.wrapping_sub(1),
                );
            }
            return false;
        }
        any
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_ScanNumber_Lambda_710 {
    pub this_: *mut Lexer,
}

impl Lexer_ScanNumber_Lambda_710 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let mut len: usize = 0;
        let next = Lexer::Peek((*this).this_, &raw mut len);
        if IsIdStart(next) || (next >= b'0' as u32 && next <= b'9' as u32) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Lexer::SetError(
                    (*this).this_,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid or unexpected token".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    (*(*this).this_).pos_,
                );
            }
            Lexer::Finish((*this).this_, tok::kIllegal);
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_ScanNumber_Lambda_738 {
    pub radix: i32,
}

impl Lexer_ScanNumber_Lambda_738 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        let h = HexValue(c as u32);
        h >= 0 && h < (*this).radix
    }
}

impl Lexer {
    /// Scans an escape sequence; pos_ is at the backslash. Appends the cooked
    /// value to `out`. In templates, invalid escapes clear *cooked_valid instead of
    /// raising an error.
    pub unsafe fn ScanEscape(
        this: *mut Self,
        out: *mut basic_string<i8>,
        mut in_template: bool,
        mut cooked_valid: *mut bool,
    ) -> bool {
        let mut escape_start = (*this).pos_;
        (*this).pos_ = (*this).pos_.wrapping_add(1); // backslash
        let mut len: usize = 0;
        let c = Self::Peek(this, &raw mut len);
        let invalid = Lexer_ScanEscape_Lambda {
            in_template: &raw mut in_template,
            cooked_valid: &raw mut cooked_valid,
            this_: this,
            escape_start: &raw mut escape_start,
        };
        if c == kEndOfInput {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Invalid or unexpected token".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::SetError(this, t_1.live(), escape_start);
            }
            return false;
        }
        (*this).pos_ = (*this).pos_.wrapping_add(len);
        match c {
            110 /* 'n' */ => {
                <basic_string<i8>>::push_back(out, b'\n' as i8);
                true
            }
            116 /* 't' */ => {
                <basic_string<i8>>::push_back(out, 9);
                true
            }
            114 /* 'r' */ => {
                <basic_string<i8>>::push_back(out, 13);
                true
            }
            98 /* 'b' */ => {
                <basic_string<i8>>::push_back(out, 8);
                true
            }
            102 /* 'f' */ => {
                <basic_string<i8>>::push_back(out, 12);
                true
            }
            118 /* 'v' */ => {
                <basic_string<i8>>::push_back(out, 11);
                true
            }
            13 /* '\r' */ => {
                // Line continuation; \r\n counts as one terminator.
                if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'\n' {
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                }
                true
            }
            10 /* '\n' */ | 8232 | 8233 => true,
            120 /* 'x' */ => {
                let h1: i32 = if (*this).pos_ < (*this).source_.size() { HexValue(*(*this).source_.op_index((*this).pos_) as u8 as u32) } else { -1 };
                let h2: i32 = if (*this).pos_.wrapping_add(1) < (*this).source_.size() { HexValue(*(*this).source_.op_index((*this).pos_.wrapping_add(1)) as u8 as u32) } else { -1 };
                if h1 < 0 || h2 < 0 {
                    return Lexer_ScanEscape_Lambda::call(&raw const invalid, c"Invalid hexadecimal escape sequence".as_ptr());
                }
                (*this).pos_ = (*this).pos_.wrapping_add(2);
                AppendUtf8(out, h1.wrapping_mul(16).wrapping_add(h2) as u32);
                true
            }
            117 /* 'u' */ => {
                let mut value: u32 = 0;
                if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'{' {
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                    let mut digits: i32 = 0;
                    while (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 != b'}' {
                        let h = HexValue(*(*this).source_.op_index((*this).pos_) as u8 as u32);
                        if h < 0 {
                            return Lexer_ScanEscape_Lambda::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        if value > 0x10FFFF {
                            return Lexer_ScanEscape_Lambda::call(&raw const invalid, c"Undefined Unicode code-point".as_ptr());
                        }
                        digits = digits.wrapping_add(1);
                        (*this).pos_ = (*this).pos_.wrapping_add(1);
                    }
                    if (*this).pos_ >= (*this).source_.size() || digits == 0 {
                        return Lexer_ScanEscape_Lambda::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                    }
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                } else {
                    for _ in 0..4i32 {
                        let h: i32 = if (*this).pos_ < (*this).source_.size() { HexValue(*(*this).source_.op_index((*this).pos_) as u8 as u32) } else { -1 };
                        if h < 0 {
                            return Lexer_ScanEscape_Lambda::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        (*this).pos_ = (*this).pos_.wrapping_add(1);
                    }
                    // Combine surrogate pairs written as two escapes.
                    if value >= 0xD800 && value <= 0xDBFF && (*this).pos_.wrapping_add(5) < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) == 92 && *(*this).source_.op_index((*this).pos_.wrapping_add(1)) as u8 == b'u' {
                        let mut low: u32 = 0;
                        let mut ok = true;
                        for i in 0..4i32 {
                            let h = HexValue(*(*this).source_.op_index((*this).pos_.wrapping_add(2).wrapping_add(i as usize)) as u8 as u32);
                            if h < 0 {
                                ok = false;
                                break;
                            }
                            low = low.wrapping_mul(16).wrapping_add(h as u32);
                        }
                        if ok && low >= 0xDC00 && low <= 0xDFFF {
                            (*this).pos_ = (*this).pos_.wrapping_add(6);
                            value = 0x10000u32.wrapping_add(value.wrapping_sub(0xD800) << 10).wrapping_add(low.wrapping_sub(0xDC00));
                        }
                    }
                }
                AppendUtf8(out, value);
                true
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                // \0 not followed by a digit is the null character; everything else is
                // a legacy octal escape (sloppy mode only, never in templates).
                let next_is_digit = (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) >= b'0' as i8 && *(*this).source_.op_index((*this).pos_) <= b'9' as i8;
                if c == b'0' as u32 && !next_is_digit {
                    <basic_string<i8>>::push_back(out, 0);
                    return true;
                }
                if in_template {
                    *cooked_valid = false;
                    return true;
                }
                (*this).token_.legacy_octal_escape = true;
                let mut value = c.wrapping_sub(b'0' as u32);
                // Up to two more octal digits (three total, max \377).
                let max_more: i32 = if c <= b'3' as u32 { 2 } else { 1 };
                for _ in 0..max_more {
                    if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) >= b'0' as i8 && *(*this).source_.op_index((*this).pos_) <= b'7' as i8 {
                        value = value.wrapping_mul(8).wrapping_add((*(*this).source_.op_index((*this).pos_) as u32).wrapping_sub(b'0' as u32));
                        (*this).pos_ = (*this).pos_.wrapping_add(1);
                    } else {
                        break;
                    }
                }
                AppendUtf8(out, value);
                true
            }
            56 /* '8' */ | 57 /* '9' */ => {
                if in_template {
                    *cooked_valid = false;
                    return true;
                }
                (*this).token_.legacy_octal_escape = true;
                <basic_string<i8>>::push_back(out, c as i8);
                true
            }
            _ => {
                AppendUtf8(out, c);
                true
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_ScanEscape_Lambda {
    pub in_template: *mut bool,
    pub cooked_valid: *mut *mut bool,
    pub this_: *mut Lexer,
    pub escape_start: *mut usize,
}

impl Lexer_ScanEscape_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, message: *const i8) -> bool {
        if *(*this).in_template {
            **(*this).cooked_valid = false;
            return true;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            Lexer::SetError(
                (*this).this_,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), message, rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                *(*this).escape_start,
            );
        }
        false
    }
}

impl Lexer {
    pub unsafe fn ScanString(this: *mut Self, quote: u32) {
        (*this).pos_ = (*this).pos_.wrapping_add(1); // opening quote
        rt::local!(value, basic_string<i8>);
        <basic_string<i8>>::ctor(value);
        let _value = rt::guard(value);
        loop {
            let mut len: usize = 0;
            let c = Self::Peek(this, &raw mut len);
            if c == kEndOfInput || c == b'\n' as u32 || c == 13 {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Invalid or unexpected token".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::SetError(this, t_1.live(), (*this).token_start_);
                }
                Self::Finish(this, tok::kIllegal);
                return;
            }
            if c == quote {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                break;
            }
            if c == 92 {
                let mut cooked_valid = true;
                if !Self::ScanEscape(this, value, false, &raw mut cooked_valid) {
                    Self::Finish(this, tok::kIllegal);
                    return;
                }
                continue;
            }
            <basic_string<i8>>::append_string_view_0(
                value,
                (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
            );
            (*this).pos_ = (*this).pos_.wrapping_add(len);
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.value, value);
        Self::Finish(this, tok::kString);
    }

    /// Scans a template span; pos_ is just after the opening '`' or the '}' that
    /// closes a substitution.
    pub unsafe fn ScanTemplateSpan(this: *mut Self, is_head: bool) {
        rt::local!(cooked, basic_string<i8>);
        <basic_string<i8>>::ctor(cooked);
        let _cooked = rt::guard(cooked);
        let mut cooked_valid = true;
        loop {
            let mut len: usize = 0;
            let c = Self::Peek(this, &raw mut len);
            if c == kEndOfInput {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Unterminated template literal".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::SetError(this, t_1.live(), (*this).token_start_);
                }
                Self::Finish(this, tok::kIllegal);
                return;
            }
            if c == b'`' as u32 {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.value, cooked);
                (*this).token_.cooked_valid = cooked_valid;
                Self::Finish(this, if is_head { tok::kNoSubstitutionTemplate } else { tok::kTemplateTail });
                return;
            }
            if c == b'$' as u32
                && (*this).pos_.wrapping_add(1) < (*this).source_.size()
                && *(*this).source_.op_index((*this).pos_.wrapping_add(1)) as u8 == b'{'
            {
                (*this).pos_ = (*this).pos_.wrapping_add(2);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.value, cooked);
                (*this).token_.cooked_valid = cooked_valid;
                Self::Finish(this, if is_head { tok::kTemplateHead } else { tok::kTemplateMiddle });
                return;
            }
            if c == 92 {
                if !Self::ScanEscape(this, cooked, true, &raw mut cooked_valid) {
                    Self::Finish(this, tok::kIllegal);
                    return;
                }
                continue;
            }
            if c == 13 {
                // Normalize CRLF / CR to LF in the cooked value.
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                if (*this).pos_ < (*this).source_.size() && *(*this).source_.op_index((*this).pos_) as u8 == b'\n' {
                    (*this).pos_ = (*this).pos_.wrapping_add(1);
                }
                <basic_string<i8>>::push_back(cooked, b'\n' as i8);
                continue;
            }
            <basic_string<i8>>::append_string_view_0(
                cooked,
                (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
            );
            (*this).pos_ = (*this).pos_.wrapping_add(len);
        }
    }

    /// Called by the parser when the current token is kRightBrace closing a
    /// template substitution.
    pub unsafe fn RescanAsTemplateContinuation(this: *mut Self) -> bool {
        if (*this).token_.type_ != tok::kRightBrace {
            return false;
        }
        (*this).pos_ = ((*this).token_.start as usize).wrapping_add(1);
        (*this).token_start_ = (*this).token_.start as usize;
        let newline_before = (*this).token_.newline_before;
        {
            rt::temp!(t_1, Token);
            Token::ctor(t_1.p());
            Token::fast_op_assign_Token_ref_ea357(&raw mut (*this).token_, t_1.live());
        }
        (*this).token_.newline_before = newline_before;
        (*this).token_.start = (*this).token_start_ as i32;
        Self::ScanTemplateSpan(this, false);
        (*this).token_.type_ != tok::kIllegal
    }

    /// Called by the parser when the current token is kDiv or kAssignDiv in a
    /// position where a regular expression literal is allowed.
    pub unsafe fn RescanAsRegExp(this: *mut Self) -> bool {
        if (*this).token_.type_ != tok::kDiv && (*this).token_.type_ != tok::kAssignDiv {
            return false;
        }
        (*this).pos_ = ((*this).token_.start as usize).wrapping_add(1);
        (*this).token_start_ = (*this).token_.start as usize;
        let newline_before = (*this).token_.newline_before;
        {
            rt::temp!(t_1, Token);
            Token::ctor(t_1.p());
            Token::fast_op_assign_Token_ref_ea357(&raw mut (*this).token_, t_1.live());
        }
        (*this).token_.newline_before = newline_before;
        (*this).token_.start = (*this).token_start_ as i32;
        rt::local!(pattern, basic_string<i8>);
        <basic_string<i8>>::ctor(pattern);
        let _pattern = rt::guard(pattern);
        let mut in_class = false;
        loop {
            let mut len: usize = 0;
            let mut c = Self::Peek(this, &raw mut len);
            if c == kEndOfInput || IsLineTerminator(c) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Invalid regular expression: missing /".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::SetError(this, t_2.live(), (*this).token_start_);
                }
                Self::Finish(this, tok::kIllegal);
                return false;
            }
            if c == 92 {
                <basic_string<i8>>::push_back(pattern, 92);
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                c = Self::Peek(this, &raw mut len);
                if c == kEndOfInput || IsLineTerminator(c) {
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"Invalid regular expression: missing /".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::SetError(this, t_3.live(), (*this).token_start_);
                    }
                    Self::Finish(this, tok::kIllegal);
                    return false;
                }
                <basic_string<i8>>::append_string_view_0(
                    pattern,
                    (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
                );
                (*this).pos_ = (*this).pos_.wrapping_add(len);
                continue;
            }
            if c == b'[' as u32 {
                in_class = true;
            } else if c == b']' as u32 {
                in_class = false;
            } else if c == b'/' as u32 && !in_class {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
                break;
            }
            <basic_string<i8>>::append_string_view_0(
                pattern,
                (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
            );
            (*this).pos_ = (*this).pos_.wrapping_add(len);
        }
        rt::local!(flags, basic_string<i8>);
        <basic_string<i8>>::ctor(flags);
        let _flags = rt::guard(flags);
        while (*this).pos_ < (*this).source_.size() {
            let mut len: usize = 0;
            let mut c = Self::Peek(this, &raw mut len);
            if !IsIdPart(c) {
                break;
            }
            <basic_string<i8>>::append_string_view_0(
                flags,
                (*this).source_.__Cr_substr_usize_usize_const_620df((*this).pos_, len),
            );
            (*this).pos_ = (*this).pos_.wrapping_add(len);
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.value, pattern);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).token_.flags, flags);
        Self::Finish(this, tok::kRegExp);
        true
    }
}

pub type Tok = u8;
pub mod tok {
    pub const kLeftBrace: u8 = 0;
    pub const kRightBrace: u8 = 1;
    pub const kLeftParen: u8 = 2;
    pub const kRightParen: u8 = 3;
    pub const kLeftBracket: u8 = 4;
    pub const kRightBracket: u8 = 5;
    pub const kPeriod: u8 = 6;
    pub const kEllipsis: u8 = 7;
    pub const kSemicolon: u8 = 8;
    pub const kComma: u8 = 9;
    pub const kLessThan: u8 = 10;
    pub const kGreaterThan: u8 = 11;
    pub const kLessThanEq: u8 = 12;
    pub const kGreaterThanEq: u8 = 13;
    pub const kEq: u8 = 14;
    pub const kNotEq: u8 = 15;
    pub const kStrictEq: u8 = 16;
    pub const kStrictNotEq: u8 = 17;
    pub const kAdd: u8 = 18;
    pub const kSub: u8 = 19;
    pub const kMul: u8 = 20;
    pub const kDiv: u8 = 21;
    pub const kMod: u8 = 22;
    pub const kExp: u8 = 23;
    pub const kInc: u8 = 24;
    pub const kDec: u8 = 25;
    pub const kShl: u8 = 26;
    pub const kSar: u8 = 27;
    pub const kShr: u8 = 28;
    pub const kBitAnd: u8 = 29;
    pub const kBitOr: u8 = 30;
    pub const kBitXor: u8 = 31;
    pub const kNot: u8 = 32;
    pub const kBitNot: u8 = 33;
    pub const kAnd: u8 = 34;
    pub const kOr: u8 = 35;
    pub const kNullish: u8 = 36;
    pub const kQuestion: u8 = 37;
    pub const kQuestionPeriod: u8 = 38;
    pub const kColon: u8 = 39;
    pub const kAssign: u8 = 40;
    pub const kAssignAdd: u8 = 41;
    pub const kAssignSub: u8 = 42;
    pub const kAssignMul: u8 = 43;
    pub const kAssignDiv: u8 = 44;
    pub const kAssignMod: u8 = 45;
    pub const kAssignExp: u8 = 46;
    pub const kAssignShl: u8 = 47;
    pub const kAssignSar: u8 = 48;
    pub const kAssignShr: u8 = 49;
    pub const kAssignBitAnd: u8 = 50;
    pub const kAssignBitOr: u8 = 51;
    pub const kAssignBitXor: u8 = 52;
    pub const kAssignAnd: u8 = 53;
    pub const kAssignOr: u8 = 54;
    pub const kAssignNullish: u8 = 55;
    pub const kArrow: u8 = 56;
    pub const kAt: u8 = 57;
    pub const kBreak: u8 = 58;
    pub const kCase: u8 = 59;
    pub const kCatch: u8 = 60;
    pub const kClass: u8 = 61;
    pub const kConst: u8 = 62;
    pub const kContinue: u8 = 63;
    pub const kDebugger: u8 = 64;
    pub const kDefault: u8 = 65;
    pub const kDelete: u8 = 66;
    pub const kDo: u8 = 67;
    pub const kElse: u8 = 68;
    pub const kEnum: u8 = 69;
    pub const kExport: u8 = 70;
    pub const kExtends: u8 = 71;
    pub const kFalse: u8 = 72;
    pub const kFinally: u8 = 73;
    pub const kFor: u8 = 74;
    pub const kFunction: u8 = 75;
    pub const kIf: u8 = 76;
    pub const kImport: u8 = 77;
    pub const kIn: u8 = 78;
    pub const kInstanceof: u8 = 79;
    pub const kNew: u8 = 80;
    pub const kNull: u8 = 81;
    pub const kReturn: u8 = 82;
    pub const kSuper: u8 = 83;
    pub const kSwitch: u8 = 84;
    pub const kThis: u8 = 85;
    pub const kThrow: u8 = 86;
    pub const kTrue: u8 = 87;
    pub const kTry: u8 = 88;
    pub const kTypeof: u8 = 89;
    pub const kVar: u8 = 90;
    pub const kVoid: u8 = 91;
    pub const kWhile: u8 = 92;
    pub const kWith: u8 = 93;
    /// Identifiers, including contextual keywords (let, yield, await, async,
    /// of, get, set, static, using, ...), and escaped reserved words.
    pub const kName: u8 = 94;
    /// #name
    pub const kPrivateName: u8 = 95;
    pub const kNumber: u8 = 96;
    pub const kBigInt: u8 = 97;
    pub const kString: u8 = 98;
    /// `...${
    pub const kTemplateHead: u8 = 99;
    /// `...`
    pub const kNoSubstitutionTemplate: u8 = 100;
    /// }...${
    pub const kTemplateMiddle: u8 = 101;
    /// }...`
    pub const kTemplateTail: u8 = 102;
    pub const kRegExp: u8 = 103;
    pub const kEOF: u8 = 104;
    pub const kIllegal: u8 = 105;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub type_: Tok,
    pub start: i32,
    pub end: i32,
    /// A line terminator precedes the token (for ASI and restricted productions).
    pub newline_before: bool,
    /// Identifier/keyword written with unicode escapes.
    pub has_escape: bool,
    /// Numeric literal with a legacy octal / leading-zero form (strict error).
    pub legacy_octal: bool,
    /// Strings/templates: contained a legacy octal escape or \8 \9.
    pub legacy_octal_escape: bool,
    /// Templates: the cooked value is invalid (only allowed in tagged templates).
    pub cooked_valid: bool,
    pub number_value: f64,
    /// Cooked value: identifier name (always set), string contents, template
    /// span contents, regexp pattern.
    pub value: basic_string<i8>,
    /// RegExp flags.
    pub flags: basic_string<i8>,
}

impl rt::Destroy for Token {
    #[inline(always)]
    unsafe fn destroy(this: *mut Token) { Token::dtor(this) }
}

impl Token {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_ = tok::kEOF;
        (*this).start = 0;
        (*this).end = 0;
        (*this).newline_before = false;
        (*this).has_escape = false;
        (*this).legacy_octal = false;
        (*this).legacy_octal_escape = false;
        (*this).cooked_valid = true;
        (*this).number_value = 0.0;
        <basic_string<i8>>::ctor(&raw mut (*this).value);
        <basic_string<i8>>::ctor(&raw mut (*this).flags);
    }

    #[inline]
    pub unsafe fn ctor_Token_ref(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).value, &raw const (*p1).value);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).flags, &raw const (*p1).flags);
    }

    #[inline]
    pub unsafe fn fast_op_assign_Token_ref_55e5a(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).value, &raw const (*p1).value);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).flags, &raw const (*p1).flags);
        this
    }

    #[inline]
    pub unsafe fn fast_op_assign_Token_ref_ea357(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).value, &raw mut (*p1).value);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).flags, &raw mut (*p1).flags);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).flags);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer {
    pub source_: basic_string_view<i8, char_traits_i8>,
    pub pos_: usize,
    pub token_start_: usize,
    pub at_line_start_: bool,
    pub token_: Token,
    pub error_: basic_string<i8>,
    pub error_pos_: i32,
}

impl Lexer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_);
        Token::dtor(&raw mut (*this).token_);
    }

    #[inline]
    pub unsafe fn current(this: *const Self) -> *const Token { &raw const (*this).token_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer_State {
    pub pos: usize,
    pub token: Token,
    pub at_line_start: bool,
}

impl rt::Destroy for Lexer_State {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lexer_State) { Lexer_State::dtor(this) }
}

impl Lexer_State {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Token::dtor(&raw mut (*this).token); }
}

impl Lexer {
    #[inline]
    pub unsafe fn Save(ret: *mut Lexer_State, this: *const Self) {
        (*ret).pos = (*this).pos_;
        Token::ctor_Token_ref(&raw mut (*ret).token, &raw const (*this).token_);
        (*ret).at_line_start = (*this).at_line_start_;
    }

    #[inline]
    pub unsafe fn Restore(this: *mut Self, state: *const Lexer_State) {
        (*this).pos_ = (*state).pos;
        Token::fast_op_assign_Token_ref_55e5a(&raw mut (*this).token_, &raw const (*state).token);
        (*this).at_line_start_ = (*state).at_line_start;
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool {
        !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).error_)
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const basic_string<i8> { &raw const (*this).error_ }

    #[inline]
    pub unsafe fn error_pos(this: *const Self) -> i32 { (*this).error_pos_ }

    #[inline]
    pub unsafe fn TokenText(this: *const Self, token: *const Token) -> basic_string_view<i8, char_traits_i8> {
        (*this).source_.__Cr_substr_usize_usize_const_620df(
            (*token).start as usize,
            (*token).end.wrapping_sub((*token).start) as usize,
        )
    }
}
