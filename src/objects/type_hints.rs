// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/type-hints.cc, src/objects/type-hints.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::js_operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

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

pub unsafe fn print_binary_operation_hint(os: Ptr<ostream>, hint: BinaryOperationHint) -> Ptr<ostream> {
    match hint {
        BinaryOperationHint::None => print_str(os, c"None".p()),
        BinaryOperationHint::SignedSmall => print_str(os, c"SignedSmall".p()),
        BinaryOperationHint::SignedSmallInputs => print_str(os, c"SignedSmallInputs".p()),
        BinaryOperationHint::AdditiveSafeInteger => print_str(os, c"AdditiveSafeInteger".p()),
        BinaryOperationHint::Number => print_str(os, c"Number".p()),
        BinaryOperationHint::NumberOrOddball => print_str(os, c"NumberOrOddball".p()),
        BinaryOperationHint::String => print_str(os, c"String".p()),
        BinaryOperationHint::StringOrStringWrapper => print_str(os, c"StringOrStringWrapper".p()),
        BinaryOperationHint::BigInt => print_str(os, c"BigInt".p()),
        BinaryOperationHint::BigInt64 => print_str(os, c"BigInt64".p()),
        BinaryOperationHint::Any => print_str(os, c"Any".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<BinaryOperationHint>: op_shl(os: Self, hint: BinaryOperationHint) -> Self = print_binary_operation_hint);

pub unsafe fn print_compare_operation_hint(os: Ptr<ostream>, hint: CompareOperationHint) -> Ptr<ostream> {
    match hint {
        CompareOperationHint::None => print_str(os, c"None".p()),
        CompareOperationHint::SignedSmall => print_str(os, c"SignedSmall".p()),
        CompareOperationHint::Number => print_str(os, c"Number".p()),
        CompareOperationHint::NumberOrBoolean => print_str(os, c"NumberOrBoolean".p()),
        CompareOperationHint::NumberOrOddball => print_str(os, c"NumberOrOddball".p()),
        CompareOperationHint::InternalizedString => print_str(os, c"InternalizedString".p()),
        CompareOperationHint::String => print_str(os, c"String".p()),
        CompareOperationHint::Symbol => print_str(os, c"Symbol".p()),
        CompareOperationHint::BigInt => print_str(os, c"BigInt".p()),
        CompareOperationHint::BigInt64 => print_str(os, c"BigInt64".p()),
        CompareOperationHint::Receiver => print_str(os, c"Receiver".p()),
        CompareOperationHint::ReceiverOrNullOrUndefined => print_str(os, c"ReceiverOrNullOrUndefined".p()),
        CompareOperationHint::StringOrOddball => print_str(os, c"StringOrOddball".p()),
        CompareOperationHint::Any => print_str(os, c"Any".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<CompareOperationHint>: op_shl(os: Self, hint: CompareOperationHint) -> Self = print_compare_operation_hint);

pub unsafe fn print_for_in_hint(os: Ptr<ostream>, hint: ForInHint) -> Ptr<ostream> {
    match hint {
        ForInHint::None => print_str(os, c"None".p()),
        ForInHint::EnumCacheKeys => print_str(os, c"EnumCacheKeys".p()),
        ForInHint::EnumCacheKeysAndIndices => print_str(os, c"EnumCacheKeysAndIndices".p()),
        ForInHint::Any => print_str(os, c"Any".p()),
    }
}

pub unsafe fn print_string_add_flags(os: Ptr<ostream>, flags: Ptr<StringAddFlags>) -> Ptr<ostream> {
    match *flags {
        StringAddFlags::STRING_ADD_CHECK_NONE => print_str(os, c"CheckNone".p()),
        StringAddFlags::STRING_ADD_CONVERT_LEFT => print_str(os, c"ConvertLeft".p()),
        StringAddFlags::STRING_ADD_CONVERT_RIGHT => print_str(os, c"ConvertRight".p()),
    }
}
