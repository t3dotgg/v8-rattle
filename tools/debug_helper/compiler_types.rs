// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/compiler-types.cc

use crate::src::compiler::turbofan_types::BitsetType;
use rt::{Place as _, Ptr, Text as _};

#[unsafe(export_name = "_v8_debug_helper_BitsetName")]
pub unsafe extern "C" fn _v8_debug_helper_bitset_name_c(p0: usize) -> *const i8 {
    _v8_debug_helper_bitset_name(p0).raw()
}

pub unsafe fn _v8_debug_helper_bitset_name(payload: usize) -> Ptr<i8> {
    // Check if payload is a bitset and return the bitset type.
    // This line is duplicating the logic from Type::is_bitset.
    let is_bit_set = (payload & 1) != 0;
    if !is_bit_set {
        return Ptr::null();
    }
    let bits = payload ^ 1;
    match bits {
        BitsetType::NONE => c"None".p(),
        BitsetType::NEGATIVE31 => c"Negative31".p(),
        BitsetType::NULL => c"Null".p(),
        BitsetType::UNDEFINED => c"Undefined".p(),
        BitsetType::BOOLEAN => c"Boolean".p(),
        BitsetType::UNSIGNED30 => c"Unsigned30".p(),
        BitsetType::MINUS_ZERO => c"MinusZero".p(),
        BitsetType::NAN => c"NaN".p(),
        BitsetType::SYMBOL => c"Symbol".p(),
        BitsetType::INTERNALIZED_STRING => c"InternalizedString".p(),
        BitsetType::OTHER_CALLABLE => c"OtherCallable".p(),
        BitsetType::OTHER_OBJECT => c"OtherObject".p(),
        BitsetType::OTHER_UNDETECTABLE => c"OtherUndetectable".p(),
        BitsetType::CALLABLE_PROXY => c"CallableProxy".p(),
        BitsetType::OTHER_PROXY => c"OtherProxy".p(),
        BitsetType::CALLABLE_FUNCTION => c"CallableFunction".p(),
        BitsetType::CLASS_CONSTRUCTOR => c"ClassConstructor".p(),
        BitsetType::BOUND_FUNCTION => c"BoundFunction".p(),
        BitsetType::OTHER_INTERNAL => c"OtherInternal".p(),
        BitsetType::EXTERNAL_POINTER => c"ExternalPointer".p(),
        BitsetType::ARRAY => c"Array".p(),
        BitsetType::UNSIGNED_BIGINT63 => c"UnsignedBigInt63".p(),
        BitsetType::OTHER_UNSIGNED_BIGINT64 => c"OtherUnsignedBigInt64".p(),
        BitsetType::NEGATIVE_BIGINT63 => c"NegativeBigInt63".p(),
        BitsetType::OTHER_BIGINT => c"OtherBigInt".p(),
        BitsetType::WASM_OBJECT => c"WasmObject".p(),
        BitsetType::SANDBOXED_POINTER => c"SandboxedPointer".p(),
        BitsetType::MACHINE => c"Machine".p(),
        BitsetType::HOLE => c"Hole".p(),
        BitsetType::STRING_WRAPPER => c"StringWrapper".p(),
        BitsetType::TYPED_ARRAY => c"TypedArray".p(),
        BitsetType::SIGNED31 => c"Signed31".p(),
        BitsetType::SIGNED32 => c"Signed32".p(),
        BitsetType::SIGNED32_OR_MINUS_ZERO => c"Signed32OrMinusZero".p(),
        BitsetType::SIGNED32_OR_MINUS_ZERO_OR_NAN => c"Signed32OrMinusZeroOrNaN".p(),
        BitsetType::NEGATIVE32 => c"Negative32".p(),
        BitsetType::UNSIGNED31 => c"Unsigned31".p(),
        BitsetType::UNSIGNED32 => c"Unsigned32".p(),
        BitsetType::UNSIGNED32_OR_MINUS_ZERO => c"Unsigned32OrMinusZero".p(),
        BitsetType::UNSIGNED32_OR_MINUS_ZERO_OR_NAN => c"Unsigned32OrMinusZeroOrNaN".p(),
        BitsetType::INTEGRAL32 => c"Integral32".p(),
        BitsetType::INTEGRAL32_OR_MINUS_ZERO => c"Integral32OrMinusZero".p(),
        BitsetType::INTEGRAL32_OR_MINUS_ZERO_OR_NAN => c"Integral32OrMinusZeroOrNaN".p(),
        BitsetType::PLAIN_NUMBER => c"PlainNumber".p(),
        BitsetType::ORDERED_NUMBER => c"OrderedNumber".p(),
        BitsetType::MINUS_ZERO_OR_NAN => c"MinusZeroOrNaN".p(),
        BitsetType::NUMBER => c"Number".p(),
        BitsetType::SIGNED_BIGINT64 => c"SignedBigInt64".p(),
        BitsetType::UNSIGNED_BIGINT64 => c"UnsignedBigInt64".p(),
        BitsetType::BIGINT => c"BigInt".p(),
        BitsetType::NUMERIC => c"Numeric".p(),
        BitsetType::STRING => c"String".p(),
        BitsetType::STRING_OR_STRING_WRAPPER => c"StringOrStringWrapper".p(),
        BitsetType::UNIQUE_NAME => c"UniqueName".p(),
        BitsetType::NAME => c"Name".p(),
        BitsetType::INTERNALIZED_STRING_OR_NULL => c"InternalizedStringOrNull".p(),
        BitsetType::BOOLEAN_OR_NUMBER => c"BooleanOrNumber".p(),
        BitsetType::BOOLEAN_OR_NULL_OR_NUMBER => c"BooleanOrNullOrNumber".p(),
        BitsetType::BOOLEAN_OR_NULL_OR_UNDEFINED => c"BooleanOrNullOrUndefined".p(),
        BitsetType::NULL_OR_NUMBER => c"NullOrNumber".p(),
        BitsetType::NULL_OR_UNDEFINED => c"NullOrUndefined".p(),
        BitsetType::UNDETECTABLE => c"Undetectable".p(),
        BitsetType::NUMBER_OR_HOLE => c"NumberOrHole".p(),
        BitsetType::NUMBER_OR_ODDBALL => c"NumberOrOddball".p(),
        BitsetType::NUMBER_OR_ODDBALL_OR_HOLE => c"NumberOrOddballOrHole".p(),
        BitsetType::NUMERIC_OR_STRING => c"NumericOrString".p(),
        BitsetType::NUMBER_OR_UNDEFINED => c"NumberOrUndefined".p(),
        BitsetType::NUMBER_OR_UNDEFINED_OR_HOLE => c"NumberOrUndefinedOrHole".p(),
        BitsetType::PLAIN_PRIMITIVE => c"PlainPrimitive".p(),
        BitsetType::NON_BIGINT_PRIMITIVE => c"NonBigIntPrimitive".p(),
        BitsetType::PRIMITIVE => c"Primitive".p(),
        BitsetType::OTHER_UNDETECTABLE_OR_UNDEFINED => c"OtherUndetectableOrUndefined".p(),
        BitsetType::PROXY => c"Proxy".p(),
        BitsetType::ARRAY_OR_OTHER_OBJECT => c"ArrayOrOtherObject".p(),
        BitsetType::ARRAY_OR_PROXY => c"ArrayOrProxy".p(),
        BitsetType::STRING_WRAPPER_OR_OTHER_OBJECT => c"StringWrapperOrOtherObject".p(),
        BitsetType::FUNCTION => c"Function".p(),
        BitsetType::DETECTABLE_CALLABLE => c"DetectableCallable".p(),
        BitsetType::CALLABLE => c"Callable".p(),
        BitsetType::NON_CALLABLE => c"NonCallable".p(),
        BitsetType::NON_CALLABLE_OR_NULL => c"NonCallableOrNull".p(),
        BitsetType::DETECTABLE_OBJECT => c"DetectableObject".p(),
        BitsetType::DETECTABLE_RECEIVER => c"DetectableReceiver".p(),
        BitsetType::DETECTABLE_RECEIVER_OR_NULL => c"DetectableReceiverOrNull".p(),
        BitsetType::OBJECT => c"Object".p(),
        BitsetType::RECEIVER => c"Receiver".p(),
        BitsetType::RECEIVER_OR_UNDEFINED => c"ReceiverOrUndefined".p(),
        BitsetType::RECEIVER_OR_NULL => c"ReceiverOrNull".p(),
        BitsetType::RECEIVER_OR_NULL_OR_UNDEFINED => c"ReceiverOrNullOrUndefined".p(),
        BitsetType::SYMBOL_OR_RECEIVER => c"SymbolOrReceiver".p(),
        BitsetType::STRING_OR_RECEIVER => c"StringOrReceiver".p(),
        BitsetType::UNIQUE => c"Unique".p(),
        BitsetType::INTERNAL => c"Internal".p(),
        BitsetType::NON_INTERNAL => c"NonInternal".p(),
        BitsetType::NON_BIGINT => c"NonBigInt".p(),
        BitsetType::NON_NUMBER => c"NonNumber".p(),
        BitsetType::STRING_OR_ODDBALL => c"StringOrOddball".p(),
        BitsetType::ANY => c"Any".p(),
        BitsetType::OTHER_UNSIGNED31 => c"OtherUnsigned31".p(),
        BitsetType::OTHER_UNSIGNED32 => c"OtherUnsigned32".p(),
        BitsetType::OTHER_SIGNED32 => c"OtherSigned32".p(),
        BitsetType::OTHER_NUMBER => c"OtherNumber".p(),
        BitsetType::OTHER_STRING => c"OtherString".p(),
        _ => Ptr::null(),
    }
}
