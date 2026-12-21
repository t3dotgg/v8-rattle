// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/lexer.cc, experimental/redline/fast/lexer.h

use crate::lib::memory::allocator;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, add, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::src::numbers::conversions::{ConversionFlag, string_to_double};
use crate::src::strings::char_predicates::{is_identifier_part, is_identifier_start, is_white_space};
use rt::{Place as _, Ptr, Text as _};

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
    pub value: string,
    /// RegExp flags.
    pub flags: string,
}

impl Token {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: Tok::EOF,
            start: 0,
            end: 0,
            newline_before: false,
            has_escape: false,
            legacy_octal: false,
            legacy_octal_escape: false,
            cooked_valid: true,
            number_value: 0.0,
            value: string::new(),
            flags: string::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            start: other.start,
            end: other.end,
            newline_before: other.newline_before,
            has_escape: other.has_escape,
            legacy_octal: other.legacy_octal,
            legacy_octal_escape: other.legacy_octal_escape,
            cooked_valid: other.cooked_valid,
            number_value: other.number_value,
            value: string::new_copy(other.value.p()),
            flags: string::new_copy(other.flags.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().start = other.start;
        self.m().end = other.end;
        self.m().newline_before = other.newline_before;
        self.m().has_escape = other.has_escape;
        self.m().legacy_octal = other.legacy_octal;
        self.m().legacy_octal_escape = other.legacy_octal_escape;
        self.m().cooked_valid = other.cooked_valid;
        self.m().number_value = other.number_value;
        self.value.assign_move(other.value.p());
        self.flags.assign_move(other.flags.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().start = other.start;
        self.m().end = other.end;
        self.m().newline_before = other.newline_before;
        self.m().has_escape = other.has_escape;
        self.m().legacy_octal = other.legacy_octal;
        self.m().legacy_octal_escape = other.legacy_octal_escape;
        self.m().cooked_valid = other.cooked_valid;
        self.m().number_value = other.number_value;
        self.value.assign_str_str_2(other.value.p());
        self.flags.assign_str_str_2(other.flags.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.flags.destroy();
        self.value.destroy();
    }
}

impl rt::Destroy for Token {
    #[inline(always)]
    unsafe fn destroy(this: *mut Token) { Token::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer {
    pub source: string_view,
    pub pos: usize,
    pub token_start: usize,
    pub at_line_start: bool,
    pub token: Token,
    pub error: string,
    pub error_pos: i32,
}

impl Lexer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.token.destroy();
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
    unsafe fn destroy(this: *mut LexerState) { LexerState::destroy(&*this) }
}

impl Lexer {
    #[inline]
    pub unsafe fn current(&self) -> Ptr<Token> { self.token.p() }
}

impl LexerState {
    #[inline]
    pub unsafe fn destroy(&self) { self.token.destroy(); }
}

impl Lexer {
    #[inline]
    pub unsafe fn save(&self, ret: Ptr<LexerState>) {
        *ret.m() =
            LexerState { pos: self.pos, token: Token::new_copy(self.token.p()), at_line_start: self.at_line_start };
    }

    #[inline]
    pub unsafe fn restore(&self, state: Ptr<LexerState>) {
        self.m().pos = state.pos;
        self.token.assign(state.token.p());
        self.m().at_line_start = state.at_line_start;
    }

    #[inline]
    pub unsafe fn has_error(&self) -> bool { !self.error.empty() }

    #[inline]
    pub unsafe fn error(&self) -> Ptr<string> { self.error.p() }

    #[inline]
    pub unsafe fn error_pos(&self) -> i32 { self.error_pos }

    #[inline]
    pub unsafe fn token_text(&self, token: Ptr<Token>) -> string_view {
        self.source.substr_i8(token.start as usize, token.end.wrapping_sub(token.start) as usize)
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
    pub text: Ptr<i8>,
    pub tok: Tok,
}

pub static KEYWORDS: rt::Const<[KeywordEntry; 36]> = rt::Const::new([
    KeywordEntry { text: Ptr::new(c"break".as_ptr()), tok: Tok::Break },
    KeywordEntry { text: Ptr::new(c"case".as_ptr()), tok: Tok::Case },
    KeywordEntry { text: Ptr::new(c"catch".as_ptr()), tok: Tok::Catch },
    KeywordEntry { text: Ptr::new(c"class".as_ptr()), tok: Tok::Class },
    KeywordEntry { text: Ptr::new(c"const".as_ptr()), tok: Tok::Const },
    KeywordEntry { text: Ptr::new(c"continue".as_ptr()), tok: Tok::Continue },
    KeywordEntry { text: Ptr::new(c"debugger".as_ptr()), tok: Tok::Debugger },
    KeywordEntry { text: Ptr::new(c"default".as_ptr()), tok: Tok::Default },
    KeywordEntry { text: Ptr::new(c"delete".as_ptr()), tok: Tok::Delete },
    KeywordEntry { text: Ptr::new(c"do".as_ptr()), tok: Tok::Do },
    KeywordEntry { text: Ptr::new(c"else".as_ptr()), tok: Tok::Else },
    KeywordEntry { text: Ptr::new(c"enum".as_ptr()), tok: Tok::Enum },
    KeywordEntry { text: Ptr::new(c"export".as_ptr()), tok: Tok::Export },
    KeywordEntry { text: Ptr::new(c"extends".as_ptr()), tok: Tok::Extends },
    KeywordEntry { text: Ptr::new(c"false".as_ptr()), tok: Tok::False },
    KeywordEntry { text: Ptr::new(c"finally".as_ptr()), tok: Tok::Finally },
    KeywordEntry { text: Ptr::new(c"for".as_ptr()), tok: Tok::For },
    KeywordEntry { text: Ptr::new(c"function".as_ptr()), tok: Tok::Function },
    KeywordEntry { text: Ptr::new(c"if".as_ptr()), tok: Tok::If },
    KeywordEntry { text: Ptr::new(c"import".as_ptr()), tok: Tok::Import },
    KeywordEntry { text: Ptr::new(c"in".as_ptr()), tok: Tok::In },
    KeywordEntry { text: Ptr::new(c"instanceof".as_ptr()), tok: Tok::Instanceof },
    KeywordEntry { text: Ptr::new(c"new".as_ptr()), tok: Tok::New },
    KeywordEntry { text: Ptr::new(c"null".as_ptr()), tok: Tok::Null },
    KeywordEntry { text: Ptr::new(c"return".as_ptr()), tok: Tok::Return },
    KeywordEntry { text: Ptr::new(c"super".as_ptr()), tok: Tok::Super },
    KeywordEntry { text: Ptr::new(c"switch".as_ptr()), tok: Tok::Switch },
    KeywordEntry { text: Ptr::new(c"this".as_ptr()), tok: Tok::This },
    KeywordEntry { text: Ptr::new(c"throw".as_ptr()), tok: Tok::Throw },
    KeywordEntry { text: Ptr::new(c"true".as_ptr()), tok: Tok::True },
    KeywordEntry { text: Ptr::new(c"try".as_ptr()), tok: Tok::Try },
    KeywordEntry { text: Ptr::new(c"typeof".as_ptr()), tok: Tok::Typeof },
    KeywordEntry { text: Ptr::new(c"var".as_ptr()), tok: Tok::Var },
    KeywordEntry { text: Ptr::new(c"void".as_ptr()), tok: Tok::Void },
    KeywordEntry { text: Ptr::new(c"while".as_ptr()), tok: Tok::While },
    KeywordEntry { text: Ptr::new(c"with".as_ptr()), tok: Tok::With },
]);

pub unsafe fn lookup_keyword(text: string_view) -> Tok {
    if text.size() < 2 || text.size() > 10 {
        return Tok::Name;
    }
    for entry in rt::each_in(KEYWORDS.p()) {
        if eq(text, string_view::from_value(entry.text)) {
            return entry.tok;
        }
    }
    Tok::Name
}

pub unsafe fn tok_name(tok: Tok) -> Ptr<i8> {
    match tok {
        Tok::LeftBrace => c"{".p(),
        Tok::RightBrace => c"}".p(),
        Tok::LeftParen => c"(".p(),
        Tok::RightParen => c")".p(),
        Tok::LeftBracket => c"[".p(),
        Tok::RightBracket => c"]".p(),
        Tok::Period => c".".p(),
        Tok::Ellipsis => c"...".p(),
        Tok::Semicolon => c";".p(),
        Tok::Comma => c",".p(),
        Tok::LessThan => c"<".p(),
        Tok::GreaterThan => c">".p(),
        Tok::LessThanEq => c"<=".p(),
        Tok::GreaterThanEq => c">=".p(),
        Tok::Eq => c"==".p(),
        Tok::NotEq => c"!=".p(),
        Tok::StrictEq => c"===".p(),
        Tok::StrictNotEq => c"!==".p(),
        Tok::Add => c"+".p(),
        Tok::Sub => c"-".p(),
        Tok::Mul => c"*".p(),
        Tok::Div => c"/".p(),
        Tok::Mod => c"%".p(),
        Tok::Exp => c"**".p(),
        Tok::Inc => c"++".p(),
        Tok::Dec => c"--".p(),
        Tok::Shl => c"<<".p(),
        Tok::Sar => c">>".p(),
        Tok::Shr => c">>>".p(),
        Tok::BitAnd => c"&".p(),
        Tok::BitOr => c"|".p(),
        Tok::BitXor => c"^".p(),
        Tok::Not => c"!".p(),
        Tok::BitNot => c"~".p(),
        Tok::And => c"&&".p(),
        Tok::Or => c"||".p(),
        Tok::Nullish => c"??".p(),
        Tok::Question => c"?".p(),
        Tok::QuestionPeriod => c"?.".p(),
        Tok::Colon => c":".p(),
        Tok::Assign => c"=".p(),
        Tok::AssignAdd => c"+=".p(),
        Tok::AssignSub => c"-=".p(),
        Tok::AssignMul => c"*=".p(),
        Tok::AssignDiv => c"/=".p(),
        Tok::AssignMod => c"%=".p(),
        Tok::AssignExp => c"**=".p(),
        Tok::AssignShl => c"<<=".p(),
        Tok::AssignSar => c">>=".p(),
        Tok::AssignShr => c">>>=".p(),
        Tok::AssignBitAnd => c"&=".p(),
        Tok::AssignBitOr => c"|=".p(),
        Tok::AssignBitXor => c"^=".p(),
        Tok::AssignAnd => c"&&=".p(),
        Tok::AssignOr => c"||=".p(),
        Tok::AssignNullish => c"??=".p(),
        Tok::Arrow => c"=>".p(),
        Tok::At => c"@".p(),
        Tok::Break => c"break".p(),
        Tok::Case => c"case".p(),
        Tok::Catch => c"catch".p(),
        Tok::Class => c"class".p(),
        Tok::Const => c"const".p(),
        Tok::Continue => c"continue".p(),
        Tok::Debugger => c"debugger".p(),
        Tok::Default => c"default".p(),
        Tok::Delete => c"delete".p(),
        Tok::Do => c"do".p(),
        Tok::Else => c"else".p(),
        Tok::Enum => c"enum".p(),
        Tok::Export => c"export".p(),
        Tok::Extends => c"extends".p(),
        Tok::False => c"false".p(),
        Tok::Finally => c"finally".p(),
        Tok::For => c"for".p(),
        Tok::Function => c"function".p(),
        Tok::If => c"if".p(),
        Tok::Import => c"import".p(),
        Tok::In => c"in".p(),
        Tok::Instanceof => c"instanceof".p(),
        Tok::New => c"new".p(),
        Tok::Null => c"null".p(),
        Tok::Return => c"return".p(),
        Tok::Super => c"super".p(),
        Tok::Switch => c"switch".p(),
        Tok::This => c"this".p(),
        Tok::Throw => c"throw".p(),
        Tok::True => c"true".p(),
        Tok::Try => c"try".p(),
        Tok::Typeof => c"typeof".p(),
        Tok::Var => c"var".p(),
        Tok::Void => c"void".p(),
        Tok::While => c"while".p(),
        Tok::With => c"with".p(),
        Tok::Name => c"identifier".p(),
        Tok::PrivateName => c"private name".p(),
        Tok::Number => c"number".p(),
        Tok::BigInt => c"bigint".p(),
        Tok::String => c"string".p(),
        Tok::TemplateHead | Tok::NoSubstitutionTemplate | Tok::TemplateMiddle | Tok::TemplateTail => c"template".p(),
        Tok::RegExp => c"regexp".p(),
        Tok::EOF => c"end of input".p(),
        Tok::Illegal => c"illegal token".p(),
    }
}

pub unsafe fn is_keyword(tok: Tok) -> bool { tok as u8 >= Tok::Break as u8 && tok as u8 <= Tok::With as u8 }

pub unsafe fn is_assignment_operator(tok: Tok) -> bool {
    tok as u8 >= Tok::Assign as u8 && tok as u8 <= Tok::AssignNullish as u8
}

/// UTF-8 helpers shared with the printer.
pub unsafe fn append_utf8(out: Ptr<string>, c: u32) {
    if c < 0x80 {
        out.push_back(c as i8);
    } else if c < 0x800 {
        out.push_back((0xC0 | (c >> 6)) as i8);
        out.push_back((0x80 | (c & 0x3F)) as i8);
    } else if c < 0x10000 {
        // Includes lone surrogates (WTF-8).
        out.push_back((0xE0 | (c >> 12)) as i8);
        out.push_back((0x80 | ((c >> 6) & 0x3F)) as i8);
        out.push_back((0x80 | (c & 0x3F)) as i8);
    } else {
        out.push_back((0xF0 | (c >> 18)) as i8);
        out.push_back((0x80 | ((c >> 12) & 0x3F)) as i8);
        out.push_back((0x80 | ((c >> 6) & 0x3F)) as i8);
        out.push_back((0x80 | (c & 0x3F)) as i8);
    }
}

/// Decodes one code point at `pos` (returns U+FFFD for malformed input and
/// consumes one byte).
pub unsafe fn decode_utf8(text: string_view, pos: usize, length: Ptr<usize>) -> u32 {
    if pos >= text.size() {
        *length.m() = 0;
        return END_OF_INPUT;
    }
    let b0 = *text.index(pos) as u8;
    if b0 < 0x80 {
        *length.m() = 1;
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
        *length.m() = 1;
        return 0xFFFD;
    }
    let mut i: i32 = 1;
    while i <= extra {
        if pos.wrapping_add(i as usize) >= text.size() {
            *length.m() = 1;
            return 0xFFFD;
        }
        let b = *text.index(pos.wrapping_add(i as usize)) as u8;
        if (b & 0xC0) != 0x80 {
            *length.m() = 1;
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
        *length.m() = 1;
        return 0xFFFD;
    }
    *length.m() = (extra as usize).wrapping_add(1);
    c
}

impl Lexer {
    pub unsafe fn construct(&self, source: string_view) {
        self.m().source = source;
        self.m().pos = 0;
        self.m().token_start = 0;
        self.m().at_line_start = true;
        self.m().token = Token::new();
        self.m().error = string::new();
        self.m().error_pos = -1;
        // Skip a UTF-8 BOM.
        if self.source.size() >= 3
            && *self.source.index(0) as u8 == 0xEF
            && *self.source.index(1) as u8 == 0xBB
            && *self.source.index(2) as u8 == 0xBF
        {
            self.m().pos = 3;
        }
        // Hashbang comment.
        if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"#!")) {
            let mut len: usize = 0;
            while self.pos < self.source.size() {
                let c = self.peek(len.p());
                if is_line_terminator(c) {
                    break;
                }
                self.m().pos = self.pos.wrapping_add(len);
            }
        }
    }

    /// Returns the code point at pos and its length in bytes (0 at EOF).
    pub unsafe fn peek(&self, length: Ptr<usize>) -> u32 { decode_utf8(self.source, self.pos, length) }

    pub unsafe fn peek_at(&self, pos: usize, length: Ptr<usize>) -> u32 { decode_utf8(self.source, pos, length) }

    pub unsafe fn set_error(&self, message: Ptr<string>, pos: usize) {
        if self.error.empty() {
            self.error.assign_str_str_2(message);
            self.m().error_pos = pos as i32;
        }
    }

    pub unsafe fn skip_whitespace_and_comments(&self, newline_seen: Ptr<bool>) {
        let mut len: usize = 0;
        while self.pos < self.source.size() {
            let mut c = self.peek(len.p());
            if is_line_terminator(c) {
                *newline_seen.m() = true;
                self.m().at_line_start = true;
                self.m().pos = self.pos.wrapping_add(len);
                continue;
            }
            if is_js_white_space(c) || c == 0xA0 || c == 0xFEFF {
                self.m().pos = self.pos.wrapping_add(len);
                continue;
            }
            if c == b'/' as u32 {
                let mut len2: usize = 0;
                let c2 = self.peek_at(self.pos.wrapping_add(1), len2.p());
                if c2 == b'/' as u32 {
                    self.m().pos = self.pos.wrapping_add(2);
                    while self.pos < self.source.size() {
                        c = self.peek(len.p());
                        if is_line_terminator(c) {
                            break;
                        }
                        self.m().pos = self.pos.wrapping_add(len);
                    }
                    continue;
                }
                if c2 == b'*' as u32 {
                    let comment_start = self.pos;
                    self.m().pos = self.pos.wrapping_add(2);
                    let mut closed = false;
                    while self.pos < self.source.size() {
                        c = self.peek(len.p());
                        if c == b'*' as u32
                            && self.pos.wrapping_add(1) < self.source.size()
                            && *self.source.index(self.pos.wrapping_add(1)) as u8 == b'/'
                        {
                            self.m().pos = self.pos.wrapping_add(2);
                            closed = true;
                            break;
                        }
                        if is_line_terminator(c) {
                            *newline_seen.m() = true;
                            self.m().at_line_start = true;
                        }
                        self.m().pos = self.pos.wrapping_add(len);
                    }
                    if !closed {
                        self.set_error(
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"Unterminated comment".p(),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                            comment_start,
                        );
                    }
                    continue;
                }
                return;
            }
            // Annex B HTML-like comments (script goal only).
            if c == b'<' as u32 && eq(self.source.substr_i8(self.pos, 4), string_view::of(c"<!--")) {
                self.m().pos = self.pos.wrapping_add(4);
                while self.pos < self.source.size() {
                    c = self.peek(len.p());
                    if is_line_terminator(c) {
                        break;
                    }
                    self.m().pos = self.pos.wrapping_add(len);
                }
                continue;
            }
            if c == b'-' as u32 && self.at_line_start && eq(self.source.substr_i8(self.pos, 3), string_view::of(c"-->"))
            {
                self.m().pos = self.pos.wrapping_add(3);
                while self.pos < self.source.size() {
                    c = self.peek(len.p());
                    if is_line_terminator(c) {
                        break;
                    }
                    self.m().pos = self.pos.wrapping_add(len);
                }
                continue;
            }
            return;
        }
    }

    /// Scans the next token; '/' and '/=' are returned as division operators.
    pub unsafe fn next(&self) -> Ptr<Token> {
        let mut newline_seen = false;
        self.skip_whitespace_and_comments(newline_seen.p());
        self.token.assign_move(Ptr::to(&mut rt::scoped(Token::new()).0));
        self.m().token.newline_before = newline_seen;
        self.m().token_start = self.pos;
        self.m().token.start = self.pos as i32;
        if self.pos >= self.source.size() {
            self.m().token.type_ = Tok::EOF;
            self.m().token.end = self.token.start;
            return self.token.p();
        }
        self.scan_token();
        self.m().at_line_start = false;
        self.token.p()
    }

    pub unsafe fn finish(&self, type_: Tok) {
        self.m().token.type_ = type_;
        self.m().token.end = self.pos as i32;
    }

    pub unsafe fn scan_token(&self) {
        let mut len: usize = 0;
        let c = self.peek(len.p());
        match c {
            123 /* '{' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::LeftBrace);
                return;
            }
            125 /* '}' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::RightBrace);
                return;
            }
            40 /* '(' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::LeftParen);
                return;
            }
            41 /* ')' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::RightParen);
                return;
            }
            91 /* '[' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::LeftBracket);
                return;
            }
            93 /* ']' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::RightBracket);
                return;
            }
            59 /* ';' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Semicolon);
                return;
            }
            44 /* ',' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Comma);
                return;
            }
            58 /* ':' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Colon);
                return;
            }
            126 /* '~' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::BitNot);
                return;
            }
            64 /* '@' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::At);
                return;
            }
            46 /* '.' */ => {
                let mut l2: usize = 0;
                let c2 = self.peek_at(self.pos.wrapping_add(1), l2.p());
                if c2 >= b'0' as u32 && c2 <= b'9' as u32 {
                    self.scan_number(c);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"...")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::Ellipsis);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Period);
                return;
            }
            63 /* '?' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"??=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignNullish);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"??")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Nullish);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"?.")) {
                    let mut l2: usize = 0;
                    let c2 = self.peek_at(self.pos.wrapping_add(2), l2.p());
                    if !(c2 >= b'0' as u32 && c2 <= b'9' as u32) {
                        self.m().pos = self.pos.wrapping_add(2);
                        self.finish(Tok::QuestionPeriod);
                        return;
                    }
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Question);
                return;
            }
            60 /* '<' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"<<=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignShl);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"<<")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Shl);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"<=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::LessThanEq);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::LessThan);
                return;
            }
            62 /* '>' */ => {
                if eq(self.source.substr_i8(self.pos, 4), string_view::of(c">>>=")) {
                    self.m().pos = self.pos.wrapping_add(4);
                    self.finish(Tok::AssignShr);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c">>>")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::Shr);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c">>=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignSar);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c">>")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Sar);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c">=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::GreaterThanEq);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::GreaterThan);
                return;
            }
            61 /* '=' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"===")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::StrictEq);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"==")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Eq);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"=>")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Arrow);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Assign);
                return;
            }
            33 /* '!' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"!==")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::StrictNotEq);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"!=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::NotEq);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Not);
                return;
            }
            43 /* '+' */ => {
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"++")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Inc);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"+=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignAdd);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Add);
                return;
            }
            45 /* '-' */ => {
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"--")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Dec);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"-=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignSub);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Sub);
                return;
            }
            42 /* '*' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"**=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignExp);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"**")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Exp);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"*=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignMul);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Mul);
                return;
            }
            47 /* '/' */ => {
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"/=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignDiv);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Div);
                return;
            }
            37 /* '%' */ => {
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"%=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignMod);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::Mod);
                return;
            }
            38 /* '&' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"&&=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignAnd);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"&&")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::And);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"&=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignBitAnd);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::BitAnd);
                return;
            }
            124 /* '|' */ => {
                if eq(self.source.substr_i8(self.pos, 3), string_view::of(c"||=")) {
                    self.m().pos = self.pos.wrapping_add(3);
                    self.finish(Tok::AssignOr);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"||")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::Or);
                    return;
                }
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"|=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignBitOr);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::BitOr);
                return;
            }
            94 /* '^' */ => {
                if eq(self.source.substr_i8(self.pos, 2), string_view::of(c"^=")) {
                    self.m().pos = self.pos.wrapping_add(2);
                    self.finish(Tok::AssignBitXor);
                    return;
                }
                self.m().pos = self.pos.wrapping_add(1);
                self.finish(Tok::BitXor);
                return;
            }
            34 /* '"' */ | 39 /* '\'' */ => {
                self.scan_string(c);
                return;
            }
            96 /* '`' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                self.scan_template_span(true);
                return;
            }
            35 /* '#' */ => {
                self.m().pos = self.pos.wrapping_add(1);
                let mut l2: usize = 0;
                let c2 = self.peek(l2.p());
                if is_id_start(c2) || c2 == 92 {
                    self.scan_identifier_or_keyword(c2, l2, true);
                    return;
                }
                self.set_error(Ptr::to(&mut rt::scoped(string::with_value(c"Invalid or unexpected token".p(), rt::zeroed!(allocator<i8>))).0), self.token_start);
                self.finish(Tok::Illegal);
                return;
            }
            92 /* '\\' */ => {
                self.scan_identifier_or_keyword(c, len, false);
                return;
            }
            _ => {}
        }
        if c >= b'0' as u32 && c <= b'9' as u32 {
            self.scan_number(c);
            return;
        }
        if is_id_start(c) {
            self.scan_identifier_or_keyword(c, len, false);
            return;
        }
        self.set_error(
            Ptr::to(
                &mut rt::scoped(string::with_value(c"Invalid or unexpected token".p(), rt::zeroed!(allocator<i8>))).0,
            ),
            self.token_start,
        );
        self.m().pos = self.pos.wrapping_add(if len == 0 { 1 } else { len });
        self.finish(Tok::Illegal);
    }

    pub unsafe fn scan_unicode_escape_in_identifier(&self, code_point: Ptr<u32>) -> bool {
        // pos is at the backslash.
        if self.pos.wrapping_add(1) >= self.source.size() || *self.source.index(self.pos.wrapping_add(1)) as u8 != b'u'
        {
            return false;
        }
        let mut p = self.pos.wrapping_add(2);
        let mut value: u32 = 0;
        if p < self.source.size() && *self.source.index(p) as u8 == b'{' {
            p += 1;
            let mut digits: i32 = 0;
            while p < self.source.size() && *self.source.index(p) as u8 != b'}' {
                let h = hex_value(*self.source.index(p) as u8 as u32);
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
            if p >= self.source.size() || digits == 0 {
                return false;
            }
            p += 1; // '}'
        } else {
            for _ in 0..4i32 {
                if p >= self.source.size() {
                    return false;
                }
                let h = hex_value(*self.source.index(p) as u8 as u32);
                if h < 0 {
                    return false;
                }
                value = value.wrapping_mul(16).wrapping_add(h as u32);
                p += 1;
            }
        }
        self.m().pos = p;
        *code_point.m() = value;
        true
    }

    pub unsafe fn scan_identifier_or_keyword(&self, first: u32, first_len: usize, is_private: bool) {
        rt::scoped!(string, name = string::new());
        let mut has_escape = false;
        let mut is_first = true;
        while self.pos < self.source.size() {
            let mut len: usize = 0;
            let c = self.peek(len.p());
            if c == 92 {
                let mut code_point: u32 = 0;
                if !self.scan_unicode_escape_in_identifier(code_point.p())
                    || !if is_first { is_id_start(code_point) } else { is_id_part(code_point) }
                {
                    self.set_error(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Invalid Unicode escape sequence".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        self.pos,
                    );
                    self.m().pos = self.pos.wrapping_add(1);
                    self.finish(Tok::Illegal);
                    return;
                }
                has_escape = true;
                append_utf8(name.p(), code_point);
            } else if if is_first { is_id_start(c) } else { is_id_part(c) } {
                name.append_string_view(self.source.substr_i8(self.pos, len));
                self.m().pos = self.pos.wrapping_add(len);
            } else {
                break;
            }
            is_first = false;
        }
        self.m().token.has_escape = has_escape;
        self.token.value.assign_move(name.p());
        if is_private {
            self.finish(Tok::PrivateName);
            return;
        }
        let keyword: Tok = if has_escape { Tok::Name } else { lookup_keyword(self.token.value.to_basic_string_view()) };
        self.finish(keyword);
    }

    pub unsafe fn scan_number(&self, first: u32) {
        let start = self.pos;
        rt::scoped!(string, digits = string::new()); // cleaned text for conversion
        let is_digit = |c: u32| c >= b'0' as u32 && c <= b'9' as u32;
        let scan_digits = ScanNumberClosure { this_: self.p(), digits: digits.p() };
        let check_no_trailing_id_or_digit = move || -> bool {
            let mut len: usize = 0;
            let next = self.peek(len.p());
            if is_id_start(next) || (next >= b'0' as u32 && next <= b'9' as u32) {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid or unexpected token".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.pos,
                );
                self.finish(Tok::Illegal);
                return false;
            }
            true
        };
        let mut is_bigint_allowed = true;
        if first == b'0' as u32 && self.pos.wrapping_add(1) < self.source.size() {
            let p = *self.source.index(self.pos.wrapping_add(1));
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
                digits.append_string_view(self.source.substr_i8(self.pos, 2));
                self.m().pos = self.pos.wrapping_add(2);
                let ok = scan_digits.call_2(
                    move |c: u8| -> bool {
                        let h = hex_value(c as u32);
                        h >= 0 && h < radix
                    },
                    true,
                );
                if !ok {
                    self.set_error(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Invalid or unexpected token".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        start,
                    );
                    self.finish(Tok::Illegal);
                    return;
                }
                if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'n' {
                    self.m().pos = self.pos.wrapping_add(1);
                    if !check_no_trailing_id_or_digit() {
                        return;
                    }
                    self.token.value.assign_str_str_2(digits.p());
                    self.finish(Tok::BigInt);
                    return;
                }
                if !check_no_trailing_id_or_digit() {
                    return;
                }
                // The const char* overload is the exported one (component builds).
                self.m().token.number_value =
                    string_to_double(digits.c_str(), ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0);
                self.finish(Tok::Number);
                return;
            }
            if p as u8 == b'_' {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Numeric separator can not be used after leading 0".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.pos.wrapping_add(1),
                );
                self.finish(Tok::Illegal);
                return;
            }
            if is_digit(p as u8 as u32) {
                // Legacy octal (017) or legacy decimal with leading zero (089).
                self.m().pos = self.pos.wrapping_add(1);
                let mut octal = true;
                rt::scoped!(string, legacy = string::new());
                while self.pos < self.source.size() && is_digit(*self.source.index(self.pos) as u8 as u32) {
                    if *self.source.index(self.pos) >= b'8' as i8 {
                        octal = false;
                    }
                    legacy.push_back(*self.source.index(self.pos));
                    self.m().pos = self.pos.wrapping_add(1);
                }
                if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'_' {
                    self.set_error(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Numeric separator can not be used after leading 0".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        self.pos,
                    );
                    self.finish(Tok::Illegal);
                    return;
                }
                self.m().token.legacy_octal = true;
                is_bigint_allowed = false;
                if octal {
                    if !check_no_trailing_id_or_digit() {
                        return;
                    }
                    let mut value: f64 = 0.0;
                    for d in rt::values(legacy.begin_mut().__i, legacy.end_mut().__i) {
                        value = value * 8.0 + (d as i32 - b'0' as i32) as f64;
                    }
                    self.m().token.number_value = value;
                    self.finish(Tok::Number);
                    return;
                }
                // Legacy decimal: may continue with a fraction/exponent.
                digits.assign_str_str_2(legacy.p());
            }
        }
        if digits.empty() && first != b'.' as u32 {
            scan_digits.call(is_digit, true);
        }
        let mut integer_only = true;
        if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'.' {
            integer_only = false;
            digits.push_back(b'.' as i8);
            self.m().pos = self.pos.wrapping_add(1);
            scan_digits.call(is_digit, true);
        }
        if self.pos < self.source.size()
            && (*self.source.index(self.pos) as u8 == b'e' || *self.source.index(self.pos) as u8 == b'E')
        {
            let save = self.pos;
            rt::scoped!(string, exponent = string::with_value(c"e".p(), rt::zeroed!(allocator<i8>)));
            self.m().pos = self.pos.wrapping_add(1);
            if self.pos < self.source.size()
                && (*self.source.index(self.pos) as u8 == b'+' || *self.source.index(self.pos) as u8 == b'-')
            {
                exponent.push_back(*self.source.index(self.pos));
                self.m().pos = self.pos.wrapping_add(1);
            }
            rt::scoped!(string, saved_digits = string::new_copy(digits.p()));
            digits.clear();
            if !scan_digits.call(is_digit, true) {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid or unexpected token".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    save,
                );
                self.finish(Tok::Illegal);
                return;
            }
            exponent.add_assign(digits.p());
            {
                rt::object!(string, t = add::<i8, CharTraitsI8, BasicStringShortI8>(saved_digits.p(), exponent.p()));
                digits.assign_move(t);
            }
            integer_only = false;
        }
        if integer_only
            && is_bigint_allowed
            && self.pos < self.source.size()
            && *self.source.index(self.pos) as u8 == b'n'
        {
            self.m().pos = self.pos.wrapping_add(1);
            if !check_no_trailing_id_or_digit() {
                return;
            }
            self.token.value.assign_str_str_2(digits.p());
            self.finish(Tok::BigInt);
            return;
        }
        if digits.empty() || eq_str(digits.p(), c".".p()) {
            self.set_error(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid or unexpected token".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                start,
            );
            self.finish(Tok::Illegal);
            return;
        }
        if !check_no_trailing_id_or_digit() {
            return;
        }
        // The const char* overload is the exported one (component builds).
        self.m().token.number_value = string_to_double(digits.c_str(), ConversionFlag::NO_CONVERSION_FLAG, 0.0);
        self.finish(Tok::Number);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanNumberClosure {
    pub this_: Ptr<Lexer>,
    pub digits: Ptr<string>,
}

impl ScanNumberClosure {
    #[inline]
    pub unsafe fn call(&self, predicate: impl Fn(u32) -> bool + Copy, allow_separator: bool) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while self.this_.pos < self.this_.source.size() {
            let c = *self.this_.source.index(self.this_.pos) as u8;
            if predicate(c as u32) {
                self.digits.push_back(c as i8);
                any = true;
                last_was_separator = false;
                self.this_.m().pos = self.this_.pos.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                self.this_.m().pos = self.this_.pos.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            self.this_.set_error(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Numeric separators are not allowed at the end of numeric literals".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.this_.pos.wrapping_sub(1),
            );
            return false;
        }
        any
    }

    #[inline]
    pub unsafe fn call_2(&self, predicate: impl Fn(u8) -> bool + Copy, allow_separator: bool) -> bool {
        let mut any = false;
        let mut last_was_separator = false;
        while self.this_.pos < self.this_.source.size() {
            let c = *self.this_.source.index(self.this_.pos) as u8;
            if predicate(c) {
                self.digits.push_back(c as i8);
                any = true;
                last_was_separator = false;
                self.this_.m().pos = self.this_.pos.wrapping_add(1);
            } else if c == b'_' && allow_separator && any && !last_was_separator {
                last_was_separator = true;
                self.this_.m().pos = self.this_.pos.wrapping_add(1);
            } else {
                break;
            }
        }
        if last_was_separator {
            self.this_.set_error(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Numeric separators are not allowed at the end of numeric literals".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.this_.pos.wrapping_sub(1),
            );
            return false;
        }
        any
    }
}

impl Lexer {
    /// Scans an escape sequence; pos is at the backslash. Appends the cooked
    /// value to `out`. In templates, invalid escapes clear *cooked_valid instead of
    /// raising an error.
    pub unsafe fn scan_escape(&self, out: Ptr<string>, in_template: bool, cooked_valid: Ptr<bool>) -> bool {
        let escape_start = self.pos;
        self.m().pos = self.pos.wrapping_add(1); // backslash
        let mut len: usize = 0;
        let c = self.peek(len.p());
        let invalid = move |message: Ptr<i8>| -> bool {
            if in_template {
                *cooked_valid.m() = false;
                return true;
            }
            self.set_error(
                Ptr::to(&mut rt::scoped(string::with_value(message, rt::zeroed!(allocator<i8>))).0),
                escape_start,
            );
            false
        };
        if c == END_OF_INPUT {
            self.set_error(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid or unexpected token".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                escape_start,
            );
            return false;
        }
        self.m().pos = self.pos.wrapping_add(len);
        match c {
            110 /* 'n' */ => {
                out.push_back(b'\n' as i8);
                true
            }
            116 /* 't' */ => {
                out.push_back(9);
                true
            }
            114 /* 'r' */ => {
                out.push_back(13);
                true
            }
            98 /* 'b' */ => {
                out.push_back(8);
                true
            }
            102 /* 'f' */ => {
                out.push_back(12);
                true
            }
            118 /* 'v' */ => {
                out.push_back(11);
                true
            }
            13 /* '\r' */ => {
                // Line continuation; \r\n counts as one terminator.
                if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'\n' {
                    self.m().pos = self.pos.wrapping_add(1);
                }
                true
            }
            10 /* '\n' */ | 8232 | 8233 => true,
            120 /* 'x' */ => {
                let h1: i32 = if self.pos < self.source.size() { hex_value(*self.source.index(self.pos) as u8 as u32) } else { -1 };
                let h2: i32 = if self.pos.wrapping_add(1) < self.source.size() { hex_value(*self.source.index(self.pos.wrapping_add(1)) as u8 as u32) } else { -1 };
                if h1 < 0 || h2 < 0 {
                    return invalid(c"Invalid hexadecimal escape sequence".p());
                }
                self.m().pos = self.pos.wrapping_add(2);
                append_utf8(out, h1.wrapping_mul(16).wrapping_add(h2) as u32);
                true
            }
            117 /* 'u' */ => {
                let mut value: u32 = 0;
                if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'{' {
                    self.m().pos = self.pos.wrapping_add(1);
                    let mut digits: i32 = 0;
                    while self.pos < self.source.size() && *self.source.index(self.pos) as u8 != b'}' {
                        let h = hex_value(*self.source.index(self.pos) as u8 as u32);
                        if h < 0 {
                            return invalid(c"Invalid Unicode escape sequence".p());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        if value > 0x10FFFF {
                            return invalid(c"Undefined Unicode code-point".p());
                        }
                        digits = digits.wrapping_add(1);
                        self.m().pos = self.pos.wrapping_add(1);
                    }
                    if self.pos >= self.source.size() || digits == 0 {
                        return invalid(c"Invalid Unicode escape sequence".p());
                    }
                    self.m().pos = self.pos.wrapping_add(1);
                } else {
                    for _ in 0..4i32 {
                        let h: i32 = if self.pos < self.source.size() { hex_value(*self.source.index(self.pos) as u8 as u32) } else { -1 };
                        if h < 0 {
                            return invalid(c"Invalid Unicode escape sequence".p());
                        }
                        value = value.wrapping_mul(16).wrapping_add(h as u32);
                        self.m().pos = self.pos.wrapping_add(1);
                    }
                    // Combine surrogate pairs written as two escapes.
                    if value >= 0xD800 && value <= 0xDBFF && self.pos.wrapping_add(5) < self.source.size() && *self.source.index(self.pos) == 92 && *self.source.index(self.pos.wrapping_add(1)) as u8 == b'u' {
                        let mut low: u32 = 0;
                        let mut ok = true;
                        for i in 0..4i32 {
                            let h = hex_value(*self.source.index(self.pos.wrapping_add(2).wrapping_add(i as usize)) as u8 as u32);
                            if h < 0 {
                                ok = false;
                                break;
                            }
                            low = low.wrapping_mul(16).wrapping_add(h as u32);
                        }
                        if ok && low >= 0xDC00 && low <= 0xDFFF {
                            self.m().pos = self.pos.wrapping_add(6);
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
                let next_is_digit = self.pos < self.source.size() && *self.source.index(self.pos) >= b'0' as i8 && *self.source.index(self.pos) <= b'9' as i8;
                if c == b'0' as u32 && !next_is_digit {
                    out.push_back(0);
                    return true;
                }
                if in_template {
                    *cooked_valid.m() = false;
                    return true;
                }
                self.m().token.legacy_octal_escape = true;
                let mut value = c.wrapping_sub(b'0' as u32);
                // Up to two more octal digits (three total, max \377).
                let max_more: i32 = if c <= b'3' as u32 { 2 } else { 1 };
                for _ in 0..max_more {
                    if self.pos < self.source.size() && *self.source.index(self.pos) >= b'0' as i8 && *self.source.index(self.pos) <= b'7' as i8 {
                        value = value.wrapping_mul(8).wrapping_add((*self.source.index(self.pos) as u32).wrapping_sub(b'0' as u32));
                        self.m().pos = self.pos.wrapping_add(1);
                    } else {
                        break;
                    }
                }
                append_utf8(out, value);
                true
            }
            56 /* '8' */ | 57 /* '9' */ => {
                if in_template {
                    *cooked_valid.m() = false;
                    return true;
                }
                self.m().token.legacy_octal_escape = true;
                out.push_back(c as i8);
                true
            }
            _ => {
                append_utf8(out, c);
                true
            }
        }
    }

    pub unsafe fn scan_string(&self, quote: u32) {
        self.m().pos = self.pos.wrapping_add(1); // opening quote
        rt::scoped!(string, value = string::new());
        loop {
            let mut len: usize = 0;
            let c = self.peek(len.p());
            if c == END_OF_INPUT || c == b'\n' as u32 || c == 13 {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid or unexpected token".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.token_start,
                );
                self.finish(Tok::Illegal);
                return;
            }
            if c == quote {
                self.m().pos = self.pos.wrapping_add(1);
                break;
            }
            if c == 92 {
                let mut cooked_valid = true;
                if !self.scan_escape(value.p(), false, cooked_valid.p()) {
                    self.finish(Tok::Illegal);
                    return;
                }
                continue;
            }
            value.append_string_view(self.source.substr_i8(self.pos, len));
            self.m().pos = self.pos.wrapping_add(len);
        }
        self.token.value.assign_move(value.p());
        self.finish(Tok::String);
    }

    /// Scans a template span; pos is just after the opening '`' or the '}' that
    /// closes a substitution.
    pub unsafe fn scan_template_span(&self, is_head: bool) {
        rt::scoped!(string, cooked = string::new());
        let mut cooked_valid = true;
        loop {
            let mut len: usize = 0;
            let c = self.peek(len.p());
            if c == END_OF_INPUT {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Unterminated template literal".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.token_start,
                );
                self.finish(Tok::Illegal);
                return;
            }
            if c == b'`' as u32 {
                self.m().pos = self.pos.wrapping_add(1);
                self.token.value.assign_move(cooked.p());
                self.m().token.cooked_valid = cooked_valid;
                self.finish(if is_head { Tok::NoSubstitutionTemplate } else { Tok::TemplateTail });
                return;
            }
            if c == b'$' as u32
                && self.pos.wrapping_add(1) < self.source.size()
                && *self.source.index(self.pos.wrapping_add(1)) as u8 == b'{'
            {
                self.m().pos = self.pos.wrapping_add(2);
                self.token.value.assign_move(cooked.p());
                self.m().token.cooked_valid = cooked_valid;
                self.finish(if is_head { Tok::TemplateHead } else { Tok::TemplateMiddle });
                return;
            }
            if c == 92 {
                if !self.scan_escape(cooked.p(), true, cooked_valid.p()) {
                    self.finish(Tok::Illegal);
                    return;
                }
                continue;
            }
            if c == 13 {
                // Normalize CRLF / CR to LF in the cooked value.
                self.m().pos = self.pos.wrapping_add(1);
                if self.pos < self.source.size() && *self.source.index(self.pos) as u8 == b'\n' {
                    self.m().pos = self.pos.wrapping_add(1);
                }
                cooked.push_back(b'\n' as i8);
                continue;
            }
            cooked.append_string_view(self.source.substr_i8(self.pos, len));
            self.m().pos = self.pos.wrapping_add(len);
        }
    }

    /// Called by the parser when the current token is RightBrace closing a
    /// template substitution.
    pub unsafe fn rescan_as_template_continuation(&self) -> bool {
        if !matches!(self.token.type_, Tok::RightBrace) {
            return false;
        }
        self.m().pos = (self.token.start as usize).wrapping_add(1);
        self.m().token_start = self.token.start as usize;
        let newline_before = self.token.newline_before;
        self.token.assign_move(Ptr::to(&mut rt::scoped(Token::new()).0));
        self.m().token.newline_before = newline_before;
        self.m().token.start = self.token_start as i32;
        self.scan_template_span(false);
        !matches!(self.token.type_, Tok::Illegal)
    }

    /// Called by the parser when the current token is Div or AssignDiv in a
    /// position where a regular expression literal is allowed.
    pub unsafe fn rescan_as_regexp(&self) -> bool {
        if !matches!(self.token.type_, Tok::Div | Tok::AssignDiv) {
            return false;
        }
        self.m().pos = (self.token.start as usize).wrapping_add(1);
        self.m().token_start = self.token.start as usize;
        let newline_before = self.token.newline_before;
        self.token.assign_move(Ptr::to(&mut rt::scoped(Token::new()).0));
        self.m().token.newline_before = newline_before;
        self.m().token.start = self.token_start as i32;
        rt::scoped!(string, pattern = string::new());
        let mut in_class = false;
        loop {
            let mut len: usize = 0;
            let mut c = self.peek(len.p());
            if c == END_OF_INPUT || is_line_terminator(c) {
                self.set_error(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid regular expression: missing /".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.token_start,
                );
                self.finish(Tok::Illegal);
                return false;
            }
            if c == 92 {
                pattern.push_back(92);
                self.m().pos = self.pos.wrapping_add(1);
                c = self.peek(len.p());
                if c == END_OF_INPUT || is_line_terminator(c) {
                    self.set_error(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Invalid regular expression: missing /".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        self.token_start,
                    );
                    self.finish(Tok::Illegal);
                    return false;
                }
                pattern.append_string_view(self.source.substr_i8(self.pos, len));
                self.m().pos = self.pos.wrapping_add(len);
                continue;
            }
            if c == b'[' as u32 {
                in_class = true;
            } else if c == b']' as u32 {
                in_class = false;
            } else if c == b'/' as u32 && !in_class {
                self.m().pos = self.pos.wrapping_add(1);
                break;
            }
            pattern.append_string_view(self.source.substr_i8(self.pos, len));
            self.m().pos = self.pos.wrapping_add(len);
        }
        rt::scoped!(string, flags = string::new());
        while self.pos < self.source.size() {
            let mut len: usize = 0;
            let mut c = self.peek(len.p());
            if !is_id_part(c) {
                break;
            }
            flags.append_string_view(self.source.substr_i8(self.pos, len));
            self.m().pos = self.pos.wrapping_add(len);
        }
        self.token.value.assign_move(pattern.p());
        self.token.flags.assign_move(flags.p());
        self.finish(Tok::RegExp);
        true
    }
}
