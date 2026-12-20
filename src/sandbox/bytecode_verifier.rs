// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/bytecode-verifier.cc, src/sandbox/bytecode-verifier.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bounds::IsInHalfOpenRange_i32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::bailout_reason::IsValidAbortReason;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::common::globals::kJSArgcReceiverSlots;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_operands::{operand_scale, operand_type};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;

impl BytecodeVerifier {
    /// Verifies the given bytecode to guarantee certain security properties with
    /// regards to the sandbox. If verification fails, this will crash the process.
    pub unsafe fn Verify(isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>, zone: *mut Zone) {
        if (*v8_flags.p()).verify_bytecode_full.to_bool() {
            Self::VerifyFull(isolate, bytecode, zone);
        } else if (*v8_flags.p()).verify_bytecode_light.to_bool() {
            Self::VerifyLight(isolate, bytecode, zone);
        }
        BytecodeArray::MarkVerified(bytecode.internal_op_arrow_const_e867b().op_arrow(), isolate);
    }

    pub unsafe fn VerifyLight(isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>, zone: *mut Zone) {
        // VerifyLight is meant to catch the most important issues (in particular,
        // ones that we've seen in the past) and should be lightweight enough to be
        // enabled by default.
        //
        // In particular, the lightweight verification ensures basic control-flow
        // integrity (CFI) by validating that jump targets are valid.

        let bytecode_length = BytecodeArray::length(bytecode.internal_op_arrow_const_e867b().op_arrow()) as u32;
        rt::local!(valid_offsets, BitVector);
        BitVector::ctor_i32(valid_offsets, bytecode_length as i32, zone);
        rt::local!(seen_jumps, BitVector);
        BitVector::ctor_i32(seen_jumps, bytecode_length as i32, zone);
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, bytecode, 0);
        let _iterator = rt::guard(iterator);
        while !BytecodeArrayIterator::done(iterator) {
            let current_offset = BytecodeArrayIterator::current_offset(iterator) as u32;
            BitVector::Add(valid_offsets, current_offset as i32);
            let current_bytecode = BytecodeArrayIterator::current_bytecode(iterator);
            if Bytecodes::IsJump(current_bytecode) {
                let target_offset = BytecodeArrayIterator::GetJumpTargetOffset(iterator) as u32;
                Self::Check(target_offset < bytecode_length, c"Invalid jump offset".as_ptr());
                if Bytecodes::IsForwardJump(current_bytecode) {
                    // We're specifically disallowing a forward jump with offset zero (i.e.
                    // to itself here) as that may cause our compilers to become confused.
                    Self::Check(target_offset > current_offset, c"Invalid jump offset".as_ptr());
                } else {
                    Self::Check(target_offset <= current_offset, c"Invalid jump offset".as_ptr());
                }
                BitVector::Add(seen_jumps, target_offset as i32);
            } else if Bytecodes::IsSwitch(current_bytecode) {
                let range_1 = BytecodeArrayIterator::GetJumpTableTargetOffsets(iterator);
                let mut begin_1 = JumpTableTargetOffsets::begin(&raw const range_1);
                let end_1 = JumpTableTargetOffsets::end(&raw const range_1);
                while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
                    let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                    let target_offset = entry.target_offset as u32;
                    Self::Check(target_offset < bytecode_length, c"Invalid switch offset".as_ptr());
                    Self::Check(target_offset > current_offset, c"Invalid switch offset".as_ptr());
                    BitVector::Add(seen_jumps, target_offset as i32);
                    JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
                }
            }
            BytecodeArrayIterator::Advance(iterator);
        }
        Self::Check(BitVector::IsSubsetOf(seen_jumps, valid_offsets), c"Invalid control-flow".as_ptr());
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_Tagged_BytecodeArray(table, bytecode.internal_op_deref_const_a21ff());
        let mut i: u32 = 0;
        while i < HandlerTable::NumberOfRangeEntries(table) {
            let start = HandlerTable::GetRangeStart(table, i) as u32;
            let end = HandlerTable::GetRangeEnd(table, i) as u32;
            let handler = HandlerTable::GetRangeHandler(table, i) as u32;
            Self::Check(end <= bytecode_length && start <= end, c"Invalid exception handler range".as_ptr());
            Self::Check(handler >= end, c"Exception handler must be after the try-range".as_ptr());
            Self::Check(
                handler < bytecode_length && BitVector::Contains(valid_offsets, handler as i32),
                c"Invalid exception handler offset".as_ptr(),
            );
            let data = HandlerTable::GetRangeData(table, i);
            Self::Check(
                data >= 0 && data < BytecodeArray::register_count(bytecode.internal_op_arrow_const_e867b().op_arrow()),
                c"Invalid exception handler data".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VerifyFull(isolate: IsolateForSandbox, mut bytecode: Handle<BytecodeArray>, zone: *mut Zone) {
        // VerifyFull does full verification and is for now just used during fuzzing
        // (to test the verifier). However, in the future it may also (sometimes)
        // be enabled in production as well.
        //
        // Full verification includes the lightweight verification for CFI but also
        // ensures that registers accesses are valid (i.e. don't read/write
        // out-of-bounds on the stack). In addition, we also need to check a few more
        // invariants, for example that various IDs embedded in the bytecode are
        // valid, but that is mostly for fuzzer cleanliness.

        let VerifyRegister = BytecodeVerifier_VerifyFull_Lambda { bytecode: &raw mut bytecode };
        let incoming_new_target_or_generator = BytecodeArray::incoming_new_target_or_generator_register(
            bytecode.internal_op_arrow_const_e867b().op_arrow(),
        );
        if incoming_new_target_or_generator.is_valid() {
            BytecodeVerifier_VerifyFull_Lambda::call(&raw const VerifyRegister, incoming_new_target_or_generator, true);
        }
        let constant_pool_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                BytecodeArray::constant_pool(bytecode.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TrustedFixedArrayBase,
            ));
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, bytecode, 0);
        let _iterator = rt::guard(iterator);
        let mut previous_bytecode = bytecode::kIllegal;
        let mut previous_bytecode_end: i32 = 0;
        while !BytecodeArrayIterator::done(iterator) {
            let current_bytecode = BytecodeArrayIterator::current_bytecode(iterator);
            previous_bytecode = current_bytecode;
            Self::Check(current_bytecode <= bytecode::kLast, c"Invalid bytecode".as_ptr());
            // We don't really care about this one as it will terminate the process
            // upon execution, but it will terminate it in a way that we detect as
            // a bug, so we have to disallow it here for fuzzer cleanliness.
            Self::Check(current_bytecode != bytecode::kIllegal, c"Illegal bytecode".as_ptr());
            let current_bytecode_start = BytecodeArrayIterator::current_offset(iterator);
            let current_bytecode_end =
                current_bytecode_start.wrapping_add(BytecodeArrayIterator::current_bytecode_size(iterator));
            previous_bytecode_end = current_bytecode_end;
            if BytecodeArrayIterator::current_operand_scale(iterator) > operand_scale::kSingle {
                let bytecode_can_be_scaled = Bytecodes::IsBytecodeWithScalableOperands(current_bytecode);
                Self::Check(bytecode_can_be_scaled, c"Invalid scaled bytecode".as_ptr());
            }
            let operand_count = Bytecodes::NumberOfOperands(current_bytecode);
            let operand_types = Bytecodes::GetOperandTypes(current_bytecode);
            for i in 0..operand_count {
                let operand_type = *operand_types.offset(i as isize);
                match operand_type {
                    operand_type::kReg | operand_type::kRegOut | operand_type::kRegInOut => {
                        let reg = BytecodeArrayIterator::GetRegisterOperand(iterator, i);
                        let is_output = Bytecodes::IsRegisterOutputOperandType(operand_type);
                        BytecodeVerifier_VerifyFull_Lambda::call(&raw const VerifyRegister, reg, is_output);
                    }
                    operand_type::kRegPair
                    | operand_type::kRegOutPair
                    | operand_type::kRegOutTriple
                    | operand_type::kRegList
                    | operand_type::kRegOutList => {
                        let is_output = Bytecodes::IsRegisterOutputOperandType(operand_type);
                        let count = BytecodeArrayIterator::GetRegisterOperandRange(iterator, i);
                        let start = BytecodeArrayIterator::GetRegisterOperand(iterator, i);
                        if count == 0 {
                            Self::Check(start.op_eq(Register::new(0)), c"Invalid empty register list".as_ptr());
                        } else {
                            BytecodeVerifier_VerifyFull_Lambda::call(&raw const VerifyRegister, start, is_output);
                            if is_output || count > 1 {
                                Self::Check(
                                    !start.is_parameter(),
                                    c"Register list cannot use parameter registers".as_ptr(),
                                );
                            }
                            if count > 1 {
                                let mut end_index = CheckedNumeric::<i32>::new_i32(start.index());
                                CheckedNumeric::<i32>::op_add_assign_u32(&raw mut end_index, count.wrapping_sub(1));
                                Self::Check(end_index.IsValid_i32(), c"Register range end overflows".as_ptr());
                                let end = Register::new(end_index.ValueOrDie_i32_CheckOnFailure().to_i32_i32());
                                BytecodeVerifier_VerifyFull_Lambda::call(&raw const VerifyRegister, end, is_output);
                            }
                        }
                    }
                    operand_type::kConstantPoolIndex => {
                        let index = BytecodeArrayIterator::GetConstantPoolIndexOperand(iterator, i);
                        Self::Check(index < constant_pool_length, c"Constant pool index out of bounds".as_ptr());
                    }
                    operand_type::kRuntimeId => {
                        let id = BytecodeArrayIterator::GetRuntimeIdOperand(iterator, i);
                        Self::Check(id < Runtime::kNumFunctions, c"Invalid runtime function id".as_ptr());
                        Self::Check(Self::IsAllowedRuntimeFunction(id), c"Disallowed runtime function".as_ptr());
                    }
                    operand_type::kAbortReason => {
                        // This is mostly just needed for fuzzer cleanliness. Otherwise we'll
                        // perform some OOB memory reads in the abort handler.
                        let reason = BytecodeArrayIterator::GetAbortReasonOperand(iterator, i) as i32;
                        Self::Check(IsValidAbortReason(reason), c"Invalid abort reason".as_ptr());
                    }
                    operand_type::kFlag8
                    | operand_type::kFlag16
                    | operand_type::kEmbeddedFeedback
                    | operand_type::kIntrinsicId
                    | operand_type::kNativeContextIndex
                    | operand_type::kUImm
                    | operand_type::kImm
                    | operand_type::kFeedbackSlot
                    | operand_type::kContextSlot
                    | operand_type::kCoverageSlot
                    | operand_type::kRegCount => {}
                    operand_type::kNone => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            if Bytecodes::WritesImplicitRegister(current_bytecode) {
                let reg = BytecodeArrayIterator::GetStarTargetRegister(iterator);
                BytecodeVerifier_VerifyFull_Lambda::call(&raw const VerifyRegister, reg, true);
            }
            if current_bytecode == bytecode::kSuspendGenerator
                || current_bytecode == bytecode::kResumeGenerator
                || current_bytecode == bytecode::kSwitchOnGeneratorState
            {
                let generator = BytecodeArrayIterator::GetRegisterOperand(iterator, 0);
                Self::Check(!generator.is_parameter(), c"Generator register cannot be a parameter".as_ptr());
            }
            BytecodeArrayIterator::Advance(iterator);
        }
        Self::Check(
            previous_bytecode_end == BytecodeArray::length(bytecode.internal_op_arrow_const_e867b().op_arrow()),
            c"Final instruction does not end at the end of the bytecode array".as_ptr(),
        );
        if !Bytecodes::Returns(previous_bytecode)
            && !Bytecodes::UnconditionallyThrows(previous_bytecode)
            && !Bytecodes::IsUnconditionalJump(previous_bytecode)
        {
            Self::FailVerification(c"Bytecode does not end with a control-flow terminating instruction".as_ptr());
        }
        Self::Check(
            BytecodeArray::frame_size(bytecode.internal_op_arrow_const_e867b().op_arrow()) >= 0,
            c"Invalid bytecode array frame size".as_ptr(),
        );
        Self::Check(
            BytecodeArray::parameter_count(bytecode.internal_op_arrow_const_e867b().op_arrow()) as i32
                >= kJSArgcReceiverSlots,
            c"Invalid bytecode array parameter count".as_ptr(),
        );
        // Finally perform lightweight verification for CFI. If we ever enable full
        // verification in production then we'd most likely want to avoid iterating
        // over the bytecode twice, so we'd have to embed the CFI checks also here.
        //
        // It would probably be more "natural" to perform the lightweight
        // verification at the start instead of at the end. However, lightweight
        // verification doesn't ensure that the opcodes are valid (only full
        // verification does) and so we would get into weird states if we observe
        // invalid bytecode opcodes. Therefore we do this at the end, once we're
        // certain that the bytecode is otherwise well-structured.
        Self::VerifyLight(isolate, bytecode, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifier_VerifyFull_Lambda {
    pub bytecode: *mut Handle<BytecodeArray>,
}

impl BytecodeVerifier_VerifyFull_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, is_output: bool) {
        if reg.is_parameter() {
            let param_index = reg.ToParameterIndex();
            let parameter_count =
                BytecodeArray::parameter_count((*(*this).bytecode).internal_op_arrow_const_e867b().op_arrow()) as i32;
            if !IsInHalfOpenRange_i32_i32(param_index, 0, parameter_count) {
                // Access to these special objects is fine as they are inside the
                // sandbox and so anyway untrusted. However, we must not access trusted
                // objects/values such as the BytecodeArray itself
                // (is_bytecode_array()) or the bytecode offset (is_bytecode_offset()).
                if !reg.is_current_context() && !reg.is_function_closure() {
                    BytecodeVerifier::FailVerification(c"Parameter index out of bounds".as_ptr());
                } else if is_output {
                    // However, we should not write to these special registers as they
                    // are not "real" parameters. This would be fine if we were only
                    // executing the bytecode (these objects are inside the sandbox, so
                    // it doesn't matter if they or pointers to them get corrupted), but
                    // for example our compilers sometimes assume that writes only go to
                    // "normal" parameters or registers and would otherwise crash in
                    // potentially unsafe ways. See e.g. https://crbug.com/467843950.
                    BytecodeVerifier::FailVerification(c"Invalid write to special register".as_ptr());
                }
            }
        } else {
            BytecodeVerifier::Check(
                IsInHalfOpenRange_i32_i32(
                    reg.index(),
                    0,
                    BytecodeArray::register_count((*(*this).bytecode).internal_op_arrow_const_e867b().op_arrow()),
                ),
                c"Register index out of bounds".as_ptr(),
            );
        }
    }
}

impl BytecodeVerifier {
    pub unsafe fn IsAllowedRuntimeFunction(id: Runtime_FunctionId) -> bool {
        // This was purely for fuzzer-cleanliness and so we only added functions to
        // this blocklist if we saw them cause crashes during fuzzing. Now that
        // %InstallBytecode is disabled for fuzzing, this blocklist is currently not
        // used in practice (as the bytecode compiler never emits calls to these
        // functions). We are keeping the list in case %InstallBytecode is later
        // re-enabled on the fuzzers.
        //
        // It's unclear if we'll ever need this in production, but if we decide to
        // use it, we should do a more thorough audit to determine which functions
        // should be disallowed here.

        if !(*v8_flags.p()).fuzzing.to_bool() {
            return true;
        }
        match id {
            Runtime::kLoadLookupSlotForCall_Baseline
            | Runtime::kBytecodeBudgetInterruptWithStackCheck_Sparkplug
            | Runtime::kBytecodeBudgetInterrupt_Sparkplug
            | Runtime::kBytecodeBudgetInterrupt_Maglev
            | Runtime::kBytecodeBudgetLoopInterrupt_Maglev
            | Runtime::kPatchLoadICUninitializedBaseline
            | Runtime::kLoadIC_Miss_FromBaseline
            | Runtime::kInstallBaselineCode
            | Runtime::kSwissTableAdd
            | Runtime::kSwissTableAllocate
            | Runtime::kSwissTableDelete
            | Runtime::kSwissTableDetailsAt
            | Runtime::kSwissTableElementsCount
            | Runtime::kSwissTableEquals
            | Runtime::kSwissTableFindEntry
            | Runtime::kSwissTableUpdate
            | Runtime::kSwissTableValueAt
            | Runtime::kSwissTableKeyAt
            | Runtime::kDebugPrintPtr
            | Runtime::kCopyDataPropertiesWithExcludedPropertiesOnStack
            | Runtime::kPatchCompareOpBaselineCode
            | Runtime::kPatchCompareOpBaselineCodeAndThrow
            | Runtime::kPatchBinopBaselineCode
            | Runtime::kPatchBinopBaselineCodeAndThrow
            | Runtime::kPatchUnaryOpBaselineCode
            | Runtime::kPatchUnaryOpBaselineCodeAndThrow => false,
            Runtime::kThrowWasmJSPISuspendError
            | Runtime::kThrowWasmFXSuspendError
            | Runtime::kThrowWasmError
            | Runtime::kThrowWasmStackOverflow
            | Runtime::kWasmI32AtomicWait
            | Runtime::kWasmI64AtomicWait
            | Runtime::kWasmManagedObjectWait32
            | Runtime::kWasmManagedObjectWait64
            | Runtime::kWasmManagedObjectWaitRef
            | Runtime::kWasmWaitqueueNew
            | Runtime::kWasmMemoryGrow
            | Runtime::kWasmStackGuard
            | Runtime::kWasmStackGuardLoop
            | Runtime::kWasmThrow
            | Runtime::kWasmReThrow
            | Runtime::kWasmThrowJSTypeError
            | Runtime::kWasmThrowTypeError
            | Runtime::kWasmThrowRangeError
            | Runtime::kWasmThrowDataViewTypeError
            | Runtime::kWasmThrowDataViewDetachedError
            | Runtime::kWasmRefFunc
            | Runtime::kWasmInternalFunctionCreateExternal
            | Runtime::kWasmFunctionTableGet
            | Runtime::kWasmFunctionTableSet
            | Runtime::kWasmTableInit
            | Runtime::kWasmTableCopy
            | Runtime::kWasmTableGrow
            | Runtime::kWasmTableFill
            | Runtime::kWasmJSToWasmObject
            | Runtime::kWasmWasmToJSObject
            | Runtime::kWasmExternConvertAny
            | Runtime::kWasmCompileLazy
            | Runtime::kWasmAllocateFeedbackVector
            | Runtime::kWasmLiftoffDeoptFinish
            | Runtime::kTierUpJSToWasmWrapper
            | Runtime::kIsWasmExternalFunction
            | Runtime::kTierUpWasmToJSWrapper
            | Runtime::kWasmTriggerTierUp
            | Runtime::kWasmDebugBreak
            | Runtime::kWasmAllocateDescriptorStruct
            | Runtime::kWasmArrayCopy
            | Runtime::kWasmArrayNewSegment
            | Runtime::kWasmArrayInitSegment
            | Runtime::kWasmAllocateSuspender
            | Runtime::kWasmSuspended
            | Runtime::kWasmAllocateContinuation
            | Runtime::kClearWasmSuspenderResumeField
            | Runtime::kWasmCastToSpecialPrimitiveArray
            | Runtime::kWasmStringAdd_NoMapCheck_Shared
            | Runtime::kWasmStringNewSegmentWtf8
            | Runtime::kWasmStringNewWtf8
            | Runtime::kWasmStringNewWtf8Array
            | Runtime::kWasmStringNewWtf16
            | Runtime::kWasmStringNewWtf16Array
            | Runtime::kWasmStringConst
            | Runtime::kWasmStringMeasureUtf8
            | Runtime::kWasmStringMeasureWtf8
            | Runtime::kWasmStringEncodeWtf8
            | Runtime::kWasmStringEncodeWtf16
            | Runtime::kWasmStringEncodeWtf8Array
            | Runtime::kWasmStringToUtf8Array
            | Runtime::kWasmStringAsWtf8
            | Runtime::kWasmStringViewWtf8Encode
            | Runtime::kWasmStringViewWtf8Slice
            | Runtime::kWasmStringFromCodePoint
            | Runtime::kWasmStringHash
            | Runtime::kWasmSubstring
            | Runtime::kWasmSubstringShared
            | Runtime::kWasmConfigureAllPrototypes
            | Runtime::kWasmConfigureAllPrototypesOpt
            | Runtime::kDebugCollectWasmCoverage
            | Runtime::kWasmTypeAssertionFailed
            | Runtime::kBuildRefTypeBitfield
            | Runtime::kCheckIsOnCentralStack
            | Runtime::kCountUnoptimizedWasmToJSWrapper
            | Runtime::kDisallowWasmCodegen
            | Runtime::kEstimateCurrentMemoryConsumption
            | Runtime::kFlushLiftoffCode
            | Runtime::kFreezeWasmLazyCompilation
            | Runtime::kGenerateWasmCompilationHints
            | Runtime::kGetWasmExceptionTagId
            | Runtime::kGetWasmExceptionValues
            | Runtime::kGetWasmRecoveredTrapCount
            | Runtime::kHasUnoptimizedWasmToJSWrapper
            | Runtime::kIsLiftoffFunction
            | Runtime::kIsTurboFanFunction
            | Runtime::kIsUncompiledWasmFunction
            | Runtime::kIsWasmCode
            | Runtime::kIsWasmDebugFunction
            | Runtime::kIsWasmPartialOOBWriteNoop
            | Runtime::kIsWasmTrapHandlerEnabled
            | Runtime::kSetWasmCompileControls
            | Runtime::kSetWasmInstantiateControls
            | Runtime::kWasmArray
            | Runtime::kWasmCompiledExportWrappersCount
            | Runtime::kWasmDeoptsExecutedCount
            | Runtime::kWasmDeoptsExecutedForFunction
            | Runtime::kWasmEnterDebugging
            | Runtime::kWasmGenerateRandomModule
            | Runtime::kWasmGetNumberOfInstances
            | Runtime::kWasmLeaveDebugging
            | Runtime::kWasmNumCodeSpaces
            | Runtime::kWasmStruct
            | Runtime::kWasmSwitchToTheCentralStackCount
            | Runtime::kWasmTierUpFunction
            | Runtime::kWasmTraceEnter
            | Runtime::kWasmTraceExit
            | Runtime::kWasmTraceMemory
            | Runtime::kWasmTriggerCodeGC
            | Runtime::kWasmTraceGlobal
            | Runtime::kWasmTriggerTierUpForTesting => Runtime::IsEnabledForFuzzing(id),
            _ => true,
        }
    }
}

/// Bytecode verifier to ensure bytecode is safe to execute.
///
/// The verifier's scope is sandbox safety only: it guarantees that executing
/// the bytecode cannot escape the sandbox. Light verification covers
/// control-flow integrity, full verification additionally covers that
/// registers and parameters don't refer to memory outside of the sandbox.
/// Bytecode that is semantically incorrect but still cannot escape the
/// sandbox (for example a register that the bytecode generator would never
/// emit at that place) is intentionally accepted if it can never be generated
/// in production, i.e. if it can only be constructed by installing arbitrary
/// bytecode. Semantically incorrect bytecode that our own code can generate
/// is a bug and should be fixed, even if it is sandbox-safe.
///
/// See the design document for more details:
/// https://docs.google.com/document/d/1UUooVKUvf1zDobG34VDVuLsjoKZd-CeSuhvBcLysc7U/edit?usp=sharing
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeVerifier {
    pub _empty: u8,
}

impl BytecodeVerifier {
    #[inline]
    pub unsafe fn FailVerification(reason: *const i8) -> ! {
        // If desired, we could log more information here, such as the current
        // bytecode and its offset. This might require making the BytecodeVerifier
        // a non-static class with the BytecodeArrayIterator as a member, so that
        // we can access it here.
        V8_Fatal(c"Bytecode verification failed: %s".as_ptr(), rt::va!(reason))
    }

    #[inline]
    pub unsafe fn Check(condition: bool, error_msg: *const i8) {
        if !condition {
            Self::FailVerification(error_msg);
        }
    }
}
