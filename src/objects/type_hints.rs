// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/type-hints.cc, src/objects/type-hints.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

pub unsafe fn op_shl_BinaryOperationHint(os: *mut ostream, hint: BinaryOperationHint) -> *mut ostream {
    match hint {
        binary_operation_hint::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        binary_operation_hint::kSignedSmall => return op_shl_char_traits_i8_i8_ptr(os, c"SignedSmall".as_ptr()),
        binary_operation_hint::kSignedSmallInputs => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SignedSmallInputs".as_ptr());
        }
        binary_operation_hint::kAdditiveSafeInteger => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AdditiveSafeInteger".as_ptr());
        }
        binary_operation_hint::kNumber => return op_shl_char_traits_i8_i8_ptr(os, c"Number".as_ptr()),
        binary_operation_hint::kNumberOrOddball => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NumberOrOddball".as_ptr());
        }
        binary_operation_hint::kString => return op_shl_char_traits_i8_i8_ptr(os, c"String".as_ptr()),
        binary_operation_hint::kStringOrStringWrapper => {
            return op_shl_char_traits_i8_i8_ptr(os, c"StringOrStringWrapper".as_ptr());
        }
        binary_operation_hint::kBigInt => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt".as_ptr()),
        binary_operation_hint::kBigInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt64".as_ptr()),
        binary_operation_hint::kAny => return op_shl_char_traits_i8_i8_ptr(os, c"Any".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_CompareOperationHint(os: *mut ostream, hint: CompareOperationHint) -> *mut ostream {
    match hint {
        compare_operation_hint::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        compare_operation_hint::kSignedSmall => return op_shl_char_traits_i8_i8_ptr(os, c"SignedSmall".as_ptr()),
        compare_operation_hint::kNumber => return op_shl_char_traits_i8_i8_ptr(os, c"Number".as_ptr()),
        compare_operation_hint::kNumberOrBoolean => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NumberOrBoolean".as_ptr());
        }
        compare_operation_hint::kNumberOrOddball => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NumberOrOddball".as_ptr());
        }
        compare_operation_hint::kInternalizedString => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InternalizedString".as_ptr());
        }
        compare_operation_hint::kString => return op_shl_char_traits_i8_i8_ptr(os, c"String".as_ptr()),
        compare_operation_hint::kSymbol => return op_shl_char_traits_i8_i8_ptr(os, c"Symbol".as_ptr()),
        compare_operation_hint::kBigInt => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt".as_ptr()),
        compare_operation_hint::kBigInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"BigInt64".as_ptr()),
        compare_operation_hint::kReceiver => return op_shl_char_traits_i8_i8_ptr(os, c"Receiver".as_ptr()),
        compare_operation_hint::kReceiverOrNullOrUndefined => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ReceiverOrNullOrUndefined".as_ptr());
        }
        compare_operation_hint::kStringOrOddball => {
            return op_shl_char_traits_i8_i8_ptr(os, c"StringOrOddball".as_ptr());
        }
        compare_operation_hint::kAny => return op_shl_char_traits_i8_i8_ptr(os, c"Any".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, hint: ForInHint) -> *mut ostream {
    match hint {
        for_in_hint::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        for_in_hint::kEnumCacheKeys => return op_shl_char_traits_i8_i8_ptr(os, c"EnumCacheKeys".as_ptr()),
        for_in_hint::kEnumCacheKeysAndIndices => {
            return op_shl_char_traits_i8_i8_ptr(os, c"EnumCacheKeysAndIndices".as_ptr());
        }
        for_in_hint::kAny => return op_shl_char_traits_i8_i8_ptr(os, c"Any".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_StringAddFlags_ref(os: *mut ostream, flags: *const StringAddFlags) -> *mut ostream {
    match *flags {
        STRING_ADD_CHECK_NONE => return op_shl_char_traits_i8_i8_ptr(os, c"CheckNone".as_ptr()),
        STRING_ADD_CONVERT_LEFT => return op_shl_char_traits_i8_i8_ptr(os, c"ConvertLeft".as_ptr()),
        STRING_ADD_CONVERT_RIGHT => return op_shl_char_traits_i8_i8_ptr(os, c"ConvertRight".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Type hints for an binary operation.
pub type BinaryOperationHint = u8;
pub mod binary_operation_hint {
    pub const kNone: u8 = 0;
    pub const kSignedSmall: u8 = 1;
    pub const kSignedSmallInputs: u8 = 2;
    pub const kAdditiveSafeInteger: u8 = 3;
    pub const kNumber: u8 = 4;
    pub const kNumberOrOddball: u8 = 5;
    pub const kString: u8 = 6;
    pub const kStringOrStringWrapper: u8 = 7;
    pub const kBigInt: u8 = 8;
    pub const kBigInt64: u8 = 9;
    pub const kAny: u8 = 10;
}

/// Type hints for an compare operation.
pub type CompareOperationHint = u8;
pub mod compare_operation_hint {
    pub const kNone: u8 = 0;
    pub const kSignedSmall: u8 = 1;
    pub const kNumber: u8 = 2;
    pub const kNumberOrBoolean: u8 = 3;
    pub const kNumberOrOddball: u8 = 4;
    pub const kInternalizedString: u8 = 5;
    pub const kString: u8 = 6;
    pub const kSymbol: u8 = 7;
    pub const kBigInt: u8 = 8;
    pub const kBigInt64: u8 = 9;
    pub const kReceiver: u8 = 10;
    pub const kReceiverOrNullOrUndefined: u8 = 11;
    pub const kStringOrOddball: u8 = 12;
    pub const kAny: u8 = 13;
}

/// Type hints for for..in statements.
pub type ForInHint = u8;
pub mod for_in_hint {
    pub const kNone: u8 = 0;
    pub const kEnumCacheKeysAndIndices: u8 = 1;
    pub const kEnumCacheKeys: u8 = 2;
    pub const kAny: u8 = 3;
}

/// TODO(ishell): make it an enum class.
pub type StringAddFlags = u32;
/// Omit both parameter checks.
pub const STRING_ADD_CHECK_NONE: StringAddFlags = 0;
/// Convert parameters when check fails (instead of throwing an exception).
pub const STRING_ADD_CONVERT_LEFT: StringAddFlags = 1;
pub const STRING_ADD_CONVERT_RIGHT: StringAddFlags = 2;
