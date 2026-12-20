// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/token.cc, src/parsing/token.h

use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8, base_kShift_185f4, base_kShift_41d33};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::common::globals::{LanguageMode, is_sloppy};

pub static Token_name_: rt::Const<[*const i8; Token::kNumTokens as usize]> = rt::Const::new([
    c"kTemplateSpan".as_ptr(),
    c"kTemplateTail".as_ptr(),
    c"kPeriod".as_ptr(),
    c"kLeftBracket".as_ptr(),
    c"kQuestionPeriod".as_ptr(),
    c"kLeftParen".as_ptr(),
    c"kRightParen".as_ptr(),
    c"kRightBracket".as_ptr(),
    c"kLeftBrace".as_ptr(),
    c"kColon".as_ptr(),
    c"kEllipsis".as_ptr(),
    c"kConditional".as_ptr(),
    c"kSemicolon".as_ptr(),
    c"kRightBrace".as_ptr(),
    c"kEos".as_ptr(),
    c"kArrow".as_ptr(),
    c"kInit".as_ptr(),
    c"kAssign".as_ptr(),
    c"kAssignNullish".as_ptr(),
    c"kAssignOr".as_ptr(),
    c"kAssignAnd".as_ptr(),
    c"kAssignBitOr".as_ptr(),
    c"kAssignBitXor".as_ptr(),
    c"kAssignBitAnd".as_ptr(),
    c"kAssignShl".as_ptr(),
    c"kAssignSar".as_ptr(),
    c"kAssignShr".as_ptr(),
    c"kAssignMul".as_ptr(),
    c"kAssignDiv".as_ptr(),
    c"kAssignMod".as_ptr(),
    c"kAssignExp".as_ptr(),
    c"kAssignAdd".as_ptr(),
    c"kAssignSub".as_ptr(),
    c"kComma".as_ptr(),
    c"kNullish".as_ptr(),
    c"kOr".as_ptr(),
    c"kAnd".as_ptr(),
    c"kBitOr".as_ptr(),
    c"kBitXor".as_ptr(),
    c"kBitAnd".as_ptr(),
    c"kShl".as_ptr(),
    c"kSar".as_ptr(),
    c"kShr".as_ptr(),
    c"kMul".as_ptr(),
    c"kDiv".as_ptr(),
    c"kMod".as_ptr(),
    c"kExp".as_ptr(),
    c"kAdd".as_ptr(),
    c"kSub".as_ptr(),
    c"kNot".as_ptr(),
    c"kBitNot".as_ptr(),
    c"kDelete".as_ptr(),
    c"kTypeOf".as_ptr(),
    c"kVoid".as_ptr(),
    c"kInc".as_ptr(),
    c"kDec".as_ptr(),
    c"kEq".as_ptr(),
    c"kEqStrict".as_ptr(),
    c"kNotEq".as_ptr(),
    c"kNotEqStrict".as_ptr(),
    c"kLessThan".as_ptr(),
    c"kGreaterThan".as_ptr(),
    c"kLessThanEq".as_ptr(),
    c"kGreaterThanEq".as_ptr(),
    c"kInstanceOf".as_ptr(),
    c"kIn".as_ptr(),
    c"kBreak".as_ptr(),
    c"kCase".as_ptr(),
    c"kCatch".as_ptr(),
    c"kContinue".as_ptr(),
    c"kDebugger".as_ptr(),
    c"kDefault".as_ptr(),
    c"kDo".as_ptr(),
    c"kElse".as_ptr(),
    c"kFinally".as_ptr(),
    c"kFor".as_ptr(),
    c"kFunction".as_ptr(),
    c"kIf".as_ptr(),
    c"kNew".as_ptr(),
    c"kReturn".as_ptr(),
    c"kSwitch".as_ptr(),
    c"kThrow".as_ptr(),
    c"kTry".as_ptr(),
    c"kVar".as_ptr(),
    c"kWhile".as_ptr(),
    c"kWith".as_ptr(),
    c"kThis".as_ptr(),
    c"kNullLiteral".as_ptr(),
    c"kTrueLiteral".as_ptr(),
    c"kFalseLiteral".as_ptr(),
    c"kNumber".as_ptr(),
    c"kSmi".as_ptr(),
    c"kBigInt".as_ptr(),
    c"kString".as_ptr(),
    c"kSuper".as_ptr(),
    c"kIdentifier".as_ptr(),
    c"kGet".as_ptr(),
    c"kSet".as_ptr(),
    c"kUsing".as_ptr(),
    c"kOf".as_ptr(),
    c"kAccessor".as_ptr(),
    c"kAsync".as_ptr(),
    c"kAwait".as_ptr(),
    c"kYield".as_ptr(),
    c"kLet".as_ptr(),
    c"kStatic".as_ptr(),
    c"kFutureStrictReservedWord".as_ptr(),
    c"kEscapedStrictReservedWord".as_ptr(),
    c"kEnum".as_ptr(),
    c"kClass".as_ptr(),
    c"kConst".as_ptr(),
    c"kExport".as_ptr(),
    c"kExtends".as_ptr(),
    c"kImport".as_ptr(),
    c"kPrivateName".as_ptr(),
    c"kIllegal".as_ptr(),
    c"kEscapedKeyword".as_ptr(),
    c"kWhitespace".as_ptr(),
    c"kUninitialized".as_ptr(),
    c"kRegExpLiteral".as_ptr(),
]);

pub static Token_string_: rt::Const<[*const i8; Token::kNumTokens as usize]> = rt::Const::new([
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    c".".as_ptr(),
    c"[".as_ptr(),
    c"?.".as_ptr(),
    c"(".as_ptr(),
    c")".as_ptr(),
    c"]".as_ptr(),
    c"{".as_ptr(),
    c":".as_ptr(),
    c"...".as_ptr(),
    c"?".as_ptr(),
    c";".as_ptr(),
    c"}".as_ptr(),
    c"EOS".as_ptr(),
    c"=>".as_ptr(),
    c"=init".as_ptr(),
    c"=".as_ptr(),
    c"??=".as_ptr(),
    c"||=".as_ptr(),
    c"&&=".as_ptr(),
    c"|=".as_ptr(),
    c"^=".as_ptr(),
    c"&=".as_ptr(),
    c"<<=".as_ptr(),
    c">>=".as_ptr(),
    c">>>=".as_ptr(),
    c"*=".as_ptr(),
    c"/=".as_ptr(),
    c"%=".as_ptr(),
    c"**=".as_ptr(),
    c"+=".as_ptr(),
    c"-=".as_ptr(),
    c",".as_ptr(),
    c"??".as_ptr(),
    c"||".as_ptr(),
    c"&&".as_ptr(),
    c"|".as_ptr(),
    c"^".as_ptr(),
    c"&".as_ptr(),
    c"<<".as_ptr(),
    c">>".as_ptr(),
    c">>>".as_ptr(),
    c"*".as_ptr(),
    c"/".as_ptr(),
    c"%".as_ptr(),
    c"**".as_ptr(),
    c"+".as_ptr(),
    c"-".as_ptr(),
    c"!".as_ptr(),
    c"~".as_ptr(),
    c"delete".as_ptr(),
    c"typeof".as_ptr(),
    c"void".as_ptr(),
    c"++".as_ptr(),
    c"--".as_ptr(),
    c"==".as_ptr(),
    c"===".as_ptr(),
    c"!=".as_ptr(),
    c"!==".as_ptr(),
    c"<".as_ptr(),
    c">".as_ptr(),
    c"<=".as_ptr(),
    c">=".as_ptr(),
    c"instanceof".as_ptr(),
    c"in".as_ptr(),
    c"break".as_ptr(),
    c"case".as_ptr(),
    c"catch".as_ptr(),
    c"continue".as_ptr(),
    c"debugger".as_ptr(),
    c"default".as_ptr(),
    c"do".as_ptr(),
    c"else".as_ptr(),
    c"finally".as_ptr(),
    c"for".as_ptr(),
    c"function".as_ptr(),
    c"if".as_ptr(),
    c"new".as_ptr(),
    c"return".as_ptr(),
    c"switch".as_ptr(),
    c"throw".as_ptr(),
    c"try".as_ptr(),
    c"var".as_ptr(),
    c"while".as_ptr(),
    c"with".as_ptr(),
    c"this".as_ptr(),
    c"null".as_ptr(),
    c"true".as_ptr(),
    c"false".as_ptr(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    c"super".as_ptr(),
    std::ptr::null::<i8>(),
    c"get".as_ptr(),
    c"set".as_ptr(),
    c"using".as_ptr(),
    c"of".as_ptr(),
    c"accessor".as_ptr(),
    c"async".as_ptr(),
    c"await".as_ptr(),
    c"yield".as_ptr(),
    c"let".as_ptr(),
    c"static".as_ptr(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    c"enum".as_ptr(),
    c"class".as_ptr(),
    c"const".as_ptr(),
    c"export".as_ptr(),
    c"extends".as_ptr(),
    c"import".as_ptr(),
    std::ptr::null::<i8>(),
    c"ILLEGAL".as_ptr(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
    std::ptr::null::<i8>(),
]);

pub static Token_string_length_: rt::Const<[u8; Token::kNumTokens as usize]> = rt::Const::new([
    0, 0, 1, 1, 2, 1, 1, 1, 1, 1, 3, 1, 1, 1, 3, 2, 5, 1, 3, 3, 3, 2, 2, 2, 3, 3, 4, 2, 2, 2, 3, 2, 2, 1, 2, 2, 2, 1,
    1, 1, 2, 2, 3, 1, 1, 1, 2, 1, 1, 1, 1, 6, 6, 4, 2, 2, 2, 3, 2, 3, 1, 1, 2, 2, 10, 2, 5, 4, 5, 8, 8, 7, 2, 4, 7, 3,
    8, 2, 3, 6, 6, 5, 3, 3, 5, 4, 4, 4, 4, 5, 0, 0, 0, 0, 5, 0, 3, 3, 5, 2, 8, 5, 5, 5, 3, 6, 0, 0, 4, 5, 5, 6, 7, 6,
    0, 7, 0, 0, 0, 0,
]);

/// precedence_[0] for accept_IN == false, precedence_[1] for accept_IN = true.
pub static Token_precedence_: rt::Const<[[i8; Token::kNumTokens as usize]; 2]> = rt::Const::new([
    [
        if Token::kTemplateSpan as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kTemplateTail as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kPeriod as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kLeftBracket as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kQuestionPeriod as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kLeftParen as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kRightParen as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kRightBracket as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kLeftBrace as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kColon as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEllipsis as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kConditional as i32 == Token::kIn as i32 { 0 } else { 3 },
        if Token::kSemicolon as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kRightBrace as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEos as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kArrow as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kInit as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssign as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignNullish as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignOr as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignAnd as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignBitOr as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignBitXor as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignBitAnd as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignShl as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignSar as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignShr as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignMul as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignDiv as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignMod as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignExp as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignAdd as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kAssignSub as i32 == Token::kIn as i32 { 0 } else { 2 },
        if Token::kComma as i32 == Token::kIn as i32 { 0 } else { 1 },
        if Token::kNullish as i32 == Token::kIn as i32 { 0 } else { 3 },
        if Token::kOr as i32 == Token::kIn as i32 { 0 } else { 4 },
        if Token::kAnd as i32 == Token::kIn as i32 { 0 } else { 5 },
        if Token::kBitOr as i32 == Token::kIn as i32 { 0 } else { 6 },
        if Token::kBitXor as i32 == Token::kIn as i32 { 0 } else { 7 },
        if Token::kBitAnd as i32 == Token::kIn as i32 { 0 } else { 8 },
        if Token::kShl as i32 == Token::kIn as i32 { 0 } else { 11 },
        if Token::kSar as i32 == Token::kIn as i32 { 0 } else { 11 },
        if Token::kShr as i32 == Token::kIn as i32 { 0 } else { 11 },
        if Token::kMul as i32 == Token::kIn as i32 { 0 } else { 13 },
        if Token::kDiv as i32 == Token::kIn as i32 { 0 } else { 13 },
        if Token::kMod as i32 == Token::kIn as i32 { 0 } else { 13 },
        if Token::kExp as i32 == Token::kIn as i32 { 0 } else { 14 },
        if Token::kAdd as i32 == Token::kIn as i32 { 0 } else { 12 },
        if Token::kSub as i32 == Token::kIn as i32 { 0 } else { 12 },
        if Token::kNot as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kBitNot as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kDelete as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kTypeOf as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kVoid as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kInc as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kDec as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEq as i32 == Token::kIn as i32 { 0 } else { 9 },
        if Token::kEqStrict as i32 == Token::kIn as i32 { 0 } else { 9 },
        if Token::kNotEq as i32 == Token::kIn as i32 { 0 } else { 9 },
        if Token::kNotEqStrict as i32 == Token::kIn as i32 { 0 } else { 9 },
        if Token::kLessThan as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kGreaterThan as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kLessThanEq as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kGreaterThanEq as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kInstanceOf as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kIn as i32 == Token::kIn as i32 { 0 } else { 10 },
        if Token::kBreak as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kCase as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kCatch as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kContinue as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kDebugger as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kDefault as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kDo as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kElse as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kFinally as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kFor as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kFunction as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kIf as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kNew as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kReturn as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kSwitch as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kThrow as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kTry as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kVar as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kWhile as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kWith as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kThis as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kNullLiteral as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kTrueLiteral as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kFalseLiteral as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kNumber as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kSmi as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kBigInt as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kString as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kSuper as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kIdentifier as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kGet as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kSet as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kUsing as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kOf as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kAccessor as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kAsync as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kAwait as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kYield as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kLet as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kStatic as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kFutureStrictReservedWord as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEscapedStrictReservedWord as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEnum as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kClass as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kConst as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kExport as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kExtends as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kImport as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kPrivateName as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kIllegal as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kEscapedKeyword as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kWhitespace as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kUninitialized as i32 == Token::kIn as i32 { 0 } else { 0 },
        if Token::kRegExpLiteral as i32 == Token::kIn as i32 { 0 } else { 0 },
    ],
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 3, 4, 5,
        6, 7, 8, 11, 11, 11, 13, 13, 13, 14, 12, 12, 0, 0, 0, 0, 0, 0, 0, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
]);

pub static Token_token_flags: rt::Late<[u8; 120]> = rt::Late::zeroed();

pub unsafe fn start_Token_token_flags() {
    *Token_token_flags.start() = [
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kTemplateSpan) || Token::kTemplateSpan == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kTemplateTail) || Token::kTemplateTail == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kPeriod) || Token::kPeriod == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kLeftBracket) || Token::kLeftBracket == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kQuestionPeriod) || Token::kQuestionPeriod == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kLeftParen) || Token::kLeftParen == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kRightParen) || Token::kRightParen == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kRightBracket) || Token::kRightBracket == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kLeftBrace) || Token::kLeftBrace == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kColon) || Token::kColon == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEllipsis) || Token::kEllipsis == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kConditional) || Token::kConditional == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kSemicolon) || Token::kSemicolon == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kRightBrace) || Token::kRightBrace == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEos) || Token::kEos == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kArrow) || Token::kArrow == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kInit) || Token::kInit == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssign) || Token::kAssign == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignNullish) || Token::kAssignNullish == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignOr) || Token::kAssignOr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignAnd) || Token::kAssignAnd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignBitOr) || Token::kAssignBitOr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignBitXor) || Token::kAssignBitXor == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignBitAnd) || Token::kAssignBitAnd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignShl) || Token::kAssignShl == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignSar) || Token::kAssignSar == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignShr) || Token::kAssignShr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignMul) || Token::kAssignMul == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignDiv) || Token::kAssignDiv == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignMod) || Token::kAssignMod == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignExp) || Token::kAssignExp == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignAdd) || Token::kAssignAdd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAssignSub) || Token::kAssignSub == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kComma) || Token::kComma == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kNullish) || Token::kNullish == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kOr) || Token::kOr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAnd) || Token::kAnd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kBitOr) || Token::kBitOr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kBitXor) || Token::kBitXor == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kBitAnd) || Token::kBitAnd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kShl) || Token::kShl == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kSar) || Token::kSar == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kShr) || Token::kShr == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kMul) || Token::kMul == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kDiv) || Token::kDiv == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kMod) || Token::kMod == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kExp) || Token::kExp == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kAdd) || Token::kAdd == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kSub) || Token::kSub == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kNot) || Token::kNot == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kBitNot) || Token::kBitNot == Token::kEscapedKeyword,
        ),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kInc) || Token::kInc == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kDec) || Token::kDec == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEq) || Token::kEq == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEqStrict) || Token::kEqStrict == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kNotEq) || Token::kNotEq == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kNotEqStrict) || Token::kNotEqStrict == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kLessThan) || Token::kLessThan == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kGreaterThan) || Token::kGreaterThan == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kLessThanEq) || Token::kLessThanEq == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kGreaterThanEq) || Token::kGreaterThanEq == Token::kEscapedKeyword,
        ),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kNumber) || Token::kNumber == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kSmi) || Token::kSmi == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kBigInt) || Token::kBigInt == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kString) || Token::kString == Token::kEscapedKeyword,
        ),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kIdentifier) || Token::kIdentifier == Token::kEscapedKeyword,
        ),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kFutureStrictReservedWord)
                || Token::kFutureStrictReservedWord == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEscapedStrictReservedWord)
                || Token::kEscapedStrictReservedWord == Token::kEscapedKeyword,
        ),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(true)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(true),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kPrivateName) || Token::kPrivateName == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kIllegal) || Token::kIllegal == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kEscapedKeyword) || Token::kEscapedKeyword == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kWhitespace) || Token::kWhitespace == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kUninitialized) || Token::kUninitialized == Token::kEscapedKeyword,
        ),
        BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(
            Token::IsAnyIdentifier(Token::kRegExpLiteral) || Token::kRegExpLiteral == Token::kEscapedKeyword,
        ),
    ];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub _empty: u8,
}

// All token values.

pub type Token_Value = u8;
impl Token {
    pub const kTemplateSpan: Token_Value = 0;
    pub const kTemplateTail: Token_Value = 1;
    pub const kPeriod: Token_Value = 2;
    pub const kLeftBracket: Token_Value = 3;
    pub const kQuestionPeriod: Token_Value = 4;
    pub const kLeftParen: Token_Value = 5;
    pub const kRightParen: Token_Value = 6;
    pub const kRightBracket: Token_Value = 7;
    pub const kLeftBrace: Token_Value = 8;
    pub const kColon: Token_Value = 9;
    pub const kEllipsis: Token_Value = 10;
    pub const kConditional: Token_Value = 11;
    pub const kSemicolon: Token_Value = 12;
    pub const kRightBrace: Token_Value = 13;
    pub const kEos: Token_Value = 14;
    pub const kArrow: Token_Value = 15;
    pub const kInit: Token_Value = 16;
    pub const kAssign: Token_Value = 17;
    pub const kAssignNullish: Token_Value = 18;
    pub const kAssignOr: Token_Value = 19;
    pub const kAssignAnd: Token_Value = 20;
    pub const kAssignBitOr: Token_Value = 21;
    pub const kAssignBitXor: Token_Value = 22;
    pub const kAssignBitAnd: Token_Value = 23;
    pub const kAssignShl: Token_Value = 24;
    pub const kAssignSar: Token_Value = 25;
    pub const kAssignShr: Token_Value = 26;
    pub const kAssignMul: Token_Value = 27;
    pub const kAssignDiv: Token_Value = 28;
    pub const kAssignMod: Token_Value = 29;
    pub const kAssignExp: Token_Value = 30;
    pub const kAssignAdd: Token_Value = 31;
    pub const kAssignSub: Token_Value = 32;
    pub const kComma: Token_Value = 33;
    pub const kNullish: Token_Value = 34;
    pub const kOr: Token_Value = 35;
    pub const kAnd: Token_Value = 36;
    pub const kBitOr: Token_Value = 37;
    pub const kBitXor: Token_Value = 38;
    pub const kBitAnd: Token_Value = 39;
    pub const kShl: Token_Value = 40;
    pub const kSar: Token_Value = 41;
    pub const kShr: Token_Value = 42;
    pub const kMul: Token_Value = 43;
    pub const kDiv: Token_Value = 44;
    pub const kMod: Token_Value = 45;
    pub const kExp: Token_Value = 46;
    pub const kAdd: Token_Value = 47;
    pub const kSub: Token_Value = 48;
    pub const kNot: Token_Value = 49;
    pub const kBitNot: Token_Value = 50;
    pub const kDelete: Token_Value = 51;
    pub const kTypeOf: Token_Value = 52;
    pub const kVoid: Token_Value = 53;
    pub const kInc: Token_Value = 54;
    pub const kDec: Token_Value = 55;
    pub const kEq: Token_Value = 56;
    pub const kEqStrict: Token_Value = 57;
    pub const kNotEq: Token_Value = 58;
    pub const kNotEqStrict: Token_Value = 59;
    pub const kLessThan: Token_Value = 60;
    pub const kGreaterThan: Token_Value = 61;
    pub const kLessThanEq: Token_Value = 62;
    pub const kGreaterThanEq: Token_Value = 63;
    pub const kInstanceOf: Token_Value = 64;
    pub const kIn: Token_Value = 65;
    pub const kBreak: Token_Value = 66;
    pub const kCase: Token_Value = 67;
    pub const kCatch: Token_Value = 68;
    pub const kContinue: Token_Value = 69;
    pub const kDebugger: Token_Value = 70;
    pub const kDefault: Token_Value = 71;
    pub const kDo: Token_Value = 72;
    pub const kElse: Token_Value = 73;
    pub const kFinally: Token_Value = 74;
    pub const kFor: Token_Value = 75;
    pub const kFunction: Token_Value = 76;
    pub const kIf: Token_Value = 77;
    pub const kNew: Token_Value = 78;
    pub const kReturn: Token_Value = 79;
    pub const kSwitch: Token_Value = 80;
    pub const kThrow: Token_Value = 81;
    pub const kTry: Token_Value = 82;
    pub const kVar: Token_Value = 83;
    pub const kWhile: Token_Value = 84;
    pub const kWith: Token_Value = 85;
    pub const kThis: Token_Value = 86;
    pub const kNullLiteral: Token_Value = 87;
    pub const kTrueLiteral: Token_Value = 88;
    pub const kFalseLiteral: Token_Value = 89;
    pub const kNumber: Token_Value = 90;
    pub const kSmi: Token_Value = 91;
    pub const kBigInt: Token_Value = 92;
    pub const kString: Token_Value = 93;
    pub const kSuper: Token_Value = 94;
    pub const kIdentifier: Token_Value = 95;
    pub const kGet: Token_Value = 96;
    pub const kSet: Token_Value = 97;
    pub const kUsing: Token_Value = 98;
    pub const kOf: Token_Value = 99;
    pub const kAccessor: Token_Value = 100;
    pub const kAsync: Token_Value = 101;
    pub const kAwait: Token_Value = 102;
    pub const kYield: Token_Value = 103;
    pub const kLet: Token_Value = 104;
    pub const kStatic: Token_Value = 105;
    pub const kFutureStrictReservedWord: Token_Value = 106;
    pub const kEscapedStrictReservedWord: Token_Value = 107;
    pub const kEnum: Token_Value = 108;
    pub const kClass: Token_Value = 109;
    pub const kConst: Token_Value = 110;
    pub const kExport: Token_Value = 111;
    pub const kExtends: Token_Value = 112;
    pub const kImport: Token_Value = 113;
    pub const kPrivateName: Token_Value = 114;
    pub const kIllegal: Token_Value = 115;
    pub const kEscapedKeyword: Token_Value = 116;
    pub const kWhitespace: Token_Value = 117;
    pub const kUninitialized: Token_Value = 118;
    pub const kRegExpLiteral: Token_Value = 119;
    pub const kNumTokens: Token_Value = 120;

    /// Returns a string corresponding to the C++ token name
    /// (e.g. "kLessThan" for the token kLessThan).
    #[inline]
    pub unsafe fn Name(token: Token_Value) -> *const i8 {
        *(Token_name_.p() as *const *const i8).offset(token as isize)
    }

    #[inline]
    pub unsafe fn IsPropertyName(token: Token_Value) -> bool {
        BitField_bool_1_1_u8::base_decode_u8_9a98b::<{ BitField_bool_1_1_u8::base_kMask_66d35 }>(
            *(Token_token_flags.p() as *const u8).offset(token as isize),
        )
    }

    #[inline(always)]
    pub unsafe fn IsValidIdentifier(
        token: Token_Value,
        language_mode: LanguageMode,
        is_generator: bool,
        disallow_await: bool,
    ) -> bool {
        if base_IsInRange_T_T_T_20_971a3(token, Self::kIdentifier, Self::kAsync) {
            return true;
        }
        if token == Self::kAwait {
            return !disallow_await;
        }
        if token == Self::kYield {
            return !is_generator && is_sloppy(language_mode);
        }
        Self::IsStrictReservedWord(token) && is_sloppy(language_mode)
    }

    #[inline]
    pub unsafe fn IsCallable(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kSuper, Self::kEscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn IsAutoSemicolon(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kSemicolon, Self::kEos)
    }

    #[inline]
    pub unsafe fn IsAnyIdentifier(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kIdentifier, Self::kEscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn IsStrictReservedWord(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kYield, Self::kEscapedStrictReservedWord)
    }

    #[inline]
    pub unsafe fn IsLiteral(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kNullLiteral, Self::kString)
    }

    #[inline]
    pub unsafe fn IsTemplate(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kTemplateSpan, Self::kTemplateTail)
    }

    #[inline]
    pub unsafe fn IsMember(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kTemplateSpan, Self::kLeftBracket)
    }

    #[inline]
    pub unsafe fn IsProperty(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kPeriod, Self::kLeftBracket)
    }

    #[inline]
    pub unsafe fn IsPropertyOrCall(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kTemplateSpan, Self::kLeftParen)
    }

    #[inline]
    pub unsafe fn IsArrowOrAssignmentOp(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kArrow, Self::kAssignSub)
    }

    #[inline]
    pub unsafe fn IsAssignmentOp(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kInit, Self::kAssignSub)
    }

    #[inline]
    pub unsafe fn IsLogicalAssignmentOp(token: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(token, Self::kAssignNullish, Self::kAssignAnd)
    }

    #[inline]
    pub unsafe fn IsBinaryOp(op: Token_Value) -> bool { base_IsInRange_T_T_T_20_971a3(op, Self::kComma, Self::kSub) }

    #[inline]
    pub unsafe fn IsCompareOp(op: Token_Value) -> bool { base_IsInRange_T_T_T_20_971a3(op, Self::kEq, Self::kIn) }

    #[inline]
    pub unsafe fn IsOrderedRelationalCompareOp(op: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(op, Self::kLessThan, Self::kGreaterThanEq)
    }

    #[inline]
    pub unsafe fn IsEqualityOp(op: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(op, Self::kEq, Self::kEqStrict)
    }

    #[inline]
    pub unsafe fn BinaryOpForAssignment(op: Token_Value) -> Token_Value {
        let result = op.wrapping_sub(Self::kAssignNullish).wrapping_add(Self::kNullish);
        result
    }

    #[inline]
    pub unsafe fn IsBitOp(op: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(op, Self::kBitOr, Self::kShr) || op == Self::kBitNot
    }

    #[inline]
    pub unsafe fn IsUnaryOp(op: Token_Value) -> bool { base_IsInRange_T_T_T_20_971a3(op, Self::kAdd, Self::kVoid) }

    #[inline]
    pub unsafe fn IsCountOp(op: Token_Value) -> bool { base_IsInRange_T_T_T_20_971a3(op, Self::kInc, Self::kDec) }

    #[inline]
    pub unsafe fn IsUnaryOrCountOp(op: Token_Value) -> bool {
        base_IsInRange_T_T_T_20_971a3(op, Self::kAdd, Self::kDec)
    }

    #[inline]
    pub unsafe fn IsShiftOp(op: Token_Value) -> bool { base_IsInRange_T_T_T_20_971a3(op, Self::kShl, Self::kShr) }

    /// Returns a string corresponding to the JS token string
    /// (.e., "<" for the token kLessThan) or nullptr if the token doesn't
    /// have a (unique) string (e.g. a kIdentifier).
    #[inline]
    pub unsafe fn String_(token: Token_Value) -> *const i8 {
        *(Token_string_.p() as *const *const i8).offset(token as isize)
    }

    /// Returns the precedence > 0 for binary and compare
    /// operators; returns 0 otherwise.
    #[inline]
    pub unsafe fn Precedence(token: Token_Value, accept_IN: bool) -> i32 {
        *((Token_precedence_.p() as *const [i8; 120]).offset(accept_IN as isize) as *const i8).offset(token as isize)
            as i32
    }
}
