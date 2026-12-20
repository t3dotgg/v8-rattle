// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimize-reason.cc, src/deoptimizer/deoptimize-reason.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

pub unsafe fn op_shl(os: *mut ostream, reason: DeoptimizeReason) -> *mut ostream {
    match reason {
        deoptimize_reason::kOutOfBounds => return op_shl_char_traits_i8_i8_ptr(os, c"OutOfBounds".as_ptr()),
        deoptimize_reason::kArrayBufferWasDetached => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArrayBufferWasDetached".as_ptr());
        }
        deoptimize_reason::kArrayLengthChanged => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArrayLengthChanged".as_ptr());
        }
        deoptimize_reason::kBigIntTooBig => return op_shl_char_traits_i8_i8_ptr(os, c"BigIntTooBig".as_ptr()),
        deoptimize_reason::kCouldNotGrowElements => {
            return op_shl_char_traits_i8_i8_ptr(os, c"CouldNotGrowElements".as_ptr());
        }
        deoptimize_reason::kCowArrayElementsChanged => {
            return op_shl_char_traits_i8_i8_ptr(os, c"CowArrayElementsChanged".as_ptr());
        }
        deoptimize_reason::kDeoptimizeNow => return op_shl_char_traits_i8_i8_ptr(os, c"DeoptimizeNow".as_ptr()),
        deoptimize_reason::kDivisionByZero => return op_shl_char_traits_i8_i8_ptr(os, c"DivisionByZero".as_ptr()),
        deoptimize_reason::kGreaterThanMaxFastElementArray => {
            return op_shl_char_traits_i8_i8_ptr(os, c"GreaterThanMaxFastElementArray".as_ptr());
        }
        deoptimize_reason::kHole => return op_shl_char_traits_i8_i8_ptr(os, c"Hole".as_ptr()),
        deoptimize_reason::kHoleOrUndefined => return op_shl_char_traits_i8_i8_ptr(os, c"HoleOrUndefined".as_ptr()),
        deoptimize_reason::kInstanceMigrationFailed => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InstanceMigrationFailed".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForArrayLiteral => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForArrayLiteral".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForBinaryOperation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForBinaryOperation".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForCall => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForCall".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForCompareOperation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForCompareOperation".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForConstruct => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForConstruct".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForForIn => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForForIn".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForGenericGlobalAccess => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForGenericGlobalAccess".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForGenericKeyedAccess => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForGenericKeyedAccess".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForGenericNamedAccess".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForInstanceOf => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForInstanceOf".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForObjectLiteral => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForObjectLiteral".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForTypeOf => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForTypeOf".as_ptr());
        }
        deoptimize_reason::kInsufficientTypeFeedbackForUnaryOperation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"InsufficientTypeFeedbackForUnaryOperation".as_ptr());
        }
        deoptimize_reason::kKeyedAccessChanged => {
            return op_shl_char_traits_i8_i8_ptr(os, c"KeyedAccessChanged".as_ptr());
        }
        deoptimize_reason::kLoopSpeculationFailed => {
            return op_shl_char_traits_i8_i8_ptr(os, c"LoopSpeculationFailed".as_ptr());
        }
        deoptimize_reason::kLostPrecision => return op_shl_char_traits_i8_i8_ptr(os, c"LostPrecision".as_ptr()),
        deoptimize_reason::kLostPrecisionOrNaN => {
            return op_shl_char_traits_i8_i8_ptr(os, c"LostPrecisionOrNaN".as_ptr());
        }
        deoptimize_reason::kMinusZero => return op_shl_char_traits_i8_i8_ptr(os, c"MinusZero".as_ptr()),
        deoptimize_reason::kNoInitialElement => return op_shl_char_traits_i8_i8_ptr(os, c"NoInitialElement".as_ptr()),
        deoptimize_reason::kNotABigInt => return op_shl_char_traits_i8_i8_ptr(os, c"NotABigInt".as_ptr()),
        deoptimize_reason::kNotABigInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"NotABigInt64".as_ptr()),
        deoptimize_reason::kNotAHeapNumber => return op_shl_char_traits_i8_i8_ptr(os, c"NotAHeapNumber".as_ptr()),
        deoptimize_reason::kNotAJavaScriptObject => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotAJavaScriptObject".as_ptr());
        }
        deoptimize_reason::kNotAJavaScriptObjectOrNullOrUndefined => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotAJavaScriptObjectOrNullOrUndefined".as_ptr());
        }
        deoptimize_reason::kNotANumber => return op_shl_char_traits_i8_i8_ptr(os, c"NotANumber".as_ptr()),
        deoptimize_reason::kNotANumberOrBoolean => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotANumberOrBoolean".as_ptr());
        }
        deoptimize_reason::kNotANumberOrUndefined => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotANumberOrUndefined".as_ptr());
        }
        deoptimize_reason::kNotANumberOrOddball => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotANumberOrOddball".as_ptr());
        }
        deoptimize_reason::kNotASmi => return op_shl_char_traits_i8_i8_ptr(os, c"NotASmi".as_ptr()),
        deoptimize_reason::kNotAString => return op_shl_char_traits_i8_i8_ptr(os, c"NotAString".as_ptr()),
        deoptimize_reason::kNotAStringOrStringWrapper => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotAStringOrStringWrapper".as_ptr());
        }
        deoptimize_reason::kNotAStringOrOddball => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotAStringOrOddball".as_ptr());
        }
        deoptimize_reason::kNotASymbol => return op_shl_char_traits_i8_i8_ptr(os, c"NotASymbol".as_ptr()),
        deoptimize_reason::kNotAdditiveSafeInteger => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotAdditiveSafeInteger".as_ptr());
        }
        deoptimize_reason::kNotAnArrayIndex => return op_shl_char_traits_i8_i8_ptr(os, c"NotAnArrayIndex".as_ptr()),
        deoptimize_reason::kNotDetectableReceiver => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotDetectableReceiver".as_ptr());
        }
        deoptimize_reason::kNotInt32 => return op_shl_char_traits_i8_i8_ptr(os, c"NotInt32".as_ptr()),
        deoptimize_reason::kNotUint32 => return op_shl_char_traits_i8_i8_ptr(os, c"NotUint32".as_ptr()),
        deoptimize_reason::kOSREarlyExit => return op_shl_char_traits_i8_i8_ptr(os, c"OSREarlyExit".as_ptr()),
        deoptimize_reason::kOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"Overflow".as_ptr()),
        deoptimize_reason::kPrepareForOnStackReplacement => {
            return op_shl_char_traits_i8_i8_ptr(os, c"PrepareForOnStackReplacement".as_ptr());
        }
        deoptimize_reason::kSmi => return op_shl_char_traits_i8_i8_ptr(os, c"Smi".as_ptr()),
        deoptimize_reason::kStoreToConstant => return op_shl_char_traits_i8_i8_ptr(os, c"StoreToConstant".as_ptr()),
        deoptimize_reason::kStringTooLarge => return op_shl_char_traits_i8_i8_ptr(os, c"StringTooLarge".as_ptr()),
        deoptimize_reason::kUnexpectedContextExtension => {
            return op_shl_char_traits_i8_i8_ptr(os, c"UnexpectedContextExtension".as_ptr());
        }
        deoptimize_reason::kUnknown => return op_shl_char_traits_i8_i8_ptr(os, c"Unknown".as_ptr()),
        deoptimize_reason::kValueMismatch => return op_shl_char_traits_i8_i8_ptr(os, c"ValueMismatch".as_ptr()),
        deoptimize_reason::kWrongCallTarget => return op_shl_char_traits_i8_i8_ptr(os, c"WrongCallTarget".as_ptr()),
        deoptimize_reason::kWrongConstructor => return op_shl_char_traits_i8_i8_ptr(os, c"WrongConstructor".as_ptr()),
        deoptimize_reason::kWrongEnumIndices => return op_shl_char_traits_i8_i8_ptr(os, c"WrongEnumIndices".as_ptr()),
        deoptimize_reason::kWrongFeedbackCell => {
            return op_shl_char_traits_i8_i8_ptr(os, c"WrongFeedbackCell".as_ptr());
        }
        deoptimize_reason::kWrongInstanceType => {
            return op_shl_char_traits_i8_i8_ptr(os, c"WrongInstanceType".as_ptr());
        }
        deoptimize_reason::kWrongMap => return op_shl_char_traits_i8_i8_ptr(os, c"WrongMap".as_ptr()),
        deoptimize_reason::kWrongMapDynamic => return op_shl_char_traits_i8_i8_ptr(os, c"WrongMapDynamic".as_ptr()),
        deoptimize_reason::kWrongName => return op_shl_char_traits_i8_i8_ptr(os, c"WrongName".as_ptr()),
        deoptimize_reason::kWrongValue => return op_shl_char_traits_i8_i8_ptr(os, c"WrongValue".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn hash_value(reason: DeoptimizeReason) -> usize { reason as usize }

pub unsafe fn DeoptimizeReasonToString(reason: DeoptimizeReason) -> *const i8 {
    let index = reason as usize;
    *(DeoptimizeReasonToString_kDeoptimizeReasonStrings_26.p() as *mut *const i8).add(index)
}

pub static DeoptimizeReasonToString_kDeoptimizeReasonStrings_26: rt::Global<[*const i8; 68]> = rt::Global::new([
    c"out of bounds".as_ptr(),
    c"array buffer was detached or immutable".as_ptr(),
    c"the array length changed".as_ptr(),
    c"BigInt too big".as_ptr(),
    c"failed to grow elements store".as_ptr(),
    c"copy-on-write array's elements changed".as_ptr(),
    c"%_DeoptimizeNow".as_ptr(),
    c"division by zero".as_ptr(),
    c"length is greater than the maximum for fast elements array".as_ptr(),
    c"hole".as_ptr(),
    c"hole or undefined".as_ptr(),
    c"instance migration failed".as_ptr(),
    c"Insufficient type feedback for array literal".as_ptr(),
    c"Insufficient type feedback for binary operation".as_ptr(),
    c"Insufficient type feedback for call".as_ptr(),
    c"Insufficient type feedback for compare operation".as_ptr(),
    c"Insufficient type feedback for construct".as_ptr(),
    c"Insufficient type feedback for for-in".as_ptr(),
    c"Insufficient type feedback for generic global access".as_ptr(),
    c"Insufficient type feedback for generic keyed access".as_ptr(),
    c"Insufficient type feedback for generic named access".as_ptr(),
    c"Insufficient type feedback for instanceof".as_ptr(),
    c"Insufficient type feedback for object literal".as_ptr(),
    c"Insufficient type feedback for typeof".as_ptr(),
    c"Insufficient type feedback for unary operation".as_ptr(),
    c"unexpected name in keyed access".as_ptr(),
    c"loop speculation failed".as_ptr(),
    c"lost precision".as_ptr(),
    c"lost precision or NaN".as_ptr(),
    c"minus zero".as_ptr(),
    c"no initial element".as_ptr(),
    c"not a BigInt".as_ptr(),
    c"not a BigInt64".as_ptr(),
    c"not a heap number".as_ptr(),
    c"not a JavaScript object".as_ptr(),
    c"not a JavaScript object, Null or Undefined".as_ptr(),
    c"not a Number".as_ptr(),
    c"not a Number or Boolean".as_ptr(),
    c"not a Number or Undefined".as_ptr(),
    c"not a Number or Oddball".as_ptr(),
    c"not a Smi".as_ptr(),
    c"not a String".as_ptr(),
    c"not a String or a string wrapper".as_ptr(),
    c"not a String or oddball".as_ptr(),
    c"not a Symbol".as_ptr(),
    c"not AdditiveSafeInteger".as_ptr(),
    c"not an array index".as_ptr(),
    c"not a detectable receiver".as_ptr(),
    c"not int32".as_ptr(),
    c"not unsigned int32".as_ptr(),
    c"exit from OSR'd inner loop".as_ptr(),
    c"overflow".as_ptr(),
    c"prepare for on stack replacement (OSR)".as_ptr(),
    c"Smi".as_ptr(),
    c"Storing to a constant field".as_ptr(),
    c"Result string larger than String::kMaxLength".as_ptr(),
    c"unexpected context extension".as_ptr(),
    c"(unknown)".as_ptr(),
    c"value mismatch".as_ptr(),
    c"wrong call target".as_ptr(),
    c"wrong call target constructor".as_ptr(),
    c"wrong enum indices".as_ptr(),
    c"wrong feedback cell".as_ptr(),
    c"wrong instance type".as_ptr(),
    c"wrong map".as_ptr(),
    c"map changed during operation".as_ptr(),
    c"wrong name".as_ptr(),
    c"wrong value".as_ptr(),
]);

pub unsafe fn DeoptimizeReasonToString_LazyDeoptimizeReason(reason: LazyDeoptimizeReason) -> *const i8 {
    let index = reason as usize;
    *(DeoptimizeReasonToString_kDeoptimizeReasonStrings_37.p() as *mut *const i8).add(index)
}

pub static DeoptimizeReasonToString_kDeoptimizeReasonStrings_37: rt::Global<[*const i8; 16]> = rt::Global::new([
    c"dependent map was deprecated".as_ptr(),
    c"dependent prototype chain changed".as_ptr(),
    c"dependent property cell changed".as_ptr(),
    c"dependent field type constness changed".as_ptr(),
    c"dependent field type changed".as_ptr(),
    c"dependent field representation changed".as_ptr(),
    c"dependent initial map changed".as_ptr(),
    c"dependent allocation site transition changed".as_ptr(),
    c"dependent context cell state changed".as_ptr(),
    c"dependent empty context extension changed".as_ptr(),
    c"embedded weak objects cleared".as_ptr(),
    c"JS debugger attached".as_ptr(),
    c"for testing".as_ptr(),
    c"exception with omitted catch handler".as_ptr(),
    c"marked due to eager deopt".as_ptr(),
    c"value in stack frame was materialized".as_ptr(),
]);

pub type DeoptimizeReason = u8;
pub mod deoptimize_reason {
    pub const kOutOfBounds: u8 = 0;
    pub const kArrayBufferWasDetached: u8 = 1;
    pub const kArrayLengthChanged: u8 = 2;
    pub const kBigIntTooBig: u8 = 3;
    pub const kCouldNotGrowElements: u8 = 4;
    pub const kCowArrayElementsChanged: u8 = 5;
    pub const kDeoptimizeNow: u8 = 6;
    pub const kDivisionByZero: u8 = 7;
    pub const kGreaterThanMaxFastElementArray: u8 = 8;
    pub const kHole: u8 = 9;
    pub const kHoleOrUndefined: u8 = 10;
    pub const kInstanceMigrationFailed: u8 = 11;
    pub const kInsufficientTypeFeedbackForArrayLiteral: u8 = 12;
    pub const kInsufficientTypeFeedbackForBinaryOperation: u8 = 13;
    pub const kInsufficientTypeFeedbackForCall: u8 = 14;
    pub const kInsufficientTypeFeedbackForCompareOperation: u8 = 15;
    pub const kInsufficientTypeFeedbackForConstruct: u8 = 16;
    pub const kInsufficientTypeFeedbackForForIn: u8 = 17;
    pub const kInsufficientTypeFeedbackForGenericGlobalAccess: u8 = 18;
    pub const kInsufficientTypeFeedbackForGenericKeyedAccess: u8 = 19;
    pub const kInsufficientTypeFeedbackForGenericNamedAccess: u8 = 20;
    pub const kInsufficientTypeFeedbackForInstanceOf: u8 = 21;
    pub const kInsufficientTypeFeedbackForObjectLiteral: u8 = 22;
    pub const kInsufficientTypeFeedbackForTypeOf: u8 = 23;
    pub const kInsufficientTypeFeedbackForUnaryOperation: u8 = 24;
    pub const kKeyedAccessChanged: u8 = 25;
    pub const kLoopSpeculationFailed: u8 = 26;
    pub const kLostPrecision: u8 = 27;
    pub const kLostPrecisionOrNaN: u8 = 28;
    pub const kMinusZero: u8 = 29;
    pub const kNoInitialElement: u8 = 30;
    pub const kNotABigInt: u8 = 31;
    pub const kNotABigInt64: u8 = 32;
    pub const kNotAHeapNumber: u8 = 33;
    pub const kNotAJavaScriptObject: u8 = 34;
    pub const kNotAJavaScriptObjectOrNullOrUndefined: u8 = 35;
    pub const kNotANumber: u8 = 36;
    pub const kNotANumberOrBoolean: u8 = 37;
    pub const kNotANumberOrUndefined: u8 = 38;
    pub const kNotANumberOrOddball: u8 = 39;
    pub const kNotASmi: u8 = 40;
    pub const kNotAString: u8 = 41;
    pub const kNotAStringOrStringWrapper: u8 = 42;
    pub const kNotAStringOrOddball: u8 = 43;
    pub const kNotASymbol: u8 = 44;
    pub const kNotAdditiveSafeInteger: u8 = 45;
    pub const kNotAnArrayIndex: u8 = 46;
    pub const kNotDetectableReceiver: u8 = 47;
    pub const kNotInt32: u8 = 48;
    pub const kNotUint32: u8 = 49;
    pub const kOSREarlyExit: u8 = 50;
    pub const kOverflow: u8 = 51;
    pub const kPrepareForOnStackReplacement: u8 = 52;
    pub const kSmi: u8 = 53;
    pub const kStoreToConstant: u8 = 54;
    pub const kStringTooLarge: u8 = 55;
    pub const kUnexpectedContextExtension: u8 = 56;
    pub const kUnknown: u8 = 57;
    pub const kValueMismatch: u8 = 58;
    pub const kWrongCallTarget: u8 = 59;
    pub const kWrongConstructor: u8 = 60;
    pub const kWrongEnumIndices: u8 = 61;
    pub const kWrongFeedbackCell: u8 = 62;
    pub const kWrongInstanceType: u8 = 63;
    pub const kWrongMap: u8 = 64;
    pub const kWrongMapDynamic: u8 = 65;
    pub const kWrongName: u8 = 66;
    pub const kWrongValue: u8 = 67;
}

pub type LazyDeoptimizeReason = u8;
pub mod lazy_deoptimize_reason {
    pub const kMapDeprecated: u8 = 0;
    pub const kPrototypeChange: u8 = 1;
    pub const kPropertyCellChange: u8 = 2;
    pub const kFieldTypeConstChange: u8 = 3;
    pub const kFieldTypeChange: u8 = 4;
    pub const kFieldRepresentationChange: u8 = 5;
    pub const kInitialMapChange: u8 = 6;
    pub const kAllocationSiteTransitionChange: u8 = 7;
    pub const kContextCellChange: u8 = 8;
    pub const kEmptyContextExtensionChange: u8 = 9;
    pub const kWeakObjects: u8 = 10;
    pub const kDebugger: u8 = 11;
    pub const kTesting: u8 = 12;
    pub const kExceptionCaught: u8 = 13;
    pub const kEagerDeopt: u8 = 14;
    pub const kFrameValueMaterialized: u8 = 15;
}

#[inline]
pub unsafe fn IsDeoptimizationWithoutCodeInvalidation(reason: DeoptimizeReason) -> bool {
    // Maglev OSRs into Turbofan by first deoptimizing in order to restore the
    // unoptimized frame layout. Since no actual assumptions in the Maglev code
    // object are violated, it (and any associated cached optimized code) should
    // not be invalidated s.t. we may reenter it in the future.
    reason == deoptimize_reason::kPrepareForOnStackReplacement || reason == deoptimize_reason::kOSREarlyExit
}

#[inline]
pub unsafe fn AlwaysPreserveDeoptReason(reason: DeoptimizeReason) -> bool {
    match reason {
        deoptimize_reason::kOutOfBounds => true,
        _ => {
            // OSR related deopt handling (e.g., not discarding optimized code on OSR
            // deopt) relies on checking the deoptimization reason, so we need to
            // preserve the OSR related deopt reasons.
            IsDeoptimizationWithoutCodeInvalidation(reason)
        }
    }
}
