// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-error.cc, src/regexp/regexp-error.h

use rt::{Place as _, Ptr, Text as _};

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

pub static ERROR_STRINGS: rt::Const<[Ptr<i8>; 34]> = rt::Const::new([
    Ptr::new(rt::EMPTY.as_ptr()),
    Ptr::new(c"Maximum call stack size exceeded".as_ptr()),
    Ptr::new(c"Stack overflow".as_ptr()),
    Ptr::new(c"Regular expression too large".as_ptr()),
    Ptr::new(c"Unterminated group".as_ptr()),
    Ptr::new(c"Unmatched ')'".as_ptr()),
    Ptr::new(c"\\ at end of pattern".as_ptr()),
    Ptr::new(c"Invalid property name".as_ptr()),
    Ptr::new(c"Invalid escape".as_ptr()),
    Ptr::new(c"Invalid decimal escape".as_ptr()),
    Ptr::new(c"Invalid Unicode escape".as_ptr()),
    Ptr::new(c"Nothing to repeat".as_ptr()),
    Ptr::new(c"Lone quantifier brackets".as_ptr()),
    Ptr::new(c"numbers out of order in {} quantifier".as_ptr()),
    Ptr::new(c"Incomplete quantifier".as_ptr()),
    Ptr::new(c"Invalid quantifier".as_ptr()),
    Ptr::new(c"Invalid group".as_ptr()),
    Ptr::new(c"Multiple dashes in flag group".as_ptr()),
    Ptr::new(c"Cannot be executed in linear time".as_ptr()),
    Ptr::new(c"Repeated flag in flag group".as_ptr()),
    Ptr::new(c"Invalid flag group".as_ptr()),
    Ptr::new(c"Too many captures".as_ptr()),
    Ptr::new(c"Invalid capture group name".as_ptr()),
    Ptr::new(c"Duplicate capture group name".as_ptr()),
    Ptr::new(c"Invalid named reference".as_ptr()),
    Ptr::new(c"Invalid named capture referenced".as_ptr()),
    Ptr::new(c"Invalid property name in character class".as_ptr()),
    Ptr::new(c"Invalid character class".as_ptr()),
    Ptr::new(c"Unterminated character class".as_ptr()),
    Ptr::new(c"Range out of order in character class".as_ptr()),
    Ptr::new(c"Invalid set operation in character class".as_ptr()),
    Ptr::new(c"Invalid character in character class".as_ptr()),
    Ptr::new(c"Negated character class may contain strings".as_ptr()),
    Ptr::new(c"Unsupported Bytecode".as_ptr()),
]);

// DCHECK_LT(error, Error::NumErrors);
pub unsafe fn error_string(error: Error) -> Ptr<i8> {
    *ERROR_STRINGS.p().cast::<Ptr<i8>>().offset(error as i32 as isize)
}
