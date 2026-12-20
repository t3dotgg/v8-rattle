// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-error.cc, src/regexp/regexp-error.h

pub static kErrorStrings: rt::Const<[*const i8; 34]> = rt::Const::new([
    rt::EMPTY.as_ptr(),
    c"Maximum call stack size exceeded".as_ptr(),
    c"Stack overflow".as_ptr(),
    c"Regular expression too large".as_ptr(),
    c"Unterminated group".as_ptr(),
    c"Unmatched ')'".as_ptr(),
    c"\\ at end of pattern".as_ptr(),
    c"Invalid property name".as_ptr(),
    c"Invalid escape".as_ptr(),
    c"Invalid decimal escape".as_ptr(),
    c"Invalid Unicode escape".as_ptr(),
    c"Nothing to repeat".as_ptr(),
    c"Lone quantifier brackets".as_ptr(),
    c"numbers out of order in {} quantifier".as_ptr(),
    c"Incomplete quantifier".as_ptr(),
    c"Invalid quantifier".as_ptr(),
    c"Invalid group".as_ptr(),
    c"Multiple dashes in flag group".as_ptr(),
    c"Cannot be executed in linear time".as_ptr(),
    c"Repeated flag in flag group".as_ptr(),
    c"Invalid flag group".as_ptr(),
    c"Too many captures".as_ptr(),
    c"Invalid capture group name".as_ptr(),
    c"Duplicate capture group name".as_ptr(),
    c"Invalid named reference".as_ptr(),
    c"Invalid named capture referenced".as_ptr(),
    c"Invalid property name in character class".as_ptr(),
    c"Invalid character class".as_ptr(),
    c"Unterminated character class".as_ptr(),
    c"Range out of order in character class".as_ptr(),
    c"Invalid set operation in character class".as_ptr(),
    c"Invalid character in character class".as_ptr(),
    c"Negated character class may contain strings".as_ptr(),
    c"Unsupported Bytecode".as_ptr(),
]);

pub unsafe fn ErrorString(error: Error) -> *const i8 {
    *(kErrorStrings.p() as *const *const i8).offset(error as i32 as isize)
}

pub type Error = u32;
pub mod error {
    pub const kNone: u32 = 0;
    pub const kStackOverflow: u32 = 1;
    pub const kAnalysisStackOverflow: u32 = 2;
    pub const kTooLarge: u32 = 3;
    pub const kUnterminatedGroup: u32 = 4;
    pub const kUnmatchedParen: u32 = 5;
    pub const kEscapeAtEndOfPattern: u32 = 6;
    pub const kInvalidPropertyName: u32 = 7;
    pub const kInvalidEscape: u32 = 8;
    pub const kInvalidDecimalEscape: u32 = 9;
    pub const kInvalidUnicodeEscape: u32 = 10;
    pub const kNothingToRepeat: u32 = 11;
    pub const kLoneQuantifierBrackets: u32 = 12;
    pub const kRangeOutOfOrder: u32 = 13;
    pub const kIncompleteQuantifier: u32 = 14;
    pub const kInvalidQuantifier: u32 = 15;
    pub const kInvalidGroup: u32 = 16;
    pub const kMultipleFlagDashes: u32 = 17;
    pub const kNotLinear: u32 = 18;
    pub const kRepeatedFlag: u32 = 19;
    pub const kInvalidFlagGroup: u32 = 20;
    pub const kTooManyCaptures: u32 = 21;
    pub const kInvalidCaptureGroupName: u32 = 22;
    pub const kDuplicateCaptureGroupName: u32 = 23;
    pub const kInvalidNamedReference: u32 = 24;
    pub const kInvalidNamedCaptureReference: u32 = 25;
    pub const kInvalidClassPropertyName: u32 = 26;
    pub const kInvalidCharacterClass: u32 = 27;
    pub const kUnterminatedCharacterClass: u32 = 28;
    pub const kOutOfOrderCharacterClass: u32 = 29;
    pub const kInvalidClassSetOperation: u32 = 30;
    pub const kInvalidCharacterInClass: u32 = 31;
    pub const kNegatedCharacterClassWithStrings: u32 = 32;
    pub const kUnsupportedBytecode: u32 = 33;
    pub const NumErrors: u32 = 34;
}

#[inline]
pub unsafe fn ErrorIsStackOverflow(error: Error) -> bool {
    error == error::kStackOverflow || error == error::kAnalysisStackOverflow || error == error::kTooLarge
}
