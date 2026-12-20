// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/type-hints.cc, src/objects/type-hints.h

use crate::lib::ostream::{basic_ostream, print_str};

/// Type hints for an binary operation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperationHint {
    None,
    SignedSmall,
    SignedSmallInputs,
    AdditiveSafeInteger,
    Number,
    NumberOrOddball,
    String,
    StringOrStringWrapper,
    BigInt,
    BigInt64,
    Any,
}

/// Type hints for an compare operation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareOperationHint {
    None,
    SignedSmall,
    Number,
    NumberOrBoolean,
    NumberOrOddball,
    InternalizedString,
    String,
    Symbol,
    BigInt,
    BigInt64,
    Receiver,
    ReceiverOrNullOrUndefined,
    StringOrOddball,
    Any,
}

/// Type hints for for..in statements.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForInHint {
    None,
    EnumCacheKeysAndIndices,
    EnumCacheKeys,
    Any,
}

/// TODO(ishell): make it an enum class.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringAddFlags {
    /// Omit both parameter checks.
    STRING_ADD_CHECK_NONE,
    /// Convert parameters when check fails (instead of throwing an exception).
    STRING_ADD_CONVERT_LEFT,
    STRING_ADD_CONVERT_RIGHT,
}

pub trait PrintCompareOperationHint<T>: Sized {
    unsafe fn print_compare_operation_hint(os: *mut basic_ostream, hint: T) -> *mut basic_ostream;
}

pub unsafe fn print_binary_operation_hint(os: *mut basic_ostream, hint: BinaryOperationHint) -> *mut basic_ostream {
    match hint {
        BinaryOperationHint::None => print_str(os, c"None".as_ptr()),
        BinaryOperationHint::SignedSmall => print_str(os, c"SignedSmall".as_ptr()),
        BinaryOperationHint::SignedSmallInputs => print_str(os, c"SignedSmallInputs".as_ptr()),
        BinaryOperationHint::AdditiveSafeInteger => print_str(os, c"AdditiveSafeInteger".as_ptr()),
        BinaryOperationHint::Number => print_str(os, c"Number".as_ptr()),
        BinaryOperationHint::NumberOrOddball => print_str(os, c"NumberOrOddball".as_ptr()),
        BinaryOperationHint::String => print_str(os, c"String".as_ptr()),
        BinaryOperationHint::StringOrStringWrapper => print_str(os, c"StringOrStringWrapper".as_ptr()),
        BinaryOperationHint::BigInt => print_str(os, c"BigInt".as_ptr()),
        BinaryOperationHint::BigInt64 => print_str(os, c"BigInt64".as_ptr()),
        BinaryOperationHint::Any => print_str(os, c"Any".as_ptr()),
    }
}

impl PrintCompareOperationHint<BinaryOperationHint> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_compare_operation_hint(os: Self, hint: BinaryOperationHint) -> Self {
        print_binary_operation_hint(os, hint)
    }
}

pub unsafe fn print_compare_operation_hint(os: *mut basic_ostream, hint: CompareOperationHint) -> *mut basic_ostream {
    match hint {
        CompareOperationHint::None => print_str(os, c"None".as_ptr()),
        CompareOperationHint::SignedSmall => print_str(os, c"SignedSmall".as_ptr()),
        CompareOperationHint::Number => print_str(os, c"Number".as_ptr()),
        CompareOperationHint::NumberOrBoolean => print_str(os, c"NumberOrBoolean".as_ptr()),
        CompareOperationHint::NumberOrOddball => print_str(os, c"NumberOrOddball".as_ptr()),
        CompareOperationHint::InternalizedString => print_str(os, c"InternalizedString".as_ptr()),
        CompareOperationHint::String => print_str(os, c"String".as_ptr()),
        CompareOperationHint::Symbol => print_str(os, c"Symbol".as_ptr()),
        CompareOperationHint::BigInt => print_str(os, c"BigInt".as_ptr()),
        CompareOperationHint::BigInt64 => print_str(os, c"BigInt64".as_ptr()),
        CompareOperationHint::Receiver => print_str(os, c"Receiver".as_ptr()),
        CompareOperationHint::ReceiverOrNullOrUndefined => print_str(os, c"ReceiverOrNullOrUndefined".as_ptr()),
        CompareOperationHint::StringOrOddball => print_str(os, c"StringOrOddball".as_ptr()),
        CompareOperationHint::Any => print_str(os, c"Any".as_ptr()),
    }
}

impl PrintCompareOperationHint<CompareOperationHint> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_compare_operation_hint(os: Self, hint: CompareOperationHint) -> Self {
        print_compare_operation_hint(os, hint)
    }
}

pub unsafe fn print_for_in_hint(os: *mut basic_ostream, hint: ForInHint) -> *mut basic_ostream {
    match hint {
        ForInHint::None => print_str(os, c"None".as_ptr()),
        ForInHint::EnumCacheKeys => print_str(os, c"EnumCacheKeys".as_ptr()),
        ForInHint::EnumCacheKeysAndIndices => print_str(os, c"EnumCacheKeysAndIndices".as_ptr()),
        ForInHint::Any => print_str(os, c"Any".as_ptr()),
    }
}

pub unsafe fn print_string_add_flags(os: *mut basic_ostream, flags: *const StringAddFlags) -> *mut basic_ostream {
    match *flags {
        StringAddFlags::STRING_ADD_CHECK_NONE => print_str(os, c"CheckNone".as_ptr()),
        StringAddFlags::STRING_ADD_CONVERT_LEFT => print_str(os, c"ConvertLeft".as_ptr()),
        StringAddFlags::STRING_ADD_CONVERT_RIGHT => print_str(os, c"ConvertRight".as_ptr()),
    }
}
