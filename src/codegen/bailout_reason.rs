// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/bailout-reason.cc, src/codegen/bailout-reason.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BailoutReason {
    NoReason,
    FunctionTooBig,
    TooManyArguments,
    NativeFunctionLiteral,
    NeverOptimize,
    MaglevGraphBuildingFailed,
    MaglevCodeGenerationFailed,
    TurbofanGraphBuildingFailed,
    TurbofanCodeGenerationFailed,
    BailedOutDueToDependencyChange,
    ConcurrentMapDeprecation,
    DetachedNativeContext,
    Cancelled,
    LastErrorMessage,
}

impl BailoutReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LastErrorMessage as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AbortReason {
    NoReason,
    _32BitValueInRegisterIsNotZeroExtended,
    SignBitOfSmiIsNotZero,
    APICallReturnedInvalidObject,
    AccumulatorClobbered,
    AllocatingNonEmptyPackedArray,
    AllocationIsNotDoubleAligned,
    ExpectedOptimizationSentinel,
    ExpectedOsrCode,
    ExpectedUndefinedOrCell,
    ExpectedFeedbackCell,
    ExpectedFeedbackVector,
    ExpectedBaselineData,
    Float64IsNotAInt32,
    FunctionDataShouldBeBytecodeArrayOnInterpreterEntry,
    InputStringTooLong,
    InputDoesNotFitSmi,
    InvalidBytecode,
    InvalidBytecodeAdvance,
    InvalidDeoptimizedCode,
    InvalidHandleScopeLevel,
    InvalidJumpTableIndex,
    InvalidParametersAndRegistersInGenerator,
    MaglevGraphBuildingFailed,
    MissingBytecodeArray,
    ObjectNotTagged,
    ObjectTagged,
    OffsetOutOfRange,
    OperandIsASmi,
    OperandIsASmiAndNotABoundFunction,
    OperandIsASmiAndNotAConstructor,
    OperandIsASmiAndNotAFunction,
    OperandIsASmiAndNotAGeneratorObject,
    OperandIsCleared,
    OperandIsNotABoundFunction,
    OperandIsNotAConstructor,
    OperandIsNotAFixedArray,
    OperandIsNotAFunction,
    OperandIsNotACallableFunction,
    OperandIsNotAGeneratorObject,
    OperandIsNotACode,
    OperandIsNotAMap,
    OperandIsNotASmi,
    PromiseAlreadySettled,
    ReceivedInvalidReturnAddress,
    RegisterDidNotMatchExpectedRoot,
    ReturnAddressNotFoundInFrame,
    ShouldNotDirectlyEnterOsrFunction,
    StackAccessBelowStackPointer,
    OsrUnexpectedStackSize,
    StackFrameTypesMustMatch,
    TaggedSignedNotSmi,
    Uint32IsNotAInt32,
    UnalignedCellInWriteBarrier,
    UnexpectedAdditionalPopValue,
    UnexpectedBigIntTerminationSentinel,
    UnexpectedElementsKindInArrayConstructor,
    UnexpectedFPCRMode,
    UnexpectedFunctionIDForInvokeIntrinsic,
    UnexpectedInitialMapForArrayFunction,
    UnexpectedLevelAfterReturnFromApiCall,
    UnexpectedNegativeValue,
    UnexpectedReturnFromFrameDropper,
    UnexpectedReturnFromThrow,
    UnexpectedReturnFromWasmTrap,
    UnexpectedStackPointer,
    UnexpectedValue,
    UninhabitableType,
    Unreachable,
    UnsupportedDeopt,
    UnsupportedModuleOperation,
    UnsupportedNonPrimitiveCompare,
    WrongAddressOrValuePassedToRecordWrite,
    WrongArgumentCountForInvokeIntrinsic,
    WrongFunctionCodeStart,
    WrongFunctionContext,
    WrongFunctionDispatchHandle,
    InvalidReceiver,
    UnexpectedInstanceType,
    TurboshaftTypeAssertionFailed,
    TurboshaftLoadEliminationError,
    MetadataAreaStartDoesNotMatch,
    ExternalPointerTagMismatch,
    TrustedPointerTagMismatch,
    JSSignatureMismatch,
    WasmSignatureMismatch,
    FastCallFallbackInvalid,
    _32BitValueInRegisterIsNotSignExtended,
    UnexpectedSandboxMode,
    OSREmptyCheckFailed,
    LastReason,
    LastErrorMessage,
}

impl AbortReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LastErrorMessage as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_terminal_bailout_reason(reason: BailoutReason) -> bool {
    match reason {
        BailoutReason::FunctionTooBig
        | BailoutReason::TooManyArguments
        | BailoutReason::NativeFunctionLiteral
        | BailoutReason::NeverOptimize => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn is_terminal_bailout_reason_for_maglev(reason: BailoutReason) -> bool {
    match reason {
        BailoutReason::FunctionTooBig
        | BailoutReason::TooManyArguments
        | BailoutReason::NativeFunctionLiteral
        | BailoutReason::NeverOptimize
        | BailoutReason::MaglevGraphBuildingFailed
        | BailoutReason::MaglevCodeGenerationFailed => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn is_terminal_bailout_reason_for_turbofan(reason: BailoutReason) -> bool {
    match reason {
        BailoutReason::FunctionTooBig
        | BailoutReason::TooManyArguments
        | BailoutReason::NativeFunctionLiteral
        | BailoutReason::NeverOptimize
        | BailoutReason::MaglevGraphBuildingFailed
        | BailoutReason::MaglevCodeGenerationFailed => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn print_abort_reason(os: Ptr<ostream>, reason: AbortReason) -> Ptr<ostream> {
    print_str(os, get_abort_reason(reason))
}

rt::forward!(Ptr<ostream> as OpShl<AbortReason>: op_shl(os: Self, reason: AbortReason) -> Self = print_abort_reason);

pub unsafe fn get_bailout_reason(reason: BailoutReason) -> Ptr<i8> {
    // Currently, the BailoutReason is read from the SharedFunctionInfo object
    // inside the sandbox and must therefore be considered untrusted. As such, it
    // needs to be validated here.
    let _cmp = (reason as u8) < BailoutReason::LastErrorMessage as u8;
    rt::check!(_cmp, v8_fatal, c"reason < BailoutReason::kLastErrorMessage");
    rt::dcheck!(reason as u8 >= BailoutReason::NoReason as u8);
    *ERROR_MESSAGES.p().cast::<Ptr<i8>>().offset(reason as isize)
}

pub static ERROR_MESSAGES: rt::Global<[Ptr<i8>; 13]> = rt::Global::new([
    Ptr::new(c"no reason".as_ptr()),
    Ptr::new(c"Function is too big to be optimized".as_ptr()),
    Ptr::new(c"Function contains a call with too many arguments".as_ptr()),
    Ptr::new(c"Native function literal".as_ptr()),
    Ptr::new(c"Optimization is always disabled".as_ptr()),
    Ptr::new(c"Maglev optimized graph construction failed".as_ptr()),
    Ptr::new(c"Maglev code generation failed".as_ptr()),
    Ptr::new(c"Turbofan optimized graph construction failed".as_ptr()),
    Ptr::new(c"Turbofan code generation failed".as_ptr()),
    Ptr::new(c"Bailed out due to dependency change".as_ptr()),
    Ptr::new(c"Maps became deprecated during optimization".as_ptr()),
    Ptr::new(c"The native context is detached".as_ptr()),
    Ptr::new(c"Job got cancelled".as_ptr()),
]);

// DCHECK_LT(reason, AbortReason::LastErrorMessage);
// DCHECK_GE(reason, AbortReason::NoReason);
pub unsafe fn get_abort_reason(reason: AbortReason) -> Ptr<i8> {
    *GET_ABORT_REASON_ERROR_MESSAGES.p().cast::<Ptr<i8>>().offset(reason as isize)
}

pub static GET_ABORT_REASON_ERROR_MESSAGES: rt::Global<[Ptr<i8>; 91]> = rt::Global::new([
    Ptr::new(c"no reason".as_ptr()),
    Ptr::new(c"32 bit value in register is not zero-extended".as_ptr()),
    Ptr::new(c"Sign bit of 31 bit smi register is not zero".as_ptr()),
    Ptr::new(c"API call returned invalid object".as_ptr()),
    Ptr::new(c"Accumulator clobbered".as_ptr()),
    Ptr::new(c"Allocating non-empty packed array".as_ptr()),
    Ptr::new(c"Allocation is not double aligned".as_ptr()),
    Ptr::new(c"Expected optimized code cell or optimization sentinel".as_ptr()),
    Ptr::new(c"Expected OSR code".as_ptr()),
    Ptr::new(c"Expected undefined or cell in register".as_ptr()),
    Ptr::new(c"Expected feedback cell".as_ptr()),
    Ptr::new(c"Expected feedback vector".as_ptr()),
    Ptr::new(c"Expected baseline data".as_ptr()),
    Ptr::new(c"Float64 cannot be converted to Int32 without loss of precision".as_ptr()),
    Ptr::new(c"The function_data field should be a BytecodeArray on interpreter entry".as_ptr()),
    Ptr::new(c"Input string too long".as_ptr()),
    Ptr::new(c"Input number is too large to fit in a Smi".as_ptr()),
    Ptr::new(c"Invalid bytecode".as_ptr()),
    Ptr::new(c"Cannot advance current bytecode, ".as_ptr()),
    Ptr::new(c"Invoked code which is deoptimized".as_ptr()),
    Ptr::new(c"Invalid HandleScope level".as_ptr()),
    Ptr::new(c"Invalid jump table index".as_ptr()),
    Ptr::new(c"invalid parameters and registers in generator".as_ptr()),
    Ptr::new(c"Maglev optimized graph construction failed".as_ptr()),
    Ptr::new(c"Missing bytecode array from function".as_ptr()),
    Ptr::new(c"The object is not tagged".as_ptr()),
    Ptr::new(c"The object is tagged".as_ptr()),
    Ptr::new(c"Offset out of range".as_ptr()),
    Ptr::new(c"Operand is a smi".as_ptr()),
    Ptr::new(c"Operand is a smi and not a bound function".as_ptr()),
    Ptr::new(c"Operand is a smi and not a constructor".as_ptr()),
    Ptr::new(c"Operand is a smi and not a function".as_ptr()),
    Ptr::new(c"Operand is a smi and not a generator object".as_ptr()),
    Ptr::new(c"Operand is cleared".as_ptr()),
    Ptr::new(c"Operand is not a bound function".as_ptr()),
    Ptr::new(c"Operand is not a constructor".as_ptr()),
    Ptr::new(c"Operand is not a fixed array".as_ptr()),
    Ptr::new(c"Operand is not a function".as_ptr()),
    Ptr::new(c"Operand is not a callable function".as_ptr()),
    Ptr::new(c"Operand is not a generator object".as_ptr()),
    Ptr::new(c"Operand is not a Code object".as_ptr()),
    Ptr::new(c"Operand is not a Map object".as_ptr()),
    Ptr::new(c"Operand is not a smi".as_ptr()),
    Ptr::new(c"Promise already settled".as_ptr()),
    Ptr::new(c"Received invalid return address".as_ptr()),
    Ptr::new(c"Register did not match expected root".as_ptr()),
    Ptr::new(c"Return address not found in frame".as_ptr()),
    Ptr::new(c"Should not directly enter OSR-compiled function".as_ptr()),
    Ptr::new(c"Stack access below stack pointer".as_ptr()),
    Ptr::new(c"Unexpected stack size on OSR entry".as_ptr()),
    Ptr::new(c"Stack frame types must match".as_ptr()),
    Ptr::new(c"TaggedSigned is not a smi".as_ptr()),
    Ptr::new(c"Uint32 cannot be converted to Int32 without loss of precision".as_ptr()),
    Ptr::new(c"Unaligned cell in write barrier".as_ptr()),
    Ptr::new(c"Unexpected additional pop value".as_ptr()),
    Ptr::new(c"Unexpected BigInt TerminationRequested sentinel".as_ptr()),
    Ptr::new(c"Unexpected ElementsKind in array constructor".as_ptr()),
    Ptr::new(c"Unexpected FPCR mode.".as_ptr()),
    Ptr::new(c"Unexpected runtime function id for the InvokeIntrinsic bytecode".as_ptr()),
    Ptr::new(c"Unexpected initial map for Array function".as_ptr()),
    Ptr::new(c"Unexpected level after return from api call".as_ptr()),
    Ptr::new(c"Unexpected negative value".as_ptr()),
    Ptr::new(c"Unexpectedly returned from dropping frames".as_ptr()),
    Ptr::new(c"Unexpectedly returned from a throw".as_ptr()),
    Ptr::new(c"Should not return after throwing a wasm trap".as_ptr()),
    Ptr::new(c"The stack pointer is not the expected value".as_ptr()),
    Ptr::new(c"Unexpected value".as_ptr()),
    Ptr::new(c"Uninhabitable type".as_ptr()),
    Ptr::new(c"Unreachable code".as_ptr()),
    Ptr::new(c"Lazy deopt after a fast API call with return value is unsupported".as_ptr()),
    Ptr::new(c"Unsupported module operation".as_ptr()),
    Ptr::new(c"Unsupported non-primitive compare".as_ptr()),
    Ptr::new(c"Wrong address or value passed to RecordWrite".as_ptr()),
    Ptr::new(c"Wrong number of arguments for intrinsic".as_ptr()),
    Ptr::new(c"Wrong value in code start register passed".as_ptr()),
    Ptr::new(c"Wrong context passed to function".as_ptr()),
    Ptr::new(c"Wrong value in dispatch handle register passed".as_ptr()),
    Ptr::new(c"Expected JS object or primitive object".as_ptr()),
    Ptr::new(c"Unexpected instance type encountered".as_ptr()),
    Ptr::new(c"A type assertion failed in Turboshaft-generated code".as_ptr()),
    Ptr::new(c"Turboshaft's load elimination wrongly eliminated a Load".as_ptr()),
    Ptr::new(c"The metadata doesn't belong to the chunk".as_ptr()),
    Ptr::new(c"Tag mismatch during external pointer access".as_ptr()),
    Ptr::new(c"Tag mismatch during indirect pointer access".as_ptr()),
    Ptr::new(c"Signature mismatch during JS function call".as_ptr()),
    Ptr::new(c"Signature mismatch during Wasm indirect call".as_ptr()),
    Ptr::new(c"Fast call fallback returned incorrect type".as_ptr()),
    Ptr::new(c"32 bit value in register is not sign-extended".as_ptr()),
    Ptr::new(c"The sandboxing mode is not as expected".as_ptr()),
    Ptr::new(c"OSR target slot should be empty".as_ptr()),
    Ptr::new(rt::EMPTY.as_ptr()),
]);

pub unsafe fn is_valid_abort_reason(reason_id: i32) -> bool {
    reason_id >= AbortReason::NoReason as i32 && reason_id < AbortReason::LastErrorMessage as i32
}
