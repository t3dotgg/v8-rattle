// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-error.cc, src/regexp/regexp-error.h

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Error {
    None,
    StackOverflow,
    AnalysisStackOverflow,
    TooLarge,
    UnterminatedGroup,
    UnmatchedParen,
    EscapeAtEndOfPattern,
    InvalidPropertyName,
    InvalidEscape,
    InvalidDecimalEscape,
    InvalidUnicodeEscape,
    NothingToRepeat,
    LoneQuantifierBrackets,
    RangeOutOfOrder,
    IncompleteQuantifier,
    InvalidQuantifier,
    InvalidGroup,
    MultipleFlagDashes,
    NotLinear,
    RepeatedFlag,
    InvalidFlagGroup,
    TooManyCaptures,
    InvalidCaptureGroupName,
    DuplicateCaptureGroupName,
    InvalidNamedReference,
    InvalidNamedCaptureReference,
    InvalidClassPropertyName,
    InvalidCharacterClass,
    UnterminatedCharacterClass,
    OutOfOrderCharacterClass,
    InvalidClassSetOperation,
    InvalidCharacterInClass,
    NegatedCharacterClassWithStrings,
    UnsupportedBytecode,
    NumErrors,
}

#[inline]
pub unsafe fn error_is_stack_overflow(error: Error) -> bool {
    matches!(error, Error::StackOverflow | Error::AnalysisStackOverflow | Error::TooLarge)
}

pub static ERROR_STRINGS: rt::Const<[*const i8; 34]> = rt::Const::new([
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

// DCHECK_LT(error, Error::NumErrors);
pub unsafe fn error_string(error: Error) -> *const i8 {
    *(ERROR_STRINGS.p() as *const *const i8).offset(error as i32 as isize)
}
