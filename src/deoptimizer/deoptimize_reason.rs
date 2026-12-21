// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimize-reason.cc, src/deoptimizer/deoptimize-reason.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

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

pub unsafe fn print_deoptimize_reason(os: Ptr<ostream>, reason: DeoptimizeReason) -> Ptr<ostream> {
    match reason {
        DeoptimizeReason::OutOfBounds => print_str(os, c"OutOfBounds".p()),
        DeoptimizeReason::ArrayBufferWasDetached => print_str(os, c"ArrayBufferWasDetached".p()),
        DeoptimizeReason::ArrayLengthChanged => print_str(os, c"ArrayLengthChanged".p()),
        DeoptimizeReason::BigIntTooBig => print_str(os, c"BigIntTooBig".p()),
        DeoptimizeReason::CouldNotGrowElements => print_str(os, c"CouldNotGrowElements".p()),
        DeoptimizeReason::CowArrayElementsChanged => print_str(os, c"CowArrayElementsChanged".p()),
        DeoptimizeReason::DeoptimizeNow => print_str(os, c"DeoptimizeNow".p()),
        DeoptimizeReason::DivisionByZero => print_str(os, c"DivisionByZero".p()),
        DeoptimizeReason::GreaterThanMaxFastElementArray => print_str(os, c"GreaterThanMaxFastElementArray".p()),
        DeoptimizeReason::Hole => print_str(os, c"Hole".p()),
        DeoptimizeReason::HoleOrUndefined => print_str(os, c"HoleOrUndefined".p()),
        DeoptimizeReason::InstanceMigrationFailed => print_str(os, c"InstanceMigrationFailed".p()),
        DeoptimizeReason::InsufficientTypeFeedbackForArrayLiteral => {
            print_str(os, c"InsufficientTypeFeedbackForArrayLiteral".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForBinaryOperation => {
            print_str(os, c"InsufficientTypeFeedbackForBinaryOperation".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForCall => print_str(os, c"InsufficientTypeFeedbackForCall".p()),
        DeoptimizeReason::InsufficientTypeFeedbackForCompareOperation => {
            print_str(os, c"InsufficientTypeFeedbackForCompareOperation".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForConstruct => {
            print_str(os, c"InsufficientTypeFeedbackForConstruct".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForForIn => print_str(os, c"InsufficientTypeFeedbackForForIn".p()),
        DeoptimizeReason::InsufficientTypeFeedbackForGenericGlobalAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericGlobalAccess".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericKeyedAccess".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess => {
            print_str(os, c"InsufficientTypeFeedbackForGenericNamedAccess".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForInstanceOf => {
            print_str(os, c"InsufficientTypeFeedbackForInstanceOf".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForObjectLiteral => {
            print_str(os, c"InsufficientTypeFeedbackForObjectLiteral".p())
        }
        DeoptimizeReason::InsufficientTypeFeedbackForTypeOf => print_str(os, c"InsufficientTypeFeedbackForTypeOf".p()),
        DeoptimizeReason::InsufficientTypeFeedbackForUnaryOperation => {
            print_str(os, c"InsufficientTypeFeedbackForUnaryOperation".p())
        }
        DeoptimizeReason::KeyedAccessChanged => print_str(os, c"KeyedAccessChanged".p()),
        DeoptimizeReason::LoopSpeculationFailed => print_str(os, c"LoopSpeculationFailed".p()),
        DeoptimizeReason::LostPrecision => print_str(os, c"LostPrecision".p()),
        DeoptimizeReason::LostPrecisionOrNaN => print_str(os, c"LostPrecisionOrNaN".p()),
        DeoptimizeReason::MinusZero => print_str(os, c"MinusZero".p()),
        DeoptimizeReason::NoInitialElement => print_str(os, c"NoInitialElement".p()),
        DeoptimizeReason::NotABigInt => print_str(os, c"NotABigInt".p()),
        DeoptimizeReason::NotABigInt64 => print_str(os, c"NotABigInt64".p()),
        DeoptimizeReason::NotAHeapNumber => print_str(os, c"NotAHeapNumber".p()),
        DeoptimizeReason::NotAJavaScriptObject => print_str(os, c"NotAJavaScriptObject".p()),
        DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined => {
            print_str(os, c"NotAJavaScriptObjectOrNullOrUndefined".p())
        }
        DeoptimizeReason::NotANumber => print_str(os, c"NotANumber".p()),
        DeoptimizeReason::NotANumberOrBoolean => print_str(os, c"NotANumberOrBoolean".p()),
        DeoptimizeReason::NotANumberOrUndefined => print_str(os, c"NotANumberOrUndefined".p()),
        DeoptimizeReason::NotANumberOrOddball => print_str(os, c"NotANumberOrOddball".p()),
        DeoptimizeReason::NotASmi => print_str(os, c"NotASmi".p()),
        DeoptimizeReason::NotAString => print_str(os, c"NotAString".p()),
        DeoptimizeReason::NotAStringOrStringWrapper => print_str(os, c"NotAStringOrStringWrapper".p()),
        DeoptimizeReason::NotAStringOrOddball => print_str(os, c"NotAStringOrOddball".p()),
        DeoptimizeReason::NotASymbol => print_str(os, c"NotASymbol".p()),
        DeoptimizeReason::NotAdditiveSafeInteger => print_str(os, c"NotAdditiveSafeInteger".p()),
        DeoptimizeReason::NotAnArrayIndex => print_str(os, c"NotAnArrayIndex".p()),
        DeoptimizeReason::NotDetectableReceiver => print_str(os, c"NotDetectableReceiver".p()),
        DeoptimizeReason::NotInt32 => print_str(os, c"NotInt32".p()),
        DeoptimizeReason::NotUint32 => print_str(os, c"NotUint32".p()),
        DeoptimizeReason::OSREarlyExit => print_str(os, c"OSREarlyExit".p()),
        DeoptimizeReason::Overflow => print_str(os, c"Overflow".p()),
        DeoptimizeReason::PrepareForOnStackReplacement => print_str(os, c"PrepareForOnStackReplacement".p()),
        DeoptimizeReason::Smi => print_str(os, c"Smi".p()),
        DeoptimizeReason::StoreToConstant => print_str(os, c"StoreToConstant".p()),
        DeoptimizeReason::StringTooLarge => print_str(os, c"StringTooLarge".p()),
        DeoptimizeReason::UnexpectedContextExtension => print_str(os, c"UnexpectedContextExtension".p()),
        DeoptimizeReason::Unknown => print_str(os, c"Unknown".p()),
        DeoptimizeReason::ValueMismatch => print_str(os, c"ValueMismatch".p()),
        DeoptimizeReason::WrongCallTarget => print_str(os, c"WrongCallTarget".p()),
        DeoptimizeReason::WrongConstructor => print_str(os, c"WrongConstructor".p()),
        DeoptimizeReason::WrongEnumIndices => print_str(os, c"WrongEnumIndices".p()),
        DeoptimizeReason::WrongFeedbackCell => print_str(os, c"WrongFeedbackCell".p()),
        DeoptimizeReason::WrongInstanceType => print_str(os, c"WrongInstanceType".p()),
        DeoptimizeReason::WrongMap => print_str(os, c"WrongMap".p()),
        DeoptimizeReason::WrongMapDynamic => print_str(os, c"WrongMapDynamic".p()),
        DeoptimizeReason::WrongName => print_str(os, c"WrongName".p()),
        DeoptimizeReason::WrongValue => print_str(os, c"WrongValue".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<DeoptimizeReason>: op_shl(os: Self, reason: DeoptimizeReason) -> Self = print_deoptimize_reason);

pub unsafe fn hash_value(reason: DeoptimizeReason) -> usize { reason as usize }

rt::forward!(DeoptimizeReason as HashValueWithId: hash_value(reason: Self) -> usize = hash_value);

pub unsafe fn deoptimize_reason_to_string(reason: DeoptimizeReason) -> Ptr<i8> {
    let index = reason as usize;
    rt::dcheck!(index < rt::len(DEOPTIMIZE_REASON_STRINGS.p()));
    *DEOPTIMIZE_REASON_STRINGS.p().cast::<Ptr<i8>>().add(index)
}

pub static DEOPTIMIZE_REASON_STRINGS: rt::Global<[Ptr<i8>; 68]> = rt::Global::new([
    Ptr::new(c"out of bounds".as_ptr()),
    Ptr::new(c"array buffer was detached or immutable".as_ptr()),
    Ptr::new(c"the array length changed".as_ptr()),
    Ptr::new(c"BigInt too big".as_ptr()),
    Ptr::new(c"failed to grow elements store".as_ptr()),
    Ptr::new(c"copy-on-write array's elements changed".as_ptr()),
    Ptr::new(c"%_DeoptimizeNow".as_ptr()),
    Ptr::new(c"division by zero".as_ptr()),
    Ptr::new(c"length is greater than the maximum for fast elements array".as_ptr()),
    Ptr::new(c"hole".as_ptr()),
    Ptr::new(c"hole or undefined".as_ptr()),
    Ptr::new(c"instance migration failed".as_ptr()),
    Ptr::new(c"Insufficient type feedback for array literal".as_ptr()),
    Ptr::new(c"Insufficient type feedback for binary operation".as_ptr()),
    Ptr::new(c"Insufficient type feedback for call".as_ptr()),
    Ptr::new(c"Insufficient type feedback for compare operation".as_ptr()),
    Ptr::new(c"Insufficient type feedback for construct".as_ptr()),
    Ptr::new(c"Insufficient type feedback for for-in".as_ptr()),
    Ptr::new(c"Insufficient type feedback for generic global access".as_ptr()),
    Ptr::new(c"Insufficient type feedback for generic keyed access".as_ptr()),
    Ptr::new(c"Insufficient type feedback for generic named access".as_ptr()),
    Ptr::new(c"Insufficient type feedback for instanceof".as_ptr()),
    Ptr::new(c"Insufficient type feedback for object literal".as_ptr()),
    Ptr::new(c"Insufficient type feedback for typeof".as_ptr()),
    Ptr::new(c"Insufficient type feedback for unary operation".as_ptr()),
    Ptr::new(c"unexpected name in keyed access".as_ptr()),
    Ptr::new(c"loop speculation failed".as_ptr()),
    Ptr::new(c"lost precision".as_ptr()),
    Ptr::new(c"lost precision or NaN".as_ptr()),
    Ptr::new(c"minus zero".as_ptr()),
    Ptr::new(c"no initial element".as_ptr()),
    Ptr::new(c"not a BigInt".as_ptr()),
    Ptr::new(c"not a BigInt64".as_ptr()),
    Ptr::new(c"not a heap number".as_ptr()),
    Ptr::new(c"not a JavaScript object".as_ptr()),
    Ptr::new(c"not a JavaScript object, Null or Undefined".as_ptr()),
    Ptr::new(c"not a Number".as_ptr()),
    Ptr::new(c"not a Number or Boolean".as_ptr()),
    Ptr::new(c"not a Number or Undefined".as_ptr()),
    Ptr::new(c"not a Number or Oddball".as_ptr()),
    Ptr::new(c"not a Smi".as_ptr()),
    Ptr::new(c"not a String".as_ptr()),
    Ptr::new(c"not a String or a string wrapper".as_ptr()),
    Ptr::new(c"not a String or oddball".as_ptr()),
    Ptr::new(c"not a Symbol".as_ptr()),
    Ptr::new(c"not AdditiveSafeInteger".as_ptr()),
    Ptr::new(c"not an array index".as_ptr()),
    Ptr::new(c"not a detectable receiver".as_ptr()),
    Ptr::new(c"not int32".as_ptr()),
    Ptr::new(c"not unsigned int32".as_ptr()),
    Ptr::new(c"exit from OSR'd inner loop".as_ptr()),
    Ptr::new(c"overflow".as_ptr()),
    Ptr::new(c"prepare for on stack replacement (OSR)".as_ptr()),
    Ptr::new(c"Smi".as_ptr()),
    Ptr::new(c"Storing to a constant field".as_ptr()),
    Ptr::new(c"Result string larger than String::kMaxLength".as_ptr()),
    Ptr::new(c"unexpected context extension".as_ptr()),
    Ptr::new(c"(unknown)".as_ptr()),
    Ptr::new(c"value mismatch".as_ptr()),
    Ptr::new(c"wrong call target".as_ptr()),
    Ptr::new(c"wrong call target constructor".as_ptr()),
    Ptr::new(c"wrong enum indices".as_ptr()),
    Ptr::new(c"wrong feedback cell".as_ptr()),
    Ptr::new(c"wrong instance type".as_ptr()),
    Ptr::new(c"wrong map".as_ptr()),
    Ptr::new(c"map changed during operation".as_ptr()),
    Ptr::new(c"wrong name".as_ptr()),
    Ptr::new(c"wrong value".as_ptr()),
]);

pub unsafe fn deoptimize_reason_to_string_lazy_deoptimize_reason(reason: LazyDeoptimizeReason) -> Ptr<i8> {
    let index = reason as usize;
    rt::dcheck!(index < rt::len(DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS.p()));
    *DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS.p().cast::<Ptr<i8>>().add(index)
}

pub static DEOPTIMIZE_REASON_TO_STRING_DEOPTIMIZE_REASON_STRINGS: rt::Global<[Ptr<i8>; 16]> = rt::Global::new([
    Ptr::new(c"dependent map was deprecated".as_ptr()),
    Ptr::new(c"dependent prototype chain changed".as_ptr()),
    Ptr::new(c"dependent property cell changed".as_ptr()),
    Ptr::new(c"dependent field type constness changed".as_ptr()),
    Ptr::new(c"dependent field type changed".as_ptr()),
    Ptr::new(c"dependent field representation changed".as_ptr()),
    Ptr::new(c"dependent initial map changed".as_ptr()),
    Ptr::new(c"dependent allocation site transition changed".as_ptr()),
    Ptr::new(c"dependent context cell state changed".as_ptr()),
    Ptr::new(c"dependent empty context extension changed".as_ptr()),
    Ptr::new(c"embedded weak objects cleared".as_ptr()),
    Ptr::new(c"JS debugger attached".as_ptr()),
    Ptr::new(c"for testing".as_ptr()),
    Ptr::new(c"exception with omitted catch handler".as_ptr()),
    Ptr::new(c"marked due to eager deopt".as_ptr()),
    Ptr::new(c"value in stack frame was materialized".as_ptr()),
]);
