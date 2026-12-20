// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/lexer.cc, experimental/redline/fast/lexer.h

use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::src::numbers::conversions::{ConversionFlag, string_to_double};
use crate::src::strings::char_predicates::{is_identifier_part, is_identifier_start, is_white_space};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Period,
    Ellipsis,
    Semicolon,
    Comma,
    LessThan,
    GreaterThan,
    LessThanEq,
    GreaterThanEq,
    Eq,
    NotEq,
    StrictEq,
    StrictNotEq,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Exp,
    Inc,
    Dec,
    Shl,
    Sar,
    Shr,
    BitAnd,
    BitOr,
    BitXor,
    Not,
    BitNot,
    And,
    Or,
    Nullish,
    Question,
    QuestionPeriod,
    Colon,
    Assign,
    AssignAdd,
    AssignSub,
    AssignMul,
    AssignDiv,
    AssignMod,
    AssignExp,
    AssignShl,
    AssignSar,
    AssignShr,
    AssignBitAnd,
    AssignBitOr,
    AssignBitXor,
    AssignAnd,
    AssignOr,
    AssignNullish,
    Arrow,
    At,
    Break,
    Case,
    Catch,
    Class,
    Const,
    Continue,
    Debugger,
    Default,
    Delete,
    Do,
    Else,
    Enum,
    Export,
    Extends,
    False,
    Finally,
    For,
    Function,
    If,
    Import,
    In,
    Instanceof,
    New,
    Null,
    Return,
    Super,
    Switch,
    This,
    Throw,
    True,
    Try,
    Typeof,
    Var,
    Void,
    While,
    With,
    /// Identifiers, including contextual keywords (let, yield, await, async,
    /// of, get, set, static, using, ...), and escaped reserved words.
    Name,
    /// #name
    PrivateName,
    Number,
    BigInt,
    String,
    /// `...${
    TemplateHead,
    /// `...`
    NoSubstitutionTemplate,
    /// }...${
    TemplateMiddle,
    /// }...`
    TemplateTail,
    RegExp,
    EOF,
    Illegal,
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

impl Token {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).type_ = Tok::EOF;
        (*this).start = 0;
        (*this).end = 0;
        (*this).newline_before = false;
        (*this).has_escape = false;
        (*this).legacy_octal = false;
        (*this).legacy_octal_escape = false;
        (*this).cooked_valid = true;
        (*this).number_value = 0.0;
        <basic_string<i8>>::construct(&raw mut (*this).value);
        <basic_string<i8>>::construct(&raw mut (*this).flags);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::construct_copy(&raw mut (*this).value, &raw const (*p1).value);
        <basic_string<i8>>::construct_copy(&raw mut (*this).flags, &raw const (*p1).flags);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).value, &raw const (*p1).value);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).flags, &raw const (*p1).flags);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).start = (*p1).start;
        (*this).end = (*p1).end;
        (*this).newline_before = (*p1).newline_before;
        (*this).has_escape = (*p1).has_escape;
        (*this).legacy_octal = (*p1).legacy_octal;
        (*this).legacy_octal_escape = (*p1).legacy_octal_escape;
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).number_value = (*p1).number_value;
        <basic_string<i8>>::assign_move(&raw mut (*this).value, &raw mut (*p1).value);
        <basic_string<i8>>::assign_move(&raw mut (*this).flags, &raw mut (*p1).flags);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).flags);
        <basic_string<i8>>::destroy(&raw mut (*this).value);
    }
}

impl rt::Destroy for Token {
    #[inline(always)]
    unsafe fn destroy(this: *mut Token) { Token::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer {
    pub source: basic_string_view<i8, CharTraitsI8>,
    pub pos: usize,
    pub token_start: usize,
    pub at_line_start: bool,
    pub token: Token,
    pub error: basic_string<i8>,
    pub error_pos: i32,
}

impl Lexer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).error);
        Token::destroy(&raw mut (*this).token);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerState {
    pub pos: usize,
    pub token: Token,
    pub at_line_start: bool,
}

impl rt::Destroy for LexerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut LexerState) { LexerState::destroy(this) }
}

impl Lexer {
    #[inline]
    pub unsafe fn current(this: *const Self) -> *const Token { &raw const (*this).token }
}

impl LexerState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Token::destroy(&raw mut (*this).token); }
}

impl Lexer {
    #[inline]
    pub unsafe fn save(ret: *mut LexerState, this: *const Self) {
        (*ret).pos = (*this).pos;
        Token::construct_copy(&raw mut (*ret).token, &raw const (*this).token);
        (*ret).at_line_start = (*this).at_line_start;
    }

    #[inline]
    pub unsafe fn restore(this: *mut Self, state: *const LexerState) {
        (*this).pos = (*state).pos;
        Token::assign(&raw mut (*this).token, &raw const (*state).token);
        (*this).at_line_start = (*state).at_line_start;
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { !<basic_string<i8>>::empty(&raw const (*this).error) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const basic_string<i8> { &raw const (*this).error }

    #[inline]
    pub unsafe fn error_pos(this: *const Self) -> i32 { (*this).error_pos }

    #[inline]
    pub unsafe fn token_text(this: *const Self, token: *const Token) -> basic_string_view<i8, CharTraitsI8> {
        (*this).source.substr_i8((*token).start as usize, (*token).end.wrapping_sub((*token).start) as usize)
    }
}

pub const END_OF_INPUT: u32 = 0xFFFFFFFF;

pub unsafe fn is_line_terminator(c: u32) -> bool { c == b'\n' as u32 || c == 13 || c == 0x2028 || c == 0x2029 }

pub unsafe fn is_ascii_identifier_start(c: u32) -> bool {
    (c >= b'a' as u32 && c <= b'z' as u32)
        || (c >= b'A' as u32 && c <= b'Z' as u32)
        || c == b'_' as u32
        || c == b'$' as u32
}

pub unsafe fn is_ascii_identifier_part(c: u32) -> bool {
    is_ascii_identifier_start(c) || (c >= b'0' as u32 && c <= b'9' as u32)
}

pub unsafe fn is_id_start(c: u32) -> bool {
    if c < 128 {
        return is_ascii_identifier_start(c);
    }
    if c == END_OF_INPUT {
        return false;
    }
    is_identifier_start(c)
}

pub unsafe fn is_id_part(c: u32) -> bool {
    if c < 128 {
        return is_ascii_identifier_part(c);
    }
    if c == END_OF_INPUT {
        return false;
    }
    is_identifier_part(c)
}

pub unsafe fn is_js_white_space(c: u32) -> bool {
    if c == b' ' as u32 || c == 9 || c == 0x0B || c == 0x0C {
        return true;
    }
    if c < 128 || c == END_OF_INPUT {
        return false;
    }
    is_white_space(c)
}

pub unsafe fn hex_value(c: u32) -> i32 {
    if c >= b'0' as u32 && c <= b'9' as u32 {
        return (c - b'0' as u32) as i32;
    }
    if c >= b'a' as u32 && c <= b'f' as u32 {
        return (c - b'a' as u32 + 10) as i32;
    }
    if c >= b'A' as u32 && c <= b'F' as u32 {
        return (c - b'A' as u32 + 10) as i32;
    }
    -1
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeywordEntry {
    pub text: *const i8,
    pub tok: Tok,
}

pub static KEYWORDS: rt::Const<[KeywordEntry; 36]> = rt::Const::new([
    KeywordEntry { text: c"break".as_ptr(), tok: Tok::Break },
    KeywordEntry { text: c"case".as_ptr(), tok: Tok::Case },
    KeywordEntry { text: c"catch".as_ptr(), tok: Tok::Catch },
    KeywordEntry { text: c"class".as_ptr(), tok: Tok::Class },
    KeywordEntry { text: c"const".as_ptr(), tok: Tok::Const },
    KeywordEntry { text: c"continue".as_ptr(), tok: Tok::Continue },
    KeywordEntry { text: c"debugger".as_ptr(), tok: Tok::Debugger },
    KeywordEntry { text: c"default".as_ptr(), tok: Tok::Default },
    KeywordEntry { text: c"delete".as_ptr(), tok: Tok::Delete },
    KeywordEntry { text: c"do".as_ptr(), tok: Tok::Do },
    KeywordEntry { text: c"else".as_ptr(), tok: Tok::Else },
    KeywordEntry { text: c"enum".as_ptr(), tok: Tok::Enum },
    KeywordEntry { text: c"export".as_ptr(), tok: Tok::Export },
    KeywordEntry { text: c"extends".as_ptr(), tok: Tok::Extends },
    KeywordEntry { text: c"false".as_ptr(), tok: Tok::False },
    KeywordEntry { text: c"finally".as_ptr(), tok: Tok::Finally },
    KeywordEntry { text: c"for".as_ptr(), tok: Tok::For },
    KeywordEntry { text: c"function".as_ptr(), tok: Tok::Function },
    KeywordEntry { text: c"if".as_ptr(), tok: Tok::If },
    KeywordEntry { text: c"import".as_ptr(), tok: Tok::Import },
    KeywordEntry { text: c"in".as_ptr(), tok: Tok::In },
    KeywordEntry { text: c"instanceof".as_ptr(), tok: Tok::Instanceof },
    KeywordEntry { text: c"new".as_ptr(), tok: Tok::New },
    KeywordEntry { text: c"null".as_ptr(), tok: Tok::Null },
    KeywordEntry { text: c"return".as_ptr(), tok: Tok::Return },
    KeywordEntry { text: c"super".as_ptr(), tok: Tok::Super },
    KeywordEntry { text: c"switch".as_ptr(), tok: Tok::Switch },
    KeywordEntry { text: c"this".as_ptr(), tok: Tok::This },
    KeywordEntry { text: c"throw".as_ptr(), tok: Tok::Throw },
    KeywordEntry { text: c"true".as_ptr(), tok: Tok::True },
    KeywordEntry { text: c"try".as_ptr(), tok: Tok::Try },
    KeywordEntry { text: c"typeof".as_ptr(), tok: Tok::Typeof },
    KeywordEntry { text: c"var".as_ptr(), tok: Tok::Var },
    KeywordEntry { text: c"void".as_ptr(), tok: Tok::Void },
    KeywordEntry { text: c"while".as_ptr(), tok: Tok::While },
    KeywordEntry { text: c"with".as_ptr(), tok: Tok::With },
]);

pub unsafe fn lookup_keyword(text: basic_string_view<i8, CharTraitsI8>) -> Tok {
    if text.size() < 2 || text.size() > 10 {
        return Tok::Name;
    }
    for entry in rt::each_in(KEYWORDS.p()) {
        if eq(text, basic_string_view::<i8, CharTraitsI8>::from_s((*entry).text)) {
            return (*entry).tok;
        }
    }
    Tok::Name
}

pub unsafe fn tok_name(tok: Tok) -> *const i8 {
    match tok {
        Tok::LeftBrace => c"{".as_ptr(),
        Tok::RightBrace => c"}".as_ptr(),
        Tok::LeftParen => c"(".as_ptr(),
        Tok::RightParen => c")".as_ptr(),
        Tok::LeftBracket => c"[".as_ptr(),
        Tok::RightBracket => c"]".as_ptr(),
        Tok::Period => c".".as_ptr(),
        Tok::Ellipsis => c"...".as_ptr(),
        Tok::Semicolon => c";".as_ptr(),
        Tok::Comma => c",".as_ptr(),
        Tok::LessThan => c"<".as_ptr(),
        Tok::GreaterThan => c">".as_ptr(),
        Tok::LessThanEq => c"<=".as_ptr(),
        Tok::GreaterThanEq => c">=".as_ptr(),
        Tok::Eq => c"==".as_ptr(),
        Tok::NotEq => c"!=".as_ptr(),
        Tok::StrictEq => c"===".as_ptr(),
        Tok::StrictNotEq => c"!==".as_ptr(),
        Tok::Add => c"+".as_ptr(),
        Tok::Sub => c"-".as_ptr(),
        Tok::Mul => c"*".as_ptr(),
        Tok::Div => c"/".as_ptr(),
        Tok::Mod => c"%".as_ptr(),
        Tok::Exp => c"**".as_ptr(),
        Tok::Inc => c"++".as_ptr(),
        Tok::Dec => c"--".as_ptr(),
        Tok::Shl => c"<<".as_ptr(),
        Tok::Sar => c">>".as_ptr(),
        Tok::Shr => c">>>".as_ptr(),
        Tok::BitAnd => c"&".as_ptr(),
        Tok::BitOr => c"|".as_ptr(),
        Tok::BitXor => c"^".as_ptr(),
        Tok::Not => c"!".as_ptr(),
        Tok::BitNot => c"~".as_ptr(),
        Tok::And => c"&&".as_ptr(),
        Tok::Or => c"||".as_ptr(),
        Tok::Nullish => c"??".as_ptr(),
        Tok::Question => c"?".as_ptr(),
        Tok::QuestionPeriod => c"?.".as_ptr(),
        Tok::Colon => c":".as_ptr(),
        Tok::Assign => c"=".as_ptr(),
        Tok::AssignAdd => c"+=".as_ptr(),
        Tok::AssignSub => c"-=".as_ptr(),
        Tok::AssignMul => c"*=".as_ptr(),
        Tok::AssignDiv => c"/=".as_ptr(),
        Tok::AssignMod => c"%=".as_ptr(),
        Tok::AssignExp => c"**=".as_ptr(),
        Tok::AssignShl => c"<<=".as_ptr(),
        Tok::AssignSar => c">>=".as_ptr(),
        Tok::AssignShr => c">>>=".as_ptr(),
        Tok::AssignBitAnd => c"&=".as_ptr(),
        Tok::AssignBitOr => c"|=".as_ptr(),
        Tok::AssignBitXor => c"^=".as_ptr(),
        Tok::AssignAnd => c"&&=".as_ptr(),
        Tok::AssignOr => c"||=".as_ptr(),
        Tok::AssignNullish => c"??=".as_ptr(),
        Tok::Arrow => c"=>".as_ptr(),
        Tok::At => c"@".as_ptr(),
        Tok::Break => c"break".as_ptr(),
        Tok::Case => c"case".as_ptr(),
        Tok::Catch => c"catch".as_ptr(),
        Tok::Class => c"class".as_ptr(),
        Tok::Const => c"const".as_ptr(),
        Tok::Continue => c"continue".as_ptr(),
        Tok::Debugger => c"debugger".as_ptr(),
        Tok::Default => c"default".as_ptr(),
        Tok::Delete => c"delete".as_ptr(),
        Tok::Do => c"do".as_ptr(),
        Tok::Else => c"else".as_ptr(),
        Tok::Enum => c"enum".as_ptr(),
        Tok::Export => c"export".as_ptr(),
        Tok::Extends => c"extends".as_ptr(),
        Tok::False => c"false".as_ptr(),
        Tok::Finally => c"finally".as_ptr(),
        Tok::For => c"for".as_ptr(),
        Tok::Function => c"function".as_ptr(),
        Tok::If => c"if".as_ptr(),
        Tok::Import => c"import".as_ptr(),
        Tok::In => c"in".as_ptr(),
        Tok::Instanceof => c"instanceof".as_ptr(),
        Tok::New => c"new".as_ptr(),
        Tok::Null => c"null".as_ptr(),
        Tok::Return => c"return".as_ptr(),
        Tok::Super => c"super".as_ptr(),
        Tok::Switch => c"switch".as_ptr(),
        Tok::This => c"this".as_ptr(),
        Tok::Throw => c"throw".as_ptr(),
        Tok::True => c"true".as_ptr(),
        Tok::Try => c"try".as_ptr(),
        Tok::Typeof => c"typeof".as_ptr(),
        Tok::Var => c"var".as_ptr(),
        Tok::Void => c"void".as_ptr(),
        Tok::While => c"while".as_ptr(),
        Tok::With => c"with".as_ptr(),
        Tok::Name => c"identifier".as_ptr(),
        Tok::PrivateName => c"private name".as_ptr(),
        Tok::Number => c"number".as_ptr(),
        Tok::BigInt => c"bigint".as_ptr(),
        Tok::String => c"string".as_ptr(),
        Tok::TemplateHead | Tok::NoSubstitutionTemplate | Tok::TemplateMiddle | Tok::TemplateTail => {
            c"template".as_ptr()
        }
        Tok::RegExp => c"regexp".as_ptr(),
        Tok::EOF => c"end of input".as_ptr(),
        Tok::Illegal => c"illegal token".as_ptr(),
    }
}

pub unsafe fn is_keyword(tok: Tok) -> bool { tok as u8 >= Tok::Break as u8 && tok as u8 <= Tok::With as u8 }

pub unsafe fn is_assignment_operator(tok: Tok) -> bool {
    tok as u8 >= Tok::Assign as u8 && tok as u8 <= Tok::AssignNullish as u8
}

/// UTF-8 helpers shared with the printer.
pub unsafe fn append_utf8(out: *mut basic_string<i8>, c: u32) {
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
pub unsafe fn decode_utf8(text: basic_string_view<i8, CharTraitsI8>, pos: usize, length: *mut usize) -> u32 {
    if pos >= text.size() {
        *length = 0;
        return END_OF_INPUT;
    }
    let b0 = *text.index(pos) as u8;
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
        let b = *text.index(pos.wrapping_add(i as usize)) as u8;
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
    pub unsafe fn construct(this: *mut Self, source: basic_string_view<i8, CharTraitsI8>) {
        (*this).source = source;
        (*this).pos = 0;
        (*this).token_start = 0;
        (*this).at_line_start = true;
        Token::construct(&raw mut (*this).token);
        <basic_string<i8>>::construct(&raw mut (*this).error);
        (*this).error_pos = -1;
        // Skip a UTF-8 BOM.
        if (*this).source.size() >= 3
            && *(*this).source.index(0) as u8 == 0xEF
            && *(*this).source.index(1) as u8 == 0xBB
            && *(*this).source.index(2) as u8 == 0xBF
        {
            (*this).pos = 3;
        }
        // Hashbang comment.
        if eq(
            (*this).source.substr_i8((*this).pos, 2),
            basic_string_view::<i8, CharTraitsI8> { __data: c"#!".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ) {
            let mut len: usize = 0;
            while (*this).pos < (*this).source.size() {
                let c = Self::peek(this, &raw mut len);
                if is_line_terminator(c) {
                    break;
                }
                (*this).pos = (*this).pos.wrapping_add(len);
            }
        }
    }

    /// Returns the code point at pos and its length in bytes (0 at EOF).
    pub unsafe fn peek(this: *const Self, length: *mut usize) -> u32 {
        decode_utf8((*this).source, (*this).pos, length)
    }

    pub unsafe fn peek_at(this: *const Self, pos: usize, length: *mut usize) -> u32 {
        decode_utf8((*this).source, pos, length)
    }

    pub unsafe fn set_error(this: *mut Self, message: *const basic_string<i8>, pos: usize) {
        if <basic_string<i8>>::empty(&raw const (*this).error) {
            <basic_string<i8>>::assign_str_str_2(&raw mut (*this).error, message);
            (*this).error_pos = pos as i32;
        }
    }

    pub unsafe fn skip_whitespace_and_comments(this: *mut Self, newline_seen: *mut bool) {
        let mut len: usize = 0;
        while (*this).pos < (*this).source.size() {
            let mut c = Self::peek(this, &raw mut len);
            if is_line_terminator(c) {
                *newline_seen = true;
                (*this).at_line_start = true;
                (*this).pos = (*this).pos.wrapping_add(len);
                continue;
            }
            if is_js_white_space(c) || c == 0xA0 || c == 0xFEFF {
                (*this).pos = (*this).pos.wrapping_add(len);
                continue;
            }
            if c == b'/' as u32 {
                let mut len2: usize = 0;
                let c2 = Self::peek_at(this, (*this).pos.wrapping_add(1), &raw mut len2);
                if c2 == b'/' as u32 {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    while (*this).pos < (*this).source.size() {
                        c = Self::peek(this, &raw mut len);
                        if is_line_terminator(c) {
                            break;
                        }
                        (*this).pos = (*this).pos.wrapping_add(len);
                    }
                    continue;
                }
                if c2 == b'*' as u32 {
                    let comment_start = (*this).pos;
                    (*this).pos = (*this).pos.wrapping_add(2);
                    let mut closed = false;
                    while (*this).pos < (*this).source.size() {
                        c = Self::peek(this, &raw mut len);
                        if c == b'*' as u32
                            && (*this).pos.wrapping_add(1) < (*this).source.size()
                            && *(*this).source.index((*this).pos.wrapping_add(1)) as u8 == b'/'
                        {
                            (*this).pos = (*this).pos.wrapping_add(2);
                            closed = true;
                            break;
                        }
                        if is_line_terminator(c) {
                            *newline_seen = true;
                            (*this).at_line_start = true;
                        }
                        (*this).pos = (*this).pos.wrapping_add(len);
                    }
                    if !closed {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Unterminated comment".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::set_error(this, t.live(), comment_start);
                        }
                    }
                    continue;
                }
                return;
            }
            // Annex B HTML-like comments (script goal only).
            if c == b'<' as u32
                && eq(
                    (*this).source.substr_i8((*this).pos, 4),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<!--".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                (*this).pos = (*this).pos.wrapping_add(4);
                while (*this).pos < (*this).source.size() {
                    c = Self::peek(this, &raw mut len);
                    if is_line_terminator(c) {
                        break;
                    }
                    (*this).pos = (*this).pos.wrapping_add(len);
                }
                continue;
            }
            if c == b'-' as u32
                && (*this).at_line_start
                && eq(
                    (*this).source.substr_i8((*this).pos, 3),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"-->".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                (*this).pos = (*this).pos.wrapping_add(3);
                while (*this).pos < (*this).source.size() {
                    c = Self::peek(this, &raw mut len);
                    if is_line_terminator(c) {
                        break;
                    }
                    (*this).pos = (*this).pos.wrapping_add(len);
                }
                continue;
            }
            return;
        }
    }

    /// Scans the next token; '/' and '/=' are returned as division operators.
    pub unsafe fn next(this: *mut Self) -> *const Token {
        let mut newline_seen = false;
        Self::skip_whitespace_and_comments(this, &raw mut newline_seen);
        {
            rt::temp!(t, Token);
            Token::construct(t.p());
            Token::assign_move(&raw mut (*this).token, t.live());
        }
        (*this).token.newline_before = newline_seen;
        (*this).token_start = (*this).pos;
        (*this).token.start = (*this).pos as i32;
        if (*this).pos >= (*this).source.size() {
            (*this).token.type_ = Tok::EOF;
            (*this).token.end = (*this).token.start;
            return &raw const (*this).token;
        }
        Self::scan_token(this);
        (*this).at_line_start = false;
        &raw const (*this).token
    }

    pub unsafe fn finish(this: *mut Self, type_: Tok) {
        (*this).token.type_ = type_;
        (*this).token.end = (*this).pos as i32;
    }

    pub unsafe fn scan_token(this: *mut Self) {
        let mut len: usize = 0;
        let c = Self::peek(this, &raw mut len);
        match c {
            123 /* '{' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::LeftBrace);
                return;
            }
            125 /* '}' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::RightBrace);
                return;
            }
            40 /* '(' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::LeftParen);
                return;
            }
            41 /* ')' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::RightParen);
                return;
            }
            91 /* '[' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::LeftBracket);
                return;
            }
            93 /* ']' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::RightBracket);
                return;
            }
            59 /* ';' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Semicolon);
                return;
            }
            44 /* ',' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Comma);
                return;
            }
            58 /* ':' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Colon);
                return;
            }
            126 /* '~' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::BitNot);
                return;
            }
            64 /* '@' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::At);
                return;
            }
            46 /* '.' */ => {
                let mut l2: usize = 0;
                let c2 = Self::peek_at(this, (*this).pos.wrapping_add(1), &raw mut l2);
                if c2 >= b'0' as u32 && c2 <= b'9' as u32 {
                    Self::scan_number(this, c);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"...".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::Ellipsis);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Period);
                return;
            }
            63 /* '?' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"??=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignNullish);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"??".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Nullish);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"?.".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    let mut l2: usize = 0;
                    let c2 = Self::peek_at(this, (*this).pos.wrapping_add(2), &raw mut l2);
                    if !(c2 >= b'0' as u32 && c2 <= b'9' as u32) {
                        (*this).pos = (*this).pos.wrapping_add(2);
                        Self::finish(this, Tok::QuestionPeriod);
                        return;
                    }
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Question);
                return;
            }
            60 /* '<' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"<<=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignShl);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"<<".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Shl);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"<=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::LessThanEq);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::LessThan);
                return;
            }
            62 /* '>' */ => {
                if eq((*this).source.substr_i8((*this).pos, 4), basic_string_view::<i8, CharTraitsI8> { __data: c">>>=".as_ptr(), __size: 4, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(4);
                    Self::finish(this, Tok::AssignShr);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c">>>".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::Shr);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c">>=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignSar);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c">>".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Sar);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c">=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::GreaterThanEq);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::GreaterThan);
                return;
            }
            61 /* '=' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"===".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::StrictEq);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"==".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Eq);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"=>".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Arrow);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Assign);
                return;
            }
            33 /* '!' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"!==".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::StrictNotEq);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"!=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::NotEq);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Not);
                return;
            }
            43 /* '+' */ => {
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"++".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Inc);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"+=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignAdd);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Add);
                return;
            }
            45 /* '-' */ => {
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"--".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Dec);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"-=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignSub);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Sub);
                return;
            }
            42 /* '*' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"**=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignExp);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"**".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Exp);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"*=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignMul);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Mul);
                return;
            }
            47 /* '/' */ => {
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"/=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignDiv);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Div);
                return;
            }
            37 /* '%' */ => {
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"%=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignMod);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::Mod);
                return;
            }
            38 /* '&' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"&&=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignAnd);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"&&".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::And);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"&=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignBitAnd);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::BitAnd);
                return;
            }
            124 /* '|' */ => {
                if eq((*this).source.substr_i8((*this).pos, 3), basic_string_view::<i8, CharTraitsI8> { __data: c"||=".as_ptr(), __size: 3, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(3);
                    Self::finish(this, Tok::AssignOr);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"||".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::Or);
                    return;
                }
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"|=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignBitOr);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::BitOr);
                return;
            }
            94 /* '^' */ => {
                if eq((*this).source.substr_i8((*this).pos, 2), basic_string_view::<i8, CharTraitsI8> { __data: c"^=".as_ptr(), __size: 2, _of: std::marker::PhantomData }) {
                    (*this).pos = (*this).pos.wrapping_add(2);
                    Self::finish(this, Tok::AssignBitXor);
                    return;
                }
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::finish(this, Tok::BitXor);
                return;
            }
            34 /* '"' */ | 39 /* '\'' */ => {
                Self::scan_string(this, c);
                return;
            }
            96 /* '`' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                Self::scan_template_span(this, true);
                return;
            }
            35 /* '#' */ => {
                (*this).pos = (*this).pos.wrapping_add(1);
                let mut l2: usize = 0;
                let c2 = Self::peek(this, &raw mut l2);
                if is_id_start(c2) || c2 == 92 {
                    Self::scan_identifier_or_keyword(this, c2, l2, true);
                    return;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), c"Invalid or unexpected token".as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::set_error(this, t.live(), (*this).token_start);
                }
                Self::finish(this, Tok::Illegal);
                return;
            }
            92 /* '\\' */ => {
                Self::scan_identifier_or_keyword(this, c, len, false);
                return;
            }
            _ => {}
        }
        if c >= b'0' as u32 && c <= b'9' as u32 {
            Self::scan_number(this, c);
            return;
        }
        if is_id_start(c) {
            Self::scan_identifier_or_keyword(this, c, len, false);
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Invalid or unexpected token".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::set_error(this, t.live(), (*this).token_start);
        }
        (*this).pos = (*this).pos.wrapping_add(if len == 0 { 1 } else { len });
        Self::finish(this, Tok::Illegal);
    }

    pub unsafe fn scan_unicode_escape_in_identifier(this: *mut Self, code_point: *mut u32) -> bool {
        // pos is at the backslash.
        if (*this).pos.wrapping_add(1) >= (*this).source.size()
            || *(*this).source.index((*this).pos.wrapping_add(1)) as u8 != b'u'
        {
            return false;
        }
        let mut p = (*this).pos.wrapping_add(2);
        let mut value: u32 = 0;
        if p < (*this).source.size() && *(*this).source.index(p) as u8 == b'{' {
            p += 1;
            let mut digits: i32 = 0;
            while p < (*this).source.size() && *(*this).source.index(p) as u8 != b'}' {
                let h = hex_value(*(*this).source.index(p) as u8 as u32);
                if h < 0 {
                    return false;
                }
                value = value.wrapping_mul(16).wrapping_add(h as u32);
                if value > 0x10FFFF {
                    return false;
                }
                digits = digits.wrapping_add(1);
                p += 1;
            }
            if p >= (*this).source.size() || digits == 0 {
                return false;
            }
            p += 1; // '}'
        } else {
            for _ in 0..4i32 {
                if p >= (*this).source.size() {
                    return false;
                }
                let h = hex_value(*(*this).source.index(p) as u8 as u32);
                if h < 0 {
                    return false;
                }
                value = value.wrapping_mul(16).wrapping_add(h as u32);
                p += 1;
            }
        }
        (*this).pos = p;
        *code_point = value;
        true
    }

    pub unsafe fn scan_identifier_or_keyword(this: *mut Self, first: u32, first_len: usize, is_private: bool) {
        rt::object!(basic_string<i8>, name = <basic_string<i8>>::construct());
        let mut has_escape = false;
        let mut is_first = true;
        while (*this).pos < (*this).source.size() {
            let mut len: usize = 0;
            let c = Self::peek(this, &raw mut len);
            if c == 92 {
                let mut code_point: u32 = 0;
                if !Self::scan_unicode_escape_in_identifier(this, &raw mut code_point)
                    || !if is_first { is_id_start(code_point) } else { is_id_part(code_point) }
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid Unicode escape sequence".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::set_error(this, t.live(), (*this).pos);
                    }
                    (*this).pos = (*this).pos.wrapping_add(1);
                    Self::finish(this, Tok::Illegal);
                    return;
                }
                has_escape = true;
                append_utf8(name, code_point);
            } else if if is_first { is_id_start(c) } else { is_id_part(c) } {
                <basic_string<i8>>::append_string_view(name, (*this).source.substr_i8((*this).pos, len));
                (*this).pos = (*this).pos.wrapping_add(len);
            } else {
                break;
            }
            is_first = false;
        }
        (*this).token.has_escape = has_escape;
        <basic_string<i8>>::assign_move(&raw mut (*this).token.value, name);
        if is_private {
            Self::finish(this, Tok::PrivateName);
            return;
        }
        let keyword: Tok = if has_escape {
            Tok::Name
        } else {
            lookup_keyword(<basic_string<i8>>::to_string_view(&raw const (*this).token.value))
        };
        Self::finish(this, keyword);
    }

    pub unsafe fn scan_number(this: *mut Self, first: u32) {
        let start = (*this).pos;
        rt::object!(basic_string<i8>, digits = <basic_string<i8>>::construct()); // cleaned text for conversion
        let is_digit = LexerScanNumberClosure { _empty: 0 };
        let scan_digits = LexerScanNumberClosure_3 { this_: this, digits };
        let check_no_trailing_id_or_digit = LexerScanNumberClosure_4 { this_: this };
        let mut is_bigint_allowed = true;
        if first == b'0' as u32 && (*this).pos.wrapping_add(1) < (*this).source.size() {
            let p = *(*this).source.index((*this).pos.wrapping_add(1));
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
                <basic_string<i8>>::append_string_view(digits, (*this).source.substr_i8((*this).pos, 2));
                (*this).pos = (*this).pos.wrapping_add(2);
                let ok =
                    LexerScanNumberClosure_3::call_2(&raw const scan_digits, LexerScanNumberClosure_2 { radix }, true);
                if !ok {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid or unexpected token".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::set_error(this, t.live(), start);
                    }
                    Self::finish(this, Tok::Illegal);
                    return;
                }
                if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'n' {
                    (*this).pos = (*this).pos.wrapping_add(1);
                    if !LexerScanNumberClosure_4::call(&raw const check_no_trailing_id_or_digit) {
                        return;
                    }
                    <basic_string<i8>>::assign_str_str_2(&raw mut (*this).token.value, digits);
                    Self::finish(this, Tok::BigInt);
                    return;
                }
                if !LexerScanNumberClosure_4::call(&raw const check_no_trailing_id_or_digit) {
                    return;
                }
                // The const char* overload is the exported one (component builds).
                (*this).token.number_value =
                    string_to_double(<basic_string<i8>>::c_str(digits), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0);
                Self::finish(this, Tok::Number);
                return;
            }
            if p as u8 == b'_' {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Numeric separator can not be used after leading 0".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::set_error(this, t.live(), (*this).pos.wrapping_add(1));
                }
                Self::finish(this, Tok::Illegal);
                return;
            }
            if LexerScanNumberClosure::call(&raw const is_digit, p as u8 as u32) {
                // Legacy octal (017) or legacy decimal with leading zero (089).
                (*this).pos = (*this).pos.wrapping_add(1);
                let mut octal = true;
                rt::object!(basic_string<i8>, legacy = <basic_string<i8>>::construct());
                while (*this).pos < (*this).source.size()
                    && LexerScanNumberClosure::call(
                        &raw const is_digit,
                        *(*this).source.index((*this).pos) as u8 as u32,
                    )
                {
                    if *(*this).source.index((*this).pos) >= b'8' as i8 {
                        octal = false;
                    }
                    <basic_string<i8>>::push_back(legacy, *(*this).source.index((*this).pos));
                    (*this).pos = (*this).pos.wrapping_add(1);
                }
                if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'_' {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Numeric separator can not be used after leading 0".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::set_error(this, t.live(), (*this).pos);
                    }
                    Self::finish(this, Tok::Illegal);
                    return;
                }
                (*this).token.legacy_octal = true;
                is_bigint_allowed = false;
                if octal {
                    if !LexerScanNumberClosure_4::call(&raw const check_no_trailing_id_or_digit) {
                        return;
                    }
                    let mut value: f64 = 0.0;
                    for d in rt::values(<basic_string<i8>>::begin(legacy).__i, <basic_string<i8>>::end(legacy).__i) {
                        value = value * 8.0 + (d as i32 - b'0' as i32) as f64;
                    }
                    (*this).token.number_value = value;
                    Self::finish(this, Tok::Number);
                    return;
                }
                // Legacy decimal: may continue with a fraction/exponent.
                <basic_string<i8>>::assign_str_str_2(digits, legacy);
            }
        }
        if <basic_string<i8>>::empty(digits) && first != b'.' as u32 {
            LexerScanNumberClosure_3::call(&raw const scan_digits, is_digit, true);
        }
        let mut integer_only = true;
        if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'.' {
            integer_only = false;
            <basic_string<i8>>::push_back(digits, b'.' as i8);
            (*this).pos = (*this).pos.wrapping_add(1);
            LexerScanNumberClosure_3::call(&raw const scan_digits, is_digit, true);
        }
        if (*this).pos < (*this).source.size()
            && (*(*this).source.index((*this).pos) as u8 == b'e' || *(*this).source.index((*this).pos) as u8 == b'E')
        {
            let save = (*this).pos;
            rt::object!(
                basic_string<i8>,
                exponent = <basic_string<i8>>::construct_with_s(c"e".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            (*this).pos = (*this).pos.wrapping_add(1);
            if (*this).pos < (*this).source.size()
                && (*(*this).source.index((*this).pos) as u8 == b'+'
                    || *(*this).source.index((*this).pos) as u8 == b'-')
            {
                <basic_string<i8>>::push_back(exponent, *(*this).source.index((*this).pos));
                (*this).pos = (*this).pos.wrapping_add(1);
            }
            rt::object!(basic_string<i8>, saved_digits = <basic_string<i8>>::construct_copy(digits));
            <basic_string<i8>>::clear(digits);
            if !LexerScanNumberClosure_3::call(&raw const scan_digits, is_digit, true) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Invalid or unexpected token".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::set_error(this, t.live(), save);
                }
                Self::finish(this, Tok::Illegal);
                return;
            }
            <basic_string<i8>>::add_assign(exponent, digits);
            {
                rt::temp!(t, basic_string<i8>);
                add(t.p(), saved_digits, exponent);
                <basic_string<i8>>::assign_move(digits, t.live());
            }
            integer_only = false;
        }
        if integer_only
            && is_bigint_allowed
            && (*this).pos < (*this).source.size()
            && *(*this).source.index((*this).pos) as u8 == b'n'
        {
            (*this).pos = (*this).pos.wrapping_add(1);
            if !LexerScanNumberClosure_4::call(&raw const check_no_trailing_id_or_digit) {
                return;
            }
            <basic_string<i8>>::assign_str_str_2(&raw mut (*this).token.value, digits);
            Self::finish(this, Tok::BigInt);
            return;
        }
        if <basic_string<i8>>::empty(digits) || eq_str(digits, c".".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid or unexpected token".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::set_error(this, t.live(), start);
            }
            Self::finish(this, Tok::Illegal);
            return;
        }
        if !LexerScanNumberClosure_4::call(&raw const check_no_trailing_id_or_digit) {
            return;
        }
        // The const char* overload is the exported one (component builds).
        (*this).token.number_value =
            string_to_double(<basic_string<i8>>::c_str(digits), ConversionFlag::NO_CONVERSION_FLAG, 0.0);
        Self::finish(this, Tok::Number);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerScanNumberClosure {
    pub _empty: u8,
}

impl LexerScanNumberClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u32) -> bool { c >= b'0' as u32 && c <= b'9' as u32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerScanNumberClosure_3 {
    pub this_: *mut Lexer,
    pub digits: *mut basic_string<i8>,
}

impl LexerScanNumberClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, predicate: LexerScanNumberClosure, allow_separator: bool) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while (*(*this).this_).pos < (*(*this).this_).source.size() {
            let c = *(*(*this).this_).source.index((*(*this).this_).pos) as u8;
            if LexerScanNumberClosure::call(&raw const predicate, c as u32) {
                <basic_string<i8>>::push_back((*this).digits, c as i8);
                any = true;
                last_was_separator = false;
                (*(*this).this_).pos = (*(*this).this_).pos.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                (*(*this).this_).pos = (*(*this).this_).pos.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            {
                rt::temp!(t, basic_string<i8>);
                Lexer::set_error(
                    (*this).this_,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    (*(*this).this_).pos.wrapping_sub(1),
                );
            }
            return false;
        }
        any
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, predicate: LexerScanNumberClosure_2, allow_separator: bool) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while (*(*this).this_).pos < (*(*this).this_).source.size() {
            let c = *(*(*this).this_).source.index((*(*this).this_).pos) as u8;
            if LexerScanNumberClosure_2::call(&raw const predicate, c) {
                <basic_string<i8>>::push_back((*this).digits, c as i8);
                any = true;
                last_was_separator = false;
                (*(*this).this_).pos = (*(*this).this_).pos.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                (*(*this).this_).pos = (*(*this).this_).pos.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            {
                rt::temp!(t, basic_string<i8>);
                Lexer::set_error(
                    (*this).this_,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    (*(*this).this_).pos.wrapping_sub(1),
                );
            }
            return false;
        }
        any
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerScanNumberClosure_4 {
    pub this_: *mut Lexer,
}

impl LexerScanNumberClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let mut len: usize = 0;
        let next = Lexer::peek((*this).this_, &raw mut len);
        if is_id_start(next) || (next >= b'0' as u32 && next <= b'9' as u32) {
            {
                rt::temp!(t, basic_string<i8>);
                Lexer::set_error(
                    (*this).this_,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid or unexpected token".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    (*(*this).this_).pos,
                );
            }
            Lexer::finish((*this).this_, Tok::Illegal);
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerScanNumberClosure_2 {
    pub radix: i32,
}

impl LexerScanNumberClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        let h = hex_value(c as u32);
        h >= 0 && h < (*this).radix
    }
}

impl Lexer {
    /// Scans an escape sequence; pos is at the backslash. Appends the cooked
    /// value to `out`. In templates, invalid escapes clear *cooked_valid instead of
    /// raising an error.
    pub unsafe fn scan_escape(
        this: *mut Self,
        out: *mut basic_string<i8>,
        mut in_template: bool,
        mut cooked_valid: *mut bool,
    ) -> bool {
        let mut escape_start = (*this).pos;
        (*this).pos = (*this).pos.wrapping_add(1); // backslash
        let mut len: usize = 0;
        let c = Self::peek(this, &raw mut len);
        let invalid = ScanEscapeClosure {
            in_template: &raw mut in_template,
            cooked_valid: &raw mut cooked_valid,
            this_: this,
            escape_start: &raw mut escape_start,
        };
        if c == END_OF_INPUT {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid or unexpected token".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::set_error(this, t.live(), escape_start);
            }
            return false;
        }
        (*this).pos = (*this).pos.wrapping_add(len);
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
                if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'\n' {
                    (*this).pos = (*this).pos.wrapping_add(1);
                }
                true
            }
            10 /* '\n' */ | 8232 | 8233 => true,
            120 /* 'x' */ => {
                let h1: i32 = if (*this).pos < (*this).source.size() { hex_value(*(*this).source.index((*this).pos) as u8 as u32) } else { -1 };
                let h2: i32 = if (*this).pos.wrapping_add(1) < (*this).source.size() { hex_value(*(*this).source.index((*this).pos.wrapping_add(1)) as u8 as u32) } else { -1 };
                if h1 < 0 || h2 < 0 {
                    return ScanEscapeClosure::call(&raw const invalid, c"Invalid hexadecimal escape sequence".as_ptr());
                }
                (*this).pos = (*this).pos.wrapping_add(2);
                append_utf8(out, h1.wrapping_mul(16).wrapping_add(h2) as u32);
                true
            }
            117 /* 'u' */ => {
                let mut value: u32 = 0;
                if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'{' {
                    (*this).pos = (*this).pos.wrapping_add(1);
                    let mut digits: i32 = 0;
                    while (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 != b'}' {
                        let h = hex_value(*(*this).source.index((*this).pos) as u8 as u32);
                        if h < 0 {
                            return ScanEscapeClosure::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        if value > 0x10FFFF {
                            return ScanEscapeClosure::call(&raw const invalid, c"Undefined Unicode code-point".as_ptr());
                        }
                        digits = digits.wrapping_add(1);
                        (*this).pos = (*this).pos.wrapping_add(1);
                    }
                    if (*this).pos >= (*this).source.size() || digits == 0 {
                        return ScanEscapeClosure::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                    }
                    (*this).pos = (*this).pos.wrapping_add(1);
                } else {
                    for _ in 0..4i32 {
                        let h: i32 = if (*this).pos < (*this).source.size() { hex_value(*(*this).source.index((*this).pos) as u8 as u32) } else { -1 };
                        if h < 0 {
                            return ScanEscapeClosure::call(&raw const invalid, c"Invalid Unicode escape sequence".as_ptr());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        (*this).pos = (*this).pos.wrapping_add(1);
                    }
                    // Combine surrogate pairs written as two escapes.
                    if value >= 0xD800 && value <= 0xDBFF && (*this).pos.wrapping_add(5) < (*this).source.size() && *(*this).source.index((*this).pos) == 92 && *(*this).source.index((*this).pos.wrapping_add(1)) as u8 == b'u' {
                        let mut low: u32 = 0;
                        let mut ok = true;
                        for i in 0..4i32 {
                            let h = hex_value(*(*this).source.index((*this).pos.wrapping_add(2).wrapping_add(i as usize)) as u8 as u32);
                            if h < 0 {
                                ok = false;
                                break;
                            }
                            low = low.wrapping_mul(16).wrapping_add(h as u32);
                        }
                        if ok && low >= 0xDC00 && low <= 0xDFFF {
                            (*this).pos = (*this).pos.wrapping_add(6);
                            value = 0x10000u32.wrapping_add(value.wrapping_sub(0xD800) << 10).wrapping_add(low - 0xDC00);
                        }
                    }
                }
                append_utf8(out, value);
                true
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ => {
                // \0 not followed by a digit is the null character; everything else is
                // a legacy octal escape (sloppy mode only, never in templates).
                let next_is_digit = (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) >= b'0' as i8 && *(*this).source.index((*this).pos) <= b'9' as i8;
                if c == b'0' as u32 && !next_is_digit {
                    <basic_string<i8>>::push_back(out, 0);
                    return true;
                }
                if in_template {
                    *cooked_valid = false;
                    return true;
                }
                (*this).token.legacy_octal_escape = true;
                let mut value = c.wrapping_sub(b'0' as u32);
                // Up to two more octal digits (three total, max \377).
                let max_more: i32 = if c <= b'3' as u32 { 2 } else { 1 };
                for _ in 0..max_more {
                    if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) >= b'0' as i8 && *(*this).source.index((*this).pos) <= b'7' as i8 {
                        value = value.wrapping_mul(8).wrapping_add((*(*this).source.index((*this).pos) as u32).wrapping_sub(b'0' as u32));
                        (*this).pos = (*this).pos.wrapping_add(1);
                    } else {
                        break;
                    }
                }
                append_utf8(out, value);
                true
            }
            56 /* '8' */ | 57 /* '9' */ => {
                if in_template {
                    *cooked_valid = false;
                    return true;
                }
                (*this).token.legacy_octal_escape = true;
                <basic_string<i8>>::push_back(out, c as i8);
                true
            }
            _ => {
                append_utf8(out, c);
                true
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanEscapeClosure {
    pub in_template: *mut bool,
    pub cooked_valid: *mut *mut bool,
    pub this_: *mut Lexer,
    pub escape_start: *mut usize,
}

impl ScanEscapeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, message: *const i8) -> bool {
        if *(*this).in_template {
            **(*this).cooked_valid = false;
            return true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            Lexer::set_error(
                (*this).this_,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), message, rt::zeroed!(allocator<i8>));
                    t.live()
                },
                *(*this).escape_start,
            );
        }
        false
    }
}

impl Lexer {
    pub unsafe fn scan_string(this: *mut Self, quote: u32) {
        (*this).pos = (*this).pos.wrapping_add(1); // opening quote
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct());
        loop {
            let mut len: usize = 0;
            let c = Self::peek(this, &raw mut len);
            if c == END_OF_INPUT || c == b'\n' as u32 || c == 13 {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Invalid or unexpected token".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::set_error(this, t.live(), (*this).token_start);
                }
                Self::finish(this, Tok::Illegal);
                return;
            }
            if c == quote {
                (*this).pos = (*this).pos.wrapping_add(1);
                break;
            }
            if c == 92 {
                let mut cooked_valid = true;
                if !Self::scan_escape(this, value, false, &raw mut cooked_valid) {
                    Self::finish(this, Tok::Illegal);
                    return;
                }
                continue;
            }
            <basic_string<i8>>::append_string_view(value, (*this).source.substr_i8((*this).pos, len));
            (*this).pos = (*this).pos.wrapping_add(len);
        }
        <basic_string<i8>>::assign_move(&raw mut (*this).token.value, value);
        Self::finish(this, Tok::String);
    }

    /// Scans a template span; pos is just after the opening '`' or the '}' that
    /// closes a substitution.
    pub unsafe fn scan_template_span(this: *mut Self, is_head: bool) {
        rt::object!(basic_string<i8>, cooked = <basic_string<i8>>::construct());
        let mut cooked_valid = true;
        loop {
            let mut len: usize = 0;
            let c = Self::peek(this, &raw mut len);
            if c == END_OF_INPUT {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Unterminated template literal".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::set_error(this, t.live(), (*this).token_start);
                }
                Self::finish(this, Tok::Illegal);
                return;
            }
            if c == b'`' as u32 {
                (*this).pos = (*this).pos.wrapping_add(1);
                <basic_string<i8>>::assign_move(&raw mut (*this).token.value, cooked);
                (*this).token.cooked_valid = cooked_valid;
                Self::finish(this, if is_head { Tok::NoSubstitutionTemplate } else { Tok::TemplateTail });
                return;
            }
            if c == b'$' as u32
                && (*this).pos.wrapping_add(1) < (*this).source.size()
                && *(*this).source.index((*this).pos.wrapping_add(1)) as u8 == b'{'
            {
                (*this).pos = (*this).pos.wrapping_add(2);
                <basic_string<i8>>::assign_move(&raw mut (*this).token.value, cooked);
                (*this).token.cooked_valid = cooked_valid;
                Self::finish(this, if is_head { Tok::TemplateHead } else { Tok::TemplateMiddle });
                return;
            }
            if c == 92 {
                if !Self::scan_escape(this, cooked, true, &raw mut cooked_valid) {
                    Self::finish(this, Tok::Illegal);
                    return;
                }
                continue;
            }
            if c == 13 {
                // Normalize CRLF / CR to LF in the cooked value.
                (*this).pos = (*this).pos.wrapping_add(1);
                if (*this).pos < (*this).source.size() && *(*this).source.index((*this).pos) as u8 == b'\n' {
                    (*this).pos = (*this).pos.wrapping_add(1);
                }
                <basic_string<i8>>::push_back(cooked, b'\n' as i8);
                continue;
            }
            <basic_string<i8>>::append_string_view(cooked, (*this).source.substr_i8((*this).pos, len));
            (*this).pos = (*this).pos.wrapping_add(len);
        }
    }

    /// Called by the parser when the current token is RightBrace closing a
    /// template substitution.
    pub unsafe fn rescan_as_template_continuation(this: *mut Self) -> bool {
        if !matches!((*this).token.type_, Tok::RightBrace) {
            return false;
        }
        (*this).pos = ((*this).token.start as usize).wrapping_add(1);
        (*this).token_start = (*this).token.start as usize;
        let newline_before = (*this).token.newline_before;
        {
            rt::temp!(t, Token);
            Token::construct(t.p());
            Token::assign_move(&raw mut (*this).token, t.live());
        }
        (*this).token.newline_before = newline_before;
        (*this).token.start = (*this).token_start as i32;
        Self::scan_template_span(this, false);
        !matches!((*this).token.type_, Tok::Illegal)
    }

    /// Called by the parser when the current token is Div or AssignDiv in a
    /// position where a regular expression literal is allowed.
    pub unsafe fn rescan_as_regexp(this: *mut Self) -> bool {
        if !matches!((*this).token.type_, Tok::Div | Tok::AssignDiv) {
            return false;
        }
        (*this).pos = ((*this).token.start as usize).wrapping_add(1);
        (*this).token_start = (*this).token.start as usize;
        let newline_before = (*this).token.newline_before;
        {
            rt::temp!(t, Token);
            Token::construct(t.p());
            Token::assign_move(&raw mut (*this).token, t.live());
        }
        (*this).token.newline_before = newline_before;
        (*this).token.start = (*this).token_start as i32;
        rt::object!(basic_string<i8>, pattern = <basic_string<i8>>::construct());
        let mut in_class = false;
        loop {
            let mut len: usize = 0;
            let mut c = Self::peek(this, &raw mut len);
            if c == END_OF_INPUT || is_line_terminator(c) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Invalid regular expression: missing /".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::set_error(this, t.live(), (*this).token_start);
                }
                Self::finish(this, Tok::Illegal);
                return false;
            }
            if c == 92 {
                <basic_string<i8>>::push_back(pattern, 92);
                (*this).pos = (*this).pos.wrapping_add(1);
                c = Self::peek(this, &raw mut len);
                if c == END_OF_INPUT || is_line_terminator(c) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid regular expression: missing /".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::set_error(this, t.live(), (*this).token_start);
                    }
                    Self::finish(this, Tok::Illegal);
                    return false;
                }
                <basic_string<i8>>::append_string_view(pattern, (*this).source.substr_i8((*this).pos, len));
                (*this).pos = (*this).pos.wrapping_add(len);
                continue;
            }
            if c == b'[' as u32 {
                in_class = true;
            } else if c == b']' as u32 {
                in_class = false;
            } else if c == b'/' as u32 && !in_class {
                (*this).pos = (*this).pos.wrapping_add(1);
                break;
            }
            <basic_string<i8>>::append_string_view(pattern, (*this).source.substr_i8((*this).pos, len));
            (*this).pos = (*this).pos.wrapping_add(len);
        }
        rt::object!(basic_string<i8>, flags = <basic_string<i8>>::construct());
        while (*this).pos < (*this).source.size() {
            let mut len: usize = 0;
            let mut c = Self::peek(this, &raw mut len);
            if !is_id_part(c) {
                break;
            }
            <basic_string<i8>>::append_string_view(flags, (*this).source.substr_i8((*this).pos, len));
            (*this).pos = (*this).pos.wrapping_add(len);
        }
        <basic_string<i8>>::assign_move(&raw mut (*this).token.value, pattern);
        <basic_string<i8>>::assign_move(&raw mut (*this).token.flags, flags);
        Self::finish(this, Tok::RegExp);
        true
    }
}
