// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimize-reason.cc, src/deoptimizer/deoptimize-reason.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::compiler::operator::OpShl;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeoptimizeReason {
    OutOfBounds,
    ArrayBufferWasDetached,
    ArrayLengthChanged,
    BigIntTooBig,
    CouldNotGrowElements,
    CowArrayElementsChanged,
    DeoptimizeNow,
    DivisionByZero,
    GreaterThanMaxFastElementArray,
    Hole,
    HoleOrUndefined,
    InstanceMigrationFailed,
    InsufficientTypeFeedbackForArrayLiteral,
    InsufficientTypeFeedbackForBinaryOperation,
    InsufficientTypeFeedbackForCall,
    InsufficientTypeFeedbackForCompareOperation,
    InsufficientTypeFeedbackForConstruct,
    InsufficientTypeFeedbackForForIn,
    InsufficientTypeFeedbackForGenericGlobalAccess,
    InsufficientTypeFeedbackForGenericKeyedAccess,
    InsufficientTypeFeedbackForGenericNamedAccess,
    InsufficientTypeFeedbackForInstanceOf,
    InsufficientTypeFeedbackForObjectLiteral,
    InsufficientTypeFeedbackForTypeOf,
    InsufficientTypeFeedbackForUnaryOperation,
    KeyedAccessChanged,
    LoopSpeculationFailed,
    LostPrecision,
    LostPrecisionOrNaN,
    MinusZero,
    NoInitialElement,
    NotABigInt,
    NotABigInt64,
    NotAHeapNumber,
    NotAJavaScriptObject,
    NotAJavaScriptObjectOrNullOrUndefined,
    NotANumber,
    NotANumberOrBoolean,
    NotANumberOrUndefined,
    NotANumberOrOddball,
    NotASmi,
    NotAString,
    NotAStringOrStringWrapper,
    NotAStringOrOddball,
    NotASymbol,
    NotAdditiveSafeInteger,
    NotAnArrayIndex,
    NotDetectableReceiver,
    NotInt32,
    NotUint32,
    OSREarlyExit,
    Overflow,
    PrepareForOnStackReplacement,
    Smi,
    StoreToConstant,
    StringTooLarge,
    UnexpectedContextExtension,
    Unknown,
    ValueMismatch,
    WrongCallTarget,
    WrongConstructor,
    WrongEnumIndices,
    WrongFeedbackCell,
    WrongInstanceType,
    WrongMap,
    WrongMapDynamic,
    WrongName,
    WrongValue,
}

impl DeoptimizeReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::WrongValue as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LazyDeoptimizeReason {
    MapDeprecated,
    PrototypeChange,
    PropertyCellChange,
    FieldTypeConstChange,
    FieldTypeChange,
    FieldRepresentationChange,
    InitialMapChange,
    AllocationSiteTransitionChange,
    ContextCellChange,
    EmptyContextExtensionChange,
    WeakObjects,
    Debugger,
    Testing,
    ExceptionCaught,
    EagerDeopt,
    FrameValueMaterialized,
}

#[inline]
pub unsafe fn is_deoptimization_without_code_invalidation(reason: DeoptimizeReason) -> bool {
    // Maglev OSRs into Turbofan by first deoptimizing in order to restore the
    // unoptimized frame layout. Since no actual assumptions in the Maglev code
    // object are violated, it (and any associated cached optimized code) should
    // not be invalidated s.t. we may reenter it in the future.
    matches!(reason, DeoptimizeReason::PrepareForOnStackReplacement | DeoptimizeReason::OSREarlyExit)
}

#[inline]
pub unsafe fn always_preserve_deopt_reason(reason: DeoptimizeReason) -> bool {
    match reason {
        DeoptimizeReason::OutOfBounds => true,
        _ => {
            // OSR related deopt handling (e.g., not discarding optimized code on OSR
            // deopt) relies on checking the deoptimization reason, so we need to
            // preserve the OSR related deopt reasons.
            is_deoptimization_without_code_invalidation(reason)
        }
    }
}

pub unsafe fn print_deoptimize_reason(os: *mut ostream, reason: DeoptimizeReason) -> *mut ostream {
    match reason {
        DeoptimizeReason::OutOfBounds => print_str(os, c"OutOfBounds".as_ptr()),
        DeoptimizeReason::ArrayBufferWasDetached => print_str(os, c"ArrayBufferWasDetached".as_ptr()),
        DeoptimizeReason::ArrayLengthChanged => print_str(os, c"ArrayLengthChanged".as_ptr()),
        DeoptimizeReason::BigIntTooBig => print_str(os, c"BigIntTooBig".as_ptr()),
        DeoptimizeReason::CouldNotGrowElements => print_str(os, c"CouldNotGrowElements".as_ptr()),
        DeoptimizeReason::CowArrayElementsChanged => print_str(os, c"CowArrayElementsChanged".as_ptr()),
        DeoptimizeReason::DeoptimizeNow => print_str(os, c"DeoptimizeNow".as_ptr()),
        DeoptimizeReason::DivisionByZero => print_str(os, c"DivisionByZero".as_ptr()),
        DeoptimizeReason::GreaterThanMaxFastElementArray => print_str(os, c"GreaterThanMaxFastElementArray".as_ptr()),
        DeoptimizeReason::Hole => print_str(os, c"Hole".as_ptr()),
        DeoptimizeReason::HoleOrUndefined => print_str(os, c"HoleOrUndefined".as_ptr()),
        DeoptimizeReason::InstanceMigrationFailed => print_str(os, c"InstanceMigrationFailed".as_ptr()),
        DeoptimizeReason::InsufficientTypeFeedbackForArrayLiteral => {
            print_str(os, c"InsufficientTypeFeedbackForArrayLiteral".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation => {
            print_str(os, c"InsufficientTypeFeedbackForBinaryOperation".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForCall => print_str(os, c"InsufficientTypeFeedbackForCall".as_ptr()),
        DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation => {
            print_str(os, c"InsufficientTypeFeedbackForCompareOperation".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForConstruct => {
            print_str(os, c"InsufficientTypeFeedbackForConstruct".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForForIn => {
            print_str(os, c"InsufficientTypeFeedbackForForIn".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForGenericGlobalAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericGlobalAccess".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericKeyedAccess".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericNamedAccess".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForInstanceOf => {
            print_str(os, c"InsufficientTypeFeedbackForInstanceOf".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForObjectLiteral => {
            print_str(os, c"InsufficientTypeFeedbackForObjectLiteral".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForTypeOf => {
            print_str(os, c"InsufficientTypeFeedbackForTypeOf".as_ptr())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation => {
            print_str(os, c"InsufficientTypeFeedbackForUnaryOperation".as_ptr())
        }
        DeoptimizeReason::KeyedAccessChanged => print_str(os, c"KeyedAccessChanged".as_ptr()),
        DeoptimizeReason::LoopSpeculationFailed => print_str(os, c"LoopSpeculationFailed".as_ptr()),
        DeoptimizeReason::LostPrecision => print_str(os, c"LostPrecision".as_ptr()),
        DeoptimizeReason::LostPrecisionOrNaN => print_str(os, c"LostPrecisionOrNaN".as_ptr()),
        DeoptimizeReason::MinusZero => print_str(os, c"MinusZero".as_ptr()),
        DeoptimizeReason::NoInitialElement => print_str(os, c"NoInitialElement".as_ptr()),
        DeoptimizeReason::NotABigInt => print_str(os, c"NotABigInt".as_ptr()),
        DeoptimizeReason::NotABigInt64 => print_str(os, c"NotABigInt64".as_ptr()),
        DeoptimizeReason::NotAHeapNumber => print_str(os, c"NotAHeapNumber".as_ptr()),
        DeoptimizeReason::NotAJavaScriptObject => print_str(os, c"NotAJavaScriptObject".as_ptr()),
        DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined => {
            print_str(os, c"NotAJavaScriptObjectOrNullOrUndefined".as_ptr())
        }
        DeoptimizeReason::NotANumber => print_str(os, c"NotANumber".as_ptr()),
        DeoptimizeReason::NotANumberOrBoolean => print_str(os, c"NotANumberOrBoolean".as_ptr()),
        DeoptimizeReason::NotANumberOrUndefined => print_str(os, c"NotANumberOrUndefined".as_ptr()),
        DeoptimizeReason::NotANumberOrOddball => print_str(os, c"NotANumberOrOddball".as_ptr()),
        DeoptimizeReason::NotASmi => print_str(os, c"NotASmi".as_ptr()),
        DeoptimizeReason::NotAString => print_str(os, c"NotAString".as_ptr()),
        DeoptimizeReason::NotAStringOrStringWrapper => print_str(os, c"NotAStringOrStringWrapper".as_ptr()),
        DeoptimizeReason::NotAStringOrOddball => print_str(os, c"NotAStringOrOddball".as_ptr()),
        DeoptimizeReason::NotASymbol => print_str(os, c"NotASymbol".as_ptr()),
        DeoptimizeReason::NotAdditiveSafeInteger => print_str(os, c"NotAdditiveSafeInteger".as_ptr()),
        DeoptimizeReason::NotAnArrayIndex => print_str(os, c"NotAnArrayIndex".as_ptr()),
        DeoptimizeReason::NotDetectableReceiver => print_str(os, c"NotDetectableReceiver".as_ptr()),
        DeoptimizeReason::NotInt32 => print_str(os, c"NotInt32".as_ptr()),
        DeoptimizeReason::NotUint32 => print_str(os, c"NotUint32".as_ptr()),
        DeoptimizeReason::OSREarlyExit => print_str(os, c"OSREarlyExit".as_ptr()),
        DeoptimizeReason::Overflow => print_str(os, c"Overflow".as_ptr()),
        DeoptimizeReason::PrepareForOnStackReplacement => print_str(os, c"PrepareForOnStackReplacement".as_ptr()),
        DeoptimizeReason::Smi => print_str(os, c"Smi".as_ptr()),
        DeoptimizeReason::StoreToConstant => print_str(os, c"StoreToConstant".as_ptr()),
        DeoptimizeReason::StringTooLarge => print_str(os, c"StringTooLarge".as_ptr()),
        DeoptimizeReason::UnexpectedContextExtension => print_str(os, c"UnexpectedContextExtension".as_ptr()),
        DeoptimizeReason::Unknown => print_str(os, c"Unknown".as_ptr()),
        DeoptimizeReason::ValueMismatch => print_str(os, c"ValueMismatch".as_ptr()),
        DeoptimizeReason::WrongCallTarget => print_str(os, c"WrongCallTarget".as_ptr()),
        DeoptimizeReason::WrongConstructor => print_str(os, c"WrongConstructor".as_ptr()),
        DeoptimizeReason::WrongEnumIndices => print_str(os, c"WrongEnumIndices".as_ptr()),
        DeoptimizeReason::WrongFeedbackCell => print_str(os, c"WrongFeedbackCell".as_ptr()),
        DeoptimizeReason::WrongInstanceType => print_str(os, c"WrongInstanceType".as_ptr()),
        DeoptimizeReason::WrongMap => print_str(os, c"WrongMap".as_ptr()),
        DeoptimizeReason::WrongMapDynamic => print_str(os, c"WrongMapDynamic".as_ptr()),
        DeoptimizeReason::WrongName => print_str(os, c"WrongName".as_ptr()),
        DeoptimizeReason::WrongValue => print_str(os, c"WrongValue".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<DeoptimizeReason>: op_shl(os: Self, reason: DeoptimizeReason) -> Self = print_deoptimize_reason);

pub unsafe fn hash_value(reason: DeoptimizeReason) -> usize { reason as usize }

rt::forward!(DeoptimizeReason as HashValueWithId: hash_value(reason: Self) -> usize = hash_value);

pub unsafe fn deoptimize_reason_to_string(reason: DeoptimizeReason) -> *const i8 {
    let index = reason as usize;
    rt::dcheck!(index < rt::len(DEOPTIMIZE_REASON_STRINGS.p()));
    *(DEOPTIMIZE_REASON_STRINGS.p() as *mut *const i8).add(index)
}

pub static DEOPTIMIZE_REASON_STRINGS: rt::Global<[*const i8; 68]> = rt::Global::new([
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

pub unsafe fn deoptimize_reason_to_string_lazy_deoptimize_reason(reason: LazyDeoptimizeReason) -> *const i8 {
    let index = reason as usize;
    rt::dcheck!(index < rt::len(DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS.p()));
    *(DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS.p() as *mut *const i8).add(index)
}

pub static DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS: rt::Global<[*const i8; 16]> = rt::Global::new([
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
