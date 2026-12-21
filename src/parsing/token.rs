// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/token.cc, src/parsing/token.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::bounds::is_in_range_token_value;
use crate::src::common::globals::{LanguageMode, is_sloppy};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub _empty: u8,
}

// All token values.

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TokenValue {
    TemplateSpan,
    TemplateTail,
    Period,
    LeftBracket,
    QuestionPeriod,
    LeftParen,
    RightParen,
    RightBracket,
    LeftBrace,
    Colon,
    Ellipsis,
    Conditional,
    Semicolon,
    RightBrace,
    Eos,
    Arrow,
    Init,
    Assign,
    AssignNullish,
    AssignOr,
    AssignAnd,
    AssignBitOr,
    AssignBitXor,
    AssignBitAnd,
    AssignShl,
    AssignSar,
    AssignShr,
    AssignMul,
    AssignDiv,
    AssignMod,
    AssignExp,
    AssignAdd,
    AssignSub,
    Comma,
    Nullish,
    Or,
    And,
    BitOr,
    BitXor,
    BitAnd,
    Shl,
    Sar,
    Shr,
    Mul,
    Div,
    Mod,
    Exp,
    Add,
    Sub,
    Not,
    BitNot,
    Delete,
    TypeOf,
    Void,
    Inc,
    Dec,
    Eq,
    EqStrict,
    NotEq,
    NotEqStrict,
    LessThan,
    GreaterThan,
    LessThanEq,
    GreaterThanEq,
    InstanceOf,
    In,
    Break,
    Case,
    Catch,
    Continue,
    Debugger,
    Default,
    Do,
    Else,
    Finally,
    For,
    Function,
    If,
    New,
    Return,
    Switch,
    Throw,
    Try,
    Var,
    While,
    With,
    This,
    NullLiteral,
    TrueLiteral,
    FalseLiteral,
    Number,
    Smi,
    BigInt,
    String,
    Super,
    Identifier,
    Get,
    Set,
    Using,
    Of,
    Accessor,
    Async,
    Await,
    Yield,
    Let,
    Static,
    FutureStrictReservedWord,
    EscapedStrictReservedWord,
    Enum,
    Class,
    Const,
    Export,
    Extends,
    Import,
    PrivateName,
    Illegal,
    EscapedKeyword,
    Whitespace,
    Uninitialized,
    RegExpLiteral,
    NumTokens,
}

impl TokenValue {
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NumTokens as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Token {
    /// Returns a string corresponding to the C++ token name
    /// (e.g. "kLessThan" for the token kLessThan).
    #[inline]
    // DCHECK_GT(NumTokens, token);  // token is unsigned
    pub unsafe fn name(token: TokenValue) -> Ptr<i8> { *TOKEN_NAME.p().cast::<Ptr<i8>>().offset(token as isize) }

    #[inline]
    pub unsafe fn is_property_name(token: TokenValue) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(
            *TOKEN_FLAGS.p().cast::<u8>().offset(token as isize),
        )
    }

    #[inline(always)]
    pub unsafe fn is_valid_identifier(
        token: TokenValue,
        language_mode: LanguageMode,
        is_generator: bool,
        disallow_await: bool,
    ) -> bool {
        if is_in_range_token_value(token, TokenValue::Identifier, TokenValue::Async) {
            return true;
        }
        if matches!(token, TokenValue::Await) {
            return !disallow_await;
        }
        if matches!(token, TokenValue::Yield) {
            return !is_generator && is_sloppy(language_mode);
        }
        Self::is_strict_reserved_word(token) && is_sloppy(language_mode)
    }

    #[inline]
    pub unsafe fn is_callable(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Super, TokenValue::EscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn is_auto_semicolon(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Semicolon, TokenValue::Eos)
    }

    #[inline]
    pub unsafe fn is_any_identifier(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Identifier, TokenValue::EscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn is_strict_reserved_word(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Yield, TokenValue::EscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn is_literal(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::NullLiteral, TokenValue::String)
    }

    #[inline]
    pub unsafe fn is_template(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::TemplateSpan, TokenValue::TemplateTail)
    }

    #[inline]
    pub unsafe fn is_member(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::TemplateSpan, TokenValue::LeftBracket)
    }

    #[inline]
    pub unsafe fn is_property(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Period, TokenValue::LeftBracket)
    }

    #[inline]
    pub unsafe fn is_property_or_call(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::TemplateSpan, TokenValue::LeftParen)
    }

    #[inline]
    pub unsafe fn is_arrow_or_assignment_op(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Arrow, TokenValue::AssignSub)
    }

    #[inline]
    pub unsafe fn is_assignment_op(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::Init, TokenValue::AssignSub)
    }

    #[inline]
    pub unsafe fn is_logical_assignment_op(token: TokenValue) -> bool {
        is_in_range_token_value(token, TokenValue::AssignNullish, TokenValue::AssignAnd)
    }

    #[inline]
    pub unsafe fn is_binary_op(op: TokenValue) -> bool {
        is_in_range_token_value(op, TokenValue::Comma, TokenValue::Sub)
    }

    #[inline]
    pub unsafe fn is_compare_op(op: TokenValue) -> bool { is_in_range_token_value(op, TokenValue::Eq, TokenValue::In) }

    #[inline]
    pub unsafe fn is_ordered_relational_compare_op(op: TokenValue) -> bool {
        is_in_range_token_value(op, TokenValue::LessThan, TokenValue::GreaterThanEq)
    }

    #[inline]
    pub unsafe fn is_equality_op(op: TokenValue) -> bool {
        is_in_range_token_value(op, TokenValue::Eq, TokenValue::EqStrict)
    }

    #[inline]
    pub unsafe fn binary_op_for_assignment(op: TokenValue) -> TokenValue {
        rt::dcheck!(is_in_range_token_value(op, TokenValue::AssignNullish, TokenValue::AssignSub));
        let result =
            TokenValue::from_raw((op as i32 - TokenValue::AssignNullish as i32 + TokenValue::Nullish as i32) as u8);
        rt::dcheck!(Self::is_binary_op(result));
        result
    }

    #[inline]
    pub unsafe fn is_bit_op(op: TokenValue) -> bool {
        is_in_range_token_value(op, TokenValue::BitOr, TokenValue::Shr) || matches!(op, TokenValue::BitNot)
    }

    #[inline]
    pub unsafe fn is_unary_op(op: TokenValue) -> bool { is_in_range_token_value(op, TokenValue::Add, TokenValue::Void) }

    #[inline]
    pub unsafe fn is_count_op(op: TokenValue) -> bool { is_in_range_token_value(op, TokenValue::Inc, TokenValue::Dec) }

    #[inline]
    pub unsafe fn is_unary_or_count_op(op: TokenValue) -> bool {
        is_in_range_token_value(op, TokenValue::Add, TokenValue::Dec)
    }

    #[inline]
    pub unsafe fn is_shift_op(op: TokenValue) -> bool { is_in_range_token_value(op, TokenValue::Shl, TokenValue::Shr) }

    /// Returns a string corresponding to the JS token string
    /// (.e., "<" for the token kLessThan) or nullptr if the token doesn't
    /// have a (unique) string (e.g. a Identifier).
    #[inline]
    // DCHECK_GT(NumTokens, token);  // token is unsigned
    pub unsafe fn string(token: TokenValue) -> Ptr<i8> { *TOKEN_STRING.p().cast::<Ptr<i8>>().offset(token as isize) }

    /// Returns the precedence > 0 for binary and compare
    /// operators; returns 0 otherwise.
    #[inline]
    // DCHECK_GT(NumTokens, token);  // token is unsigned
    pub unsafe fn precedence(token: TokenValue, accept_in: bool) -> i32 {
        *TOKEN_PRECEDENCE.p()[0].p().offset(accept_in as isize).cast::<i8>().offset(token as isize) as i32
    }
}

pub static TOKEN_NAME: rt::Const<[Ptr<i8>; TokenValue::NumTokens as usize]> = rt::Const::new([
    Ptr::new(c"kTemplateSpan".as_ptr()),
    Ptr::new(c"kTemplateTail".as_ptr()),
    Ptr::new(c"kPeriod".as_ptr()),
    Ptr::new(c"kLeftBracket".as_ptr()),
    Ptr::new(c"kQuestionPeriod".as_ptr()),
    Ptr::new(c"kLeftParen".as_ptr()),
    Ptr::new(c"kRightParen".as_ptr()),
    Ptr::new(c"kRightBracket".as_ptr()),
    Ptr::new(c"kLeftBrace".as_ptr()),
    Ptr::new(c"kColon".as_ptr()),
    Ptr::new(c"kEllipsis".as_ptr()),
    Ptr::new(c"kConditional".as_ptr()),
    Ptr::new(c"kSemicolon".as_ptr()),
    Ptr::new(c"kRightBrace".as_ptr()),
    Ptr::new(c"kEos".as_ptr()),
    Ptr::new(c"kArrow".as_ptr()),
    Ptr::new(c"kInit".as_ptr()),
    Ptr::new(c"kAssign".as_ptr()),
    Ptr::new(c"kAssignNullish".as_ptr()),
    Ptr::new(c"kAssignOr".as_ptr()),
    Ptr::new(c"kAssignAnd".as_ptr()),
    Ptr::new(c"kAssignBitOr".as_ptr()),
    Ptr::new(c"kAssignBitXor".as_ptr()),
    Ptr::new(c"kAssignBitAnd".as_ptr()),
    Ptr::new(c"kAssignShl".as_ptr()),
    Ptr::new(c"kAssignSar".as_ptr()),
    Ptr::new(c"kAssignShr".as_ptr()),
    Ptr::new(c"kAssignMul".as_ptr()),
    Ptr::new(c"kAssignDiv".as_ptr()),
    Ptr::new(c"kAssignMod".as_ptr()),
    Ptr::new(c"kAssignExp".as_ptr()),
    Ptr::new(c"kAssignAdd".as_ptr()),
    Ptr::new(c"kAssignSub".as_ptr()),
    Ptr::new(c"kComma".as_ptr()),
    Ptr::new(c"kNullish".as_ptr()),
    Ptr::new(c"kOr".as_ptr()),
    Ptr::new(c"kAnd".as_ptr()),
    Ptr::new(c"kBitOr".as_ptr()),
    Ptr::new(c"kBitXor".as_ptr()),
    Ptr::new(c"kBitAnd".as_ptr()),
    Ptr::new(c"kShl".as_ptr()),
    Ptr::new(c"kSar".as_ptr()),
    Ptr::new(c"kShr".as_ptr()),
    Ptr::new(c"kMul".as_ptr()),
    Ptr::new(c"kDiv".as_ptr()),
    Ptr::new(c"kMod".as_ptr()),
    Ptr::new(c"kExp".as_ptr()),
    Ptr::new(c"kAdd".as_ptr()),
    Ptr::new(c"kSub".as_ptr()),
    Ptr::new(c"kNot".as_ptr()),
    Ptr::new(c"kBitNot".as_ptr()),
    Ptr::new(c"kDelete".as_ptr()),
    Ptr::new(c"kTypeOf".as_ptr()),
    Ptr::new(c"kVoid".as_ptr()),
    Ptr::new(c"kInc".as_ptr()),
    Ptr::new(c"kDec".as_ptr()),
    Ptr::new(c"kEq".as_ptr()),
    Ptr::new(c"kEqStrict".as_ptr()),
    Ptr::new(c"kNotEq".as_ptr()),
    Ptr::new(c"kNotEqStrict".as_ptr()),
    Ptr::new(c"kLessThan".as_ptr()),
    Ptr::new(c"kGreaterThan".as_ptr()),
    Ptr::new(c"kLessThanEq".as_ptr()),
    Ptr::new(c"kGreaterThanEq".as_ptr()),
    Ptr::new(c"kInstanceOf".as_ptr()),
    Ptr::new(c"kIn".as_ptr()),
    Ptr::new(c"kBreak".as_ptr()),
    Ptr::new(c"kCase".as_ptr()),
    Ptr::new(c"kCatch".as_ptr()),
    Ptr::new(c"kContinue".as_ptr()),
    Ptr::new(c"kDebugger".as_ptr()),
    Ptr::new(c"kDefault".as_ptr()),
    Ptr::new(c"kDo".as_ptr()),
    Ptr::new(c"kElse".as_ptr()),
    Ptr::new(c"kFinally".as_ptr()),
    Ptr::new(c"kFor".as_ptr()),
    Ptr::new(c"kFunction".as_ptr()),
    Ptr::new(c"kIf".as_ptr()),
    Ptr::new(c"kNew".as_ptr()),
    Ptr::new(c"kReturn".as_ptr()),
    Ptr::new(c"kSwitch".as_ptr()),
    Ptr::new(c"kThrow".as_ptr()),
    Ptr::new(c"kTry".as_ptr()),
    Ptr::new(c"kVar".as_ptr()),
    Ptr::new(c"kWhile".as_ptr()),
    Ptr::new(c"kWith".as_ptr()),
    Ptr::new(c"kThis".as_ptr()),
    Ptr::new(c"kNullLiteral".as_ptr()),
    Ptr::new(c"kTrueLiteral".as_ptr()),
    Ptr::new(c"kFalseLiteral".as_ptr()),
    Ptr::new(c"kNumber".as_ptr()),
    Ptr::new(c"kSmi".as_ptr()),
    Ptr::new(c"kBigInt".as_ptr()),
    Ptr::new(c"kString".as_ptr()),
    Ptr::new(c"kSuper".as_ptr()),
    Ptr::new(c"kIdentifier".as_ptr()),
    Ptr::new(c"kGet".as_ptr()),
    Ptr::new(c"kSet".as_ptr()),
    Ptr::new(c"kUsing".as_ptr()),
    Ptr::new(c"kOf".as_ptr()),
    Ptr::new(c"kAccessor".as_ptr()),
    Ptr::new(c"kAsync".as_ptr()),
    Ptr::new(c"kAwait".as_ptr()),
    Ptr::new(c"kYield".as_ptr()),
    Ptr::new(c"kLet".as_ptr()),
    Ptr::new(c"kStatic".as_ptr()),
    Ptr::new(c"kFutureStrictReservedWord".as_ptr()),
    Ptr::new(c"kEscapedStrictReservedWord".as_ptr()),
    Ptr::new(c"kEnum".as_ptr()),
    Ptr::new(c"kClass".as_ptr()),
    Ptr::new(c"kConst".as_ptr()),
    Ptr::new(c"kExport".as_ptr()),
    Ptr::new(c"kExtends".as_ptr()),
    Ptr::new(c"kImport".as_ptr()),
    Ptr::new(c"kPrivateName".as_ptr()),
    Ptr::new(c"kIllegal".as_ptr()),
    Ptr::new(c"kEscapedKeyword".as_ptr()),
    Ptr::new(c"kWhitespace".as_ptr()),
    Ptr::new(c"kUninitialized".as_ptr()),
    Ptr::new(c"kRegExpLiteral".as_ptr()),
]);

pub static TOKEN_STRING: rt::Const<[Ptr<i8>; TokenValue::NumTokens as usize]> = rt::Const::new([
    Ptr::null(),
    Ptr::null(),
    Ptr::new(c".".as_ptr()),
    Ptr::new(c"[".as_ptr()),
    Ptr::new(c"?.".as_ptr()),
    Ptr::new(c"(".as_ptr()),
    Ptr::new(c")".as_ptr()),
    Ptr::new(c"]".as_ptr()),
    Ptr::new(c"{".as_ptr()),
    Ptr::new(c":".as_ptr()),
    Ptr::new(c"...".as_ptr()),
    Ptr::new(c"?".as_ptr()),
    Ptr::new(c";".as_ptr()),
    Ptr::new(c"}".as_ptr()),
    Ptr::new(c"EOS".as_ptr()),
    Ptr::new(c"=>".as_ptr()),
    Ptr::new(c"=init".as_ptr()),
    Ptr::new(c"=".as_ptr()),
    Ptr::new(c"??=".as_ptr()),
    Ptr::new(c"||=".as_ptr()),
    Ptr::new(c"&&=".as_ptr()),
    Ptr::new(c"|=".as_ptr()),
    Ptr::new(c"^=".as_ptr()),
    Ptr::new(c"&=".as_ptr()),
    Ptr::new(c"<<=".as_ptr()),
    Ptr::new(c">>=".as_ptr()),
    Ptr::new(c">>>=".as_ptr()),
    Ptr::new(c"*=".as_ptr()),
    Ptr::new(c"/=".as_ptr()),
    Ptr::new(c"%=".as_ptr()),
    Ptr::new(c"**=".as_ptr()),
    Ptr::new(c"+=".as_ptr()),
    Ptr::new(c"-=".as_ptr()),
    Ptr::new(c",".as_ptr()),
    Ptr::new(c"??".as_ptr()),
    Ptr::new(c"||".as_ptr()),
    Ptr::new(c"&&".as_ptr()),
    Ptr::new(c"|".as_ptr()),
    Ptr::new(c"^".as_ptr()),
    Ptr::new(c"&".as_ptr()),
    Ptr::new(c"<<".as_ptr()),
    Ptr::new(c">>".as_ptr()),
    Ptr::new(c">>>".as_ptr()),
    Ptr::new(c"*".as_ptr()),
    Ptr::new(c"/".as_ptr()),
    Ptr::new(c"%".as_ptr()),
    Ptr::new(c"**".as_ptr()),
    Ptr::new(c"+".as_ptr()),
    Ptr::new(c"-".as_ptr()),
    Ptr::new(c"!".as_ptr()),
    Ptr::new(c"~".as_ptr()),
    Ptr::new(c"delete".as_ptr()),
    Ptr::new(c"typeof".as_ptr()),
    Ptr::new(c"void".as_ptr()),
    Ptr::new(c"++".as_ptr()),
    Ptr::new(c"--".as_ptr()),
    Ptr::new(c"==".as_ptr()),
    Ptr::new(c"===".as_ptr()),
    Ptr::new(c"!=".as_ptr()),
    Ptr::new(c"!==".as_ptr()),
    Ptr::new(c"<".as_ptr()),
    Ptr::new(c">".as_ptr()),
    Ptr::new(c"<=".as_ptr()),
    Ptr::new(c">=".as_ptr()),
    Ptr::new(c"instanceof".as_ptr()),
    Ptr::new(c"in".as_ptr()),
    Ptr::new(c"break".as_ptr()),
    Ptr::new(c"case".as_ptr()),
    Ptr::new(c"catch".as_ptr()),
    Ptr::new(c"continue".as_ptr()),
    Ptr::new(c"debugger".as_ptr()),
    Ptr::new(c"default".as_ptr()),
    Ptr::new(c"do".as_ptr()),
    Ptr::new(c"else".as_ptr()),
    Ptr::new(c"finally".as_ptr()),
    Ptr::new(c"for".as_ptr()),
    Ptr::new(c"function".as_ptr()),
    Ptr::new(c"if".as_ptr()),
    Ptr::new(c"new".as_ptr()),
    Ptr::new(c"return".as_ptr()),
    Ptr::new(c"switch".as_ptr()),
    Ptr::new(c"throw".as_ptr()),
    Ptr::new(c"try".as_ptr()),
    Ptr::new(c"var".as_ptr()),
    Ptr::new(c"while".as_ptr()),
    Ptr::new(c"with".as_ptr()),
    Ptr::new(c"this".as_ptr()),
    Ptr::new(c"null".as_ptr()),
    Ptr::new(c"true".as_ptr()),
    Ptr::new(c"false".as_ptr()),
    Ptr::null(),
    Ptr::null(),
    Ptr::null(),
    Ptr::null(),
    Ptr::new(c"super".as_ptr()),
    Ptr::null(),
    Ptr::new(c"get".as_ptr()),
    Ptr::new(c"set".as_ptr()),
    Ptr::new(c"using".as_ptr()),
    Ptr::new(c"of".as_ptr()),
    Ptr::new(c"accessor".as_ptr()),
    Ptr::new(c"async".as_ptr()),
    Ptr::new(c"await".as_ptr()),
    Ptr::new(c"yield".as_ptr()),
    Ptr::new(c"let".as_ptr()),
    Ptr::new(c"static".as_ptr()),
    Ptr::null(),
    Ptr::null(),
    Ptr::new(c"enum".as_ptr()),
    Ptr::new(c"class".as_ptr()),
    Ptr::new(c"const".as_ptr()),
    Ptr::new(c"export".as_ptr()),
    Ptr::new(c"extends".as_ptr()),
    Ptr::new(c"import".as_ptr()),
    Ptr::null(),
    Ptr::new(c"ILLEGAL".as_ptr()),
    Ptr::null(),
    Ptr::null(),
    Ptr::null(),
    Ptr::null(),
]);

pub static STRING_LENGTH: rt::Const<[u8; TokenValue::NumTokens as usize]> = rt::Const::new([
    0, 0, 1, 1, 2, 1, 1, 1, 1, 1, 3, 1, 1, 1, 3, 2, 5, 1, 3, 3, 3, 2, 2, 2, 3, 3, 4, 2, 2, 2, 3, 2, 2, 1, 2, 2, 2, 1,
    1, 1, 2, 2, 3, 1, 1, 1, 2, 1, 1, 1, 1, 6, 6, 4, 2, 2, 2, 3, 2, 3, 1, 1, 2, 2, 10, 2, 5, 4, 5, 8, 8, 7, 2, 4, 7, 3,
    8, 2, 3, 6, 6, 5, 3, 3, 5, 4, 4, 4, 4, 5, 0, 0, 0, 0, 5, 0, 3, 3, 5, 2, 8, 5, 5, 5, 3, 6, 0, 0, 4, 5, 5, 6, 7, 6,
    0, 7, 0, 0, 0, 0,
]);

/// precedence[0] for accept_IN == false, precedence[1] for accept_IN = true.
pub static TOKEN_PRECEDENCE: rt::Const<[[i8; TokenValue::NumTokens as usize]; 2]> = rt::Const::new([
    [
        if TokenValue::TemplateSpan as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::TemplateTail as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Period as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::LeftBracket as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::QuestionPeriod as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::LeftParen as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::RightParen as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::RightBracket as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::LeftBrace as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Colon as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Ellipsis as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Conditional as i32 == TokenValue::In as i32 { 0 } else { 3 },
        if TokenValue::Semicolon as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::RightBrace as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Eos as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Arrow as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Init as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::Assign as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignNullish as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignOr as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignAnd as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignBitOr as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignBitXor as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignBitAnd as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignShl as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignSar as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignShr as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignMul as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignDiv as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignMod as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignExp as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignAdd as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::AssignSub as i32 == TokenValue::In as i32 { 0 } else { 2 },
        if TokenValue::Comma as i32 == TokenValue::In as i32 { 0 } else { 1 },
        if TokenValue::Nullish as i32 == TokenValue::In as i32 { 0 } else { 3 },
        if TokenValue::Or as i32 == TokenValue::In as i32 { 0 } else { 4 },
        if TokenValue::And as i32 == TokenValue::In as i32 { 0 } else { 5 },
        if TokenValue::BitOr as i32 == TokenValue::In as i32 { 0 } else { 6 },
        if TokenValue::BitXor as i32 == TokenValue::In as i32 { 0 } else { 7 },
        if TokenValue::BitAnd as i32 == TokenValue::In as i32 { 0 } else { 8 },
        if TokenValue::Shl as i32 == TokenValue::In as i32 { 0 } else { 11 },
        if TokenValue::Sar as i32 == TokenValue::In as i32 { 0 } else { 11 },
        if TokenValue::Shr as i32 == TokenValue::In as i32 { 0 } else { 11 },
        if TokenValue::Mul as i32 == TokenValue::In as i32 { 0 } else { 13 },
        if TokenValue::Div as i32 == TokenValue::In as i32 { 0 } else { 13 },
        if TokenValue::Mod as i32 == TokenValue::In as i32 { 0 } else { 13 },
        if TokenValue::Exp as i32 == TokenValue::In as i32 { 0 } else { 14 },
        if TokenValue::Add as i32 == TokenValue::In as i32 { 0 } else { 12 },
        if TokenValue::Sub as i32 == TokenValue::In as i32 { 0 } else { 12 },
        if TokenValue::Not as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::BitNot as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Delete as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::TypeOf as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Void as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Inc as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Dec as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Eq as i32 == TokenValue::In as i32 { 0 } else { 9 },
        if TokenValue::EqStrict as i32 == TokenValue::In as i32 { 0 } else { 9 },
        if TokenValue::NotEq as i32 == TokenValue::In as i32 { 0 } else { 9 },
        if TokenValue::NotEqStrict as i32 == TokenValue::In as i32 { 0 } else { 9 },
        if TokenValue::LessThan as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::GreaterThan as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::LessThanEq as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::GreaterThanEq as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::InstanceOf as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::In as i32 == TokenValue::In as i32 { 0 } else { 10 },
        if TokenValue::Break as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Case as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Catch as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Continue as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Debugger as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Default as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Do as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Else as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Finally as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::For as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Function as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::If as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::New as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Return as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Switch as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Throw as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Try as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Var as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::While as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::With as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::This as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::NullLiteral as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::TrueLiteral as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::FalseLiteral as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Number as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Smi as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::BigInt as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::String as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Super as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Identifier as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Get as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Set as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Using as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Of as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Accessor as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Async as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Await as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Yield as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Let as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Static as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::FutureStrictReservedWord as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::EscapedStrictReservedWord as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Enum as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Class as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Const as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Export as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Extends as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Import as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::PrivateName as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Illegal as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::EscapedKeyword as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Whitespace as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::Uninitialized as i32 == TokenValue::In as i32 { 0 } else { 0 },
        if TokenValue::RegExpLiteral as i32 == TokenValue::In as i32 { 0 } else { 0 },
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 3, 4, 5,
        6, 7, 8, 11, 11, 11, 13, 13, 13, 14, 12, 12, 0, 0, 0, 0, 0, 0, 0, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
]);

pub static TOKEN_FLAGS: rt::Late<[u8; 120]> = rt::Late::zeroed();

pub unsafe fn start_token_flags() {
    *TOKEN_FLAGS.start().m() = [
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::TemplateSpan)
                || TokenValue::TemplateSpan == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::TemplateTail)
                || TokenValue::TemplateTail == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Period) || TokenValue::Period == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::LeftBracket) || TokenValue::LeftBracket == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::QuestionPeriod)
                || TokenValue::QuestionPeriod == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::LeftParen) || TokenValue::LeftParen == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::RightParen) || TokenValue::RightParen == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::RightBracket)
                || TokenValue::RightBracket == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::LeftBrace) || TokenValue::LeftBrace == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Colon) || TokenValue::Colon == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Ellipsis) || TokenValue::Ellipsis == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Conditional) || TokenValue::Conditional == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Semicolon) || TokenValue::Semicolon == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::RightBrace) || TokenValue::RightBrace == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Eos) || TokenValue::Eos == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Arrow) || TokenValue::Arrow == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Init) || TokenValue::Init == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Assign) || TokenValue::Assign == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignNullish)
                || TokenValue::AssignNullish == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignOr) || TokenValue::AssignOr == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignAnd) || TokenValue::AssignAnd == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignBitOr) || TokenValue::AssignBitOr == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignBitXor)
                || TokenValue::AssignBitXor == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignBitAnd)
                || TokenValue::AssignBitAnd == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignShl) || TokenValue::AssignShl == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignSar) || TokenValue::AssignSar == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignShr) || TokenValue::AssignShr == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignMul) || TokenValue::AssignMul == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignDiv) || TokenValue::AssignDiv == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignMod) || TokenValue::AssignMod == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignExp) || TokenValue::AssignExp == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignAdd) || TokenValue::AssignAdd == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::AssignSub) || TokenValue::AssignSub == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Comma) || TokenValue::Comma == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Nullish) || TokenValue::Nullish == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Or) || TokenValue::Or == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::And) || TokenValue::And == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::BitOr) || TokenValue::BitOr == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::BitXor) || TokenValue::BitXor == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::BitAnd) || TokenValue::BitAnd == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Shl) || TokenValue::Shl == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Sar) || TokenValue::Sar == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Shr) || TokenValue::Shr == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Mul) || TokenValue::Mul == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Div) || TokenValue::Div == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Mod) || TokenValue::Mod == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Exp) || TokenValue::Exp == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Add) || TokenValue::Add == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Sub) || TokenValue::Sub == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Not) || TokenValue::Not == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::BitNot) || TokenValue::BitNot == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Inc) || TokenValue::Inc == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Dec) || TokenValue::Dec == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Eq) || TokenValue::Eq == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::EqStrict) || TokenValue::EqStrict == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::NotEq) || TokenValue::NotEq == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::NotEqStrict) || TokenValue::NotEqStrict == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::LessThan) || TokenValue::LessThan == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::GreaterThan) || TokenValue::GreaterThan == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::LessThanEq) || TokenValue::LessThanEq == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::GreaterThanEq)
                || TokenValue::GreaterThanEq == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Number) || TokenValue::Number == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Smi) || TokenValue::Smi == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::BigInt) || TokenValue::BigInt == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::String) || TokenValue::String == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Identifier) || TokenValue::Identifier == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::FutureStrictReservedWord)
                || TokenValue::FutureStrictReservedWord == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::EscapedStrictReservedWord)
                || TokenValue::EscapedStrictReservedWord == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(true)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(true),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::PrivateName) || TokenValue::PrivateName == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Illegal) || TokenValue::Illegal == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::EscapedKeyword)
                || TokenValue::EscapedKeyword == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Whitespace) || TokenValue::Whitespace == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::Uninitialized)
                || TokenValue::Uninitialized == TokenValue::EscapedKeyword,
        ),
        BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(
            Token::is_any_identifier(TokenValue::RegExpLiteral)
                || TokenValue::RegExpLiteral == TokenValue::EscapedKeyword,
        ),
    ];
}
