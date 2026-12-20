// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/bailout-reason.cc, src/codegen/bailout-reason.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::logging::CmpLTImpl_BailoutReason_BailoutReason;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;

pub unsafe fn GetBailoutReason(reason: BailoutReason) -> *const i8 {
    // Currently, the BailoutReason is read from the SharedFunctionInfo object
    // inside the sandbox and must therefore be considered untrusted. As such, it
    // needs to be validated here.
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_BailoutReason_BailoutReason(reason, bailout_reason::kLastErrorMessage);
    rt::check!(_cmp, V8_Fatal, c"reason < BailoutReason::kLastErrorMessage");
    *(GetBailoutReason_error_messages_.p() as *mut *const i8).offset(reason as isize)
}

pub static GetBailoutReason_error_messages_: rt::Global<[*const i8; 13]> = rt::Global::new([
    c"no reason".as_ptr(),
    c"Function is too big to be optimized".as_ptr(),
    c"Function contains a call with too many arguments".as_ptr(),
    c"Native function literal".as_ptr(),
    c"Optimization is always disabled".as_ptr(),
    c"Maglev optimized graph construction failed".as_ptr(),
    c"Maglev code generation failed".as_ptr(),
    c"Turbofan optimized graph construction failed".as_ptr(),
    c"Turbofan code generation failed".as_ptr(),
    c"Bailed out due to dependency change".as_ptr(),
    c"Maps became deprecated during optimization".as_ptr(),
    c"The native context is detached".as_ptr(),
    c"Job got cancelled".as_ptr(),
]);

pub unsafe fn GetAbortReason(reason: AbortReason) -> *const i8 {
    *(GetAbortReason_error_messages_.p() as *mut *const i8).offset(reason as isize)
}

pub static GetAbortReason_error_messages_: rt::Global<[*const i8; 91]> = rt::Global::new([
    c"no reason".as_ptr(),
    c"32 bit value in register is not zero-extended".as_ptr(),
    c"Sign bit of 31 bit smi register is not zero".as_ptr(),
    c"API call returned invalid object".as_ptr(),
    c"Accumulator clobbered".as_ptr(),
    c"Allocating non-empty packed array".as_ptr(),
    c"Allocation is not double aligned".as_ptr(),
    c"Expected optimized code cell or optimization sentinel".as_ptr(),
    c"Expected OSR code".as_ptr(),
    c"Expected undefined or cell in register".as_ptr(),
    c"Expected feedback cell".as_ptr(),
    c"Expected feedback vector".as_ptr(),
    c"Expected baseline data".as_ptr(),
    c"Float64 cannot be converted to Int32 without loss of precision".as_ptr(),
    c"The function_data field should be a BytecodeArray on interpreter entry".as_ptr(),
    c"Input string too long".as_ptr(),
    c"Input number is too large to fit in a Smi".as_ptr(),
    c"Invalid bytecode".as_ptr(),
    c"Cannot advance current bytecode, ".as_ptr(),
    c"Invoked code which is deoptimized".as_ptr(),
    c"Invalid HandleScope level".as_ptr(),
    c"Invalid jump table index".as_ptr(),
    c"invalid parameters and registers in generator".as_ptr(),
    c"Maglev optimized graph construction failed".as_ptr(),
    c"Missing bytecode array from function".as_ptr(),
    c"The object is not tagged".as_ptr(),
    c"The object is tagged".as_ptr(),
    c"Offset out of range".as_ptr(),
    c"Operand is a smi".as_ptr(),
    c"Operand is a smi and not a bound function".as_ptr(),
    c"Operand is a smi and not a constructor".as_ptr(),
    c"Operand is a smi and not a function".as_ptr(),
    c"Operand is a smi and not a generator object".as_ptr(),
    c"Operand is cleared".as_ptr(),
    c"Operand is not a bound function".as_ptr(),
    c"Operand is not a constructor".as_ptr(),
    c"Operand is not a fixed array".as_ptr(),
    c"Operand is not a function".as_ptr(),
    c"Operand is not a callable function".as_ptr(),
    c"Operand is not a generator object".as_ptr(),
    c"Operand is not a Code object".as_ptr(),
    c"Operand is not a Map object".as_ptr(),
    c"Operand is not a smi".as_ptr(),
    c"Promise already settled".as_ptr(),
    c"Received invalid return address".as_ptr(),
    c"Register did not match expected root".as_ptr(),
    c"Return address not found in frame".as_ptr(),
    c"Should not directly enter OSR-compiled function".as_ptr(),
    c"Stack access below stack pointer".as_ptr(),
    c"Unexpected stack size on OSR entry".as_ptr(),
    c"Stack frame types must match".as_ptr(),
    c"TaggedSigned is not a smi".as_ptr(),
    c"Uint32 cannot be converted to Int32 without loss of precision".as_ptr(),
    c"Unaligned cell in write barrier".as_ptr(),
    c"Unexpected additional pop value".as_ptr(),
    c"Unexpected BigInt TerminationRequested sentinel".as_ptr(),
    c"Unexpected ElementsKind in array constructor".as_ptr(),
    c"Unexpected FPCR mode.".as_ptr(),
    c"Unexpected runtime function id for the InvokeIntrinsic bytecode".as_ptr(),
    c"Unexpected initial map for Array function".as_ptr(),
    c"Unexpected level after return from api call".as_ptr(),
    c"Unexpected negative value".as_ptr(),
    c"Unexpectedly returned from dropping frames".as_ptr(),
    c"Unexpectedly returned from a throw".as_ptr(),
    c"Should not return after throwing a wasm trap".as_ptr(),
    c"The stack pointer is not the expected value".as_ptr(),
    c"Unexpected value".as_ptr(),
    c"Uninhabitable type".as_ptr(),
    c"Unreachable code".as_ptr(),
    c"Lazy deopt after a fast API call with return value is unsupported".as_ptr(),
    c"Unsupported module operation".as_ptr(),
    c"Unsupported non-primitive compare".as_ptr(),
    c"Wrong address or value passed to RecordWrite".as_ptr(),
    c"Wrong number of arguments for intrinsic".as_ptr(),
    c"Wrong value in code start register passed".as_ptr(),
    c"Wrong context passed to function".as_ptr(),
    c"Wrong value in dispatch handle register passed".as_ptr(),
    c"Expected JS object or primitive object".as_ptr(),
    c"Unexpected instance type encountered".as_ptr(),
    c"A type assertion failed in Turboshaft-generated code".as_ptr(),
    c"Turboshaft's load elimination wrongly eliminated a Load".as_ptr(),
    c"The metadata doesn't belong to the chunk".as_ptr(),
    c"Tag mismatch during external pointer access".as_ptr(),
    c"Tag mismatch during indirect pointer access".as_ptr(),
    c"Signature mismatch during JS function call".as_ptr(),
    c"Signature mismatch during Wasm indirect call".as_ptr(),
    c"Fast call fallback returned incorrect type".as_ptr(),
    c"32 bit value in register is not sign-extended".as_ptr(),
    c"The sandboxing mode is not as expected".as_ptr(),
    c"OSR target slot should be empty".as_ptr(),
    rt::EMPTY.as_ptr(),
]);

pub unsafe fn IsValidAbortReason(reason_id: i32) -> bool {
    reason_id >= abort_reason::kNoReason as i32 && reason_id < abort_reason::kLastErrorMessage as i32
}

pub type BailoutReason = u8;
pub mod bailout_reason {
    pub const kNoReason: u8 = 0;
    pub const kFunctionTooBig: u8 = 1;
    pub const kTooManyArguments: u8 = 2;
    pub const kNativeFunctionLiteral: u8 = 3;
    pub const kNeverOptimize: u8 = 4;
    pub const kMaglevGraphBuildingFailed: u8 = 5;
    pub const kMaglevCodeGenerationFailed: u8 = 6;
    pub const kTurbofanGraphBuildingFailed: u8 = 7;
    pub const kTurbofanCodeGenerationFailed: u8 = 8;
    pub const kBailedOutDueToDependencyChange: u8 = 9;
    pub const kConcurrentMapDeprecation: u8 = 10;
    pub const kDetachedNativeContext: u8 = 11;
    pub const kCancelled: u8 = 12;
    pub const kLastErrorMessage: u8 = 13;
}

pub type AbortReason = u8;
pub mod abort_reason {
    pub const kNoReason: u8 = 0;
    pub const k32BitValueInRegisterIsNotZeroExtended: u8 = 1;
    pub const kSignBitOfSmiIsNotZero: u8 = 2;
    pub const kAPICallReturnedInvalidObject: u8 = 3;
    pub const kAccumulatorClobbered: u8 = 4;
    pub const kAllocatingNonEmptyPackedArray: u8 = 5;
    pub const kAllocationIsNotDoubleAligned: u8 = 6;
    pub const kExpectedOptimizationSentinel: u8 = 7;
    pub const kExpectedOsrCode: u8 = 8;
    pub const kExpectedUndefinedOrCell: u8 = 9;
    pub const kExpectedFeedbackCell: u8 = 10;
    pub const kExpectedFeedbackVector: u8 = 11;
    pub const kExpectedBaselineData: u8 = 12;
    pub const kFloat64IsNotAInt32: u8 = 13;
    pub const kFunctionDataShouldBeBytecodeArrayOnInterpreterEntry: u8 = 14;
    pub const kInputStringTooLong: u8 = 15;
    pub const kInputDoesNotFitSmi: u8 = 16;
    pub const kInvalidBytecode: u8 = 17;
    pub const kInvalidBytecodeAdvance: u8 = 18;
    pub const kInvalidDeoptimizedCode: u8 = 19;
    pub const kInvalidHandleScopeLevel: u8 = 20;
    pub const kInvalidJumpTableIndex: u8 = 21;
    pub const kInvalidParametersAndRegistersInGenerator: u8 = 22;
    pub const kMaglevGraphBuildingFailed: u8 = 23;
    pub const kMissingBytecodeArray: u8 = 24;
    pub const kObjectNotTagged: u8 = 25;
    pub const kObjectTagged: u8 = 26;
    pub const kOffsetOutOfRange: u8 = 27;
    pub const kOperandIsASmi: u8 = 28;
    pub const kOperandIsASmiAndNotABoundFunction: u8 = 29;
    pub const kOperandIsASmiAndNotAConstructor: u8 = 30;
    pub const kOperandIsASmiAndNotAFunction: u8 = 31;
    pub const kOperandIsASmiAndNotAGeneratorObject: u8 = 32;
    pub const kOperandIsCleared: u8 = 33;
    pub const kOperandIsNotABoundFunction: u8 = 34;
    pub const kOperandIsNotAConstructor: u8 = 35;
    pub const kOperandIsNotAFixedArray: u8 = 36;
    pub const kOperandIsNotAFunction: u8 = 37;
    pub const kOperandIsNotACallableFunction: u8 = 38;
    pub const kOperandIsNotAGeneratorObject: u8 = 39;
    pub const kOperandIsNotACode: u8 = 40;
    pub const kOperandIsNotAMap: u8 = 41;
    pub const kOperandIsNotASmi: u8 = 42;
    pub const kPromiseAlreadySettled: u8 = 43;
    pub const kReceivedInvalidReturnAddress: u8 = 44;
    pub const kRegisterDidNotMatchExpectedRoot: u8 = 45;
    pub const kReturnAddressNotFoundInFrame: u8 = 46;
    pub const kShouldNotDirectlyEnterOsrFunction: u8 = 47;
    pub const kStackAccessBelowStackPointer: u8 = 48;
    pub const kOsrUnexpectedStackSize: u8 = 49;
    pub const kStackFrameTypesMustMatch: u8 = 50;
    pub const kTaggedSignedNotSmi: u8 = 51;
    pub const kUint32IsNotAInt32: u8 = 52;
    pub const kUnalignedCellInWriteBarrier: u8 = 53;
    pub const kUnexpectedAdditionalPopValue: u8 = 54;
    pub const kUnexpectedBigIntTerminationSentinel: u8 = 55;
    pub const kUnexpectedElementsKindInArrayConstructor: u8 = 56;
    pub const kUnexpectedFPCRMode: u8 = 57;
    pub const kUnexpectedFunctionIDForInvokeIntrinsic: u8 = 58;
    pub const kUnexpectedInitialMapForArrayFunction: u8 = 59;
    pub const kUnexpectedLevelAfterReturnFromApiCall: u8 = 60;
    pub const kUnexpectedNegativeValue: u8 = 61;
    pub const kUnexpectedReturnFromFrameDropper: u8 = 62;
    pub const kUnexpectedReturnFromThrow: u8 = 63;
    pub const kUnexpectedReturnFromWasmTrap: u8 = 64;
    pub const kUnexpectedStackPointer: u8 = 65;
    pub const kUnexpectedValue: u8 = 66;
    pub const kUninhabitableType: u8 = 67;
    pub const kUnreachable: u8 = 68;
    pub const kUnsupportedDeopt: u8 = 69;
    pub const kUnsupportedModuleOperation: u8 = 70;
    pub const kUnsupportedNonPrimitiveCompare: u8 = 71;
    pub const kWrongAddressOrValuePassedToRecordWrite: u8 = 72;
    pub const kWrongArgumentCountForInvokeIntrinsic: u8 = 73;
    pub const kWrongFunctionCodeStart: u8 = 74;
    pub const kWrongFunctionContext: u8 = 75;
    pub const kWrongFunctionDispatchHandle: u8 = 76;
    pub const kInvalidReceiver: u8 = 77;
    pub const kUnexpectedInstanceType: u8 = 78;
    pub const kTurboshaftTypeAssertionFailed: u8 = 79;
    pub const kTurboshaftLoadEliminationError: u8 = 80;
    pub const kMetadataAreaStartDoesNotMatch: u8 = 81;
    pub const kExternalPointerTagMismatch: u8 = 82;
    pub const kTrustedPointerTagMismatch: u8 = 83;
    pub const kJSSignatureMismatch: u8 = 84;
    pub const kWasmSignatureMismatch: u8 = 85;
    pub const kFastCallFallbackInvalid: u8 = 86;
    pub const k32BitValueInRegisterIsNotSignExtended: u8 = 87;
    pub const kUnexpectedSandboxMode: u8 = 88;
    pub const kOSREmptyCheckFailed: u8 = 89;
    pub const kLastReason: u8 = 90;
    pub const kLastErrorMessage: u8 = 91;
}

#[inline]
pub unsafe fn IsTerminalBailoutReason(reason: BailoutReason) -> bool {
    match reason {
        bailout_reason::kFunctionTooBig
        | bailout_reason::kTooManyArguments
        | bailout_reason::kNativeFunctionLiteral
        | bailout_reason::kNeverOptimize => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsTerminalBailoutReasonForMaglev(reason: BailoutReason) -> bool {
    match reason {
        bailout_reason::kFunctionTooBig
        | bailout_reason::kTooManyArguments
        | bailout_reason::kNativeFunctionLiteral
        | bailout_reason::kNeverOptimize
        | bailout_reason::kMaglevGraphBuildingFailed
        | bailout_reason::kMaglevCodeGenerationFailed => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn IsTerminalBailoutReasonForTurbofan(reason: BailoutReason) -> bool {
    match reason {
        bailout_reason::kFunctionTooBig
        | bailout_reason::kTooManyArguments
        | bailout_reason::kNativeFunctionLiteral
        | bailout_reason::kNeverOptimize
        | bailout_reason::kMaglevGraphBuildingFailed
        | bailout_reason::kMaglevCodeGenerationFailed => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, reason: AbortReason) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, GetAbortReason(reason))
}
