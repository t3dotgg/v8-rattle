// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/bytecode-verifier.cc, src/sandbox/bytecode-verifier.h

use crate::src::base::bounds::is_in_half_open_range_i32;
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::numerics::checked_math::CheckedNumeric;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::codegen::bailout_reason::is_valid_abort_reason;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::common::globals::kJSArgcReceiverSlots;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::{OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn fail_verification(reason: Ptr<i8>) -> ! {
        // If desired, we could log more information here, such as the current
        // bytecode and its offset. This might require making the BytecodeVerifier
        // a non-static class with the BytecodeArrayIterator as a member, so that
        // we can access it here.
        fatal!(c"Bytecode verification failed: %s".p(), reason)
    }

    #[inline]
    pub unsafe fn check(condition: bool, error_msg: Ptr<i8>) {
        if !condition {
            Self::fail_verification(error_msg);
        }
    }

    /// Verifies the given bytecode to guarantee certain security properties with
    /// regards to the sandbox. If verification fails, this will crash the process.
    pub unsafe fn verify(isolate: IsolateForSandbox, bytecode: Handle_2<BytecodeArray>, zone: Ptr<Zone>) {
        if V8_FLAGS.verify_bytecode_full.to_value() {
            Self::verify_full(isolate, bytecode, zone);
        } else if V8_FLAGS.verify_bytecode_light.to_value() {
            Self::verify_light(isolate, bytecode, zone);
        }
        bytecode.mark_verified(isolate);
    }

    pub unsafe fn verify_light(isolate: IsolateForSandbox, bytecode: Handle_2<BytecodeArray>, zone: Ptr<Zone>) {
        // verify_light is meant to catch the most important issues (in particular,
        // ones that we've seen in the past) and should be lightweight enough to be
        // enabled by default.
        //
        // In particular, the lightweight verification ensures basic control-flow
        // integrity (CFI) by validating that jump targets are valid.

        let bytecode_length = bytecode.length() as u32;
        rt::local!(valid_offsets = BitVector::construct_with_length(bytecode_length as i32, zone));
        rt::local!(seen_jumps = BitVector::construct_with_length(bytecode_length as i32, zone));
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode, 0));
        while !iterator.done() {
            let current_offset = iterator.current_offset() as u32;
            (*valid_offsets).add(current_offset as i32);
            let current_bytecode = iterator.current_bytecode();
            if Bytecodes::is_jump(current_bytecode) {
                let target_offset = iterator.get_jump_target_offset() as u32;
                Self::check(target_offset < bytecode_length, c"Invalid jump offset".p());
                if Bytecodes::is_forward_jump(current_bytecode) {
                    // We're specifically disallowing a forward jump with offset zero (i.e.
                    // to itself here) as that may cause our compilers to become confused.
                    Self::check(target_offset > current_offset, c"Invalid jump offset".p());
                } else {
                    Self::check(target_offset <= current_offset, c"Invalid jump offset".p());
                }
                (*seen_jumps).add(target_offset as i32);
            } else if Bytecodes::is_switch(current_bytecode) {
                let range = iterator.get_jump_table_target_offsets();
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end.p()) {
                    let entry = begin.deref();
                    let target_offset = entry.target_offset as u32;
                    Self::check(target_offset < bytecode_length, c"Invalid switch offset".p());
                    Self::check(target_offset > current_offset, c"Invalid switch offset".p());
                    (*seen_jumps).add(target_offset as i32);
                    begin.inc();
                }
            }
            iterator.advance();
        }
        Self::check(seen_jumps.is_subset_of(valid_offsets), c"Invalid control-flow".p());
        rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode.deref()));
        let mut i: u32 = 0;
        while i < table.number_of_range_entries() {
            let start = table.get_range_start(i) as u32;
            let end = table.get_range_end(i) as u32;
            let handler = table.get_range_handler(i) as u32;
            Self::check(end <= bytecode_length && start <= end, c"Invalid exception handler range".p());
            Self::check(handler >= end, c"Exception handler must be after the try-range".p());
            Self::check(
                handler < bytecode_length && valid_offsets.contains(handler as i32),
                c"Invalid exception handler offset".p(),
            );
            let data = table.get_range_data(i);
            Self::check(data >= 0 && data < bytecode.register_count(), c"Invalid exception handler data".p());
            i += 1;
        }
    }

    pub unsafe fn verify_full(isolate: IsolateForSandbox, bytecode: Handle_2<BytecodeArray>, zone: Ptr<Zone>) {
        // verify_full does full verification and is for now just used during fuzzing
        // (to test the verifier). However, in the future it may also (sometimes)
        // be enabled in production as well.
        //
        // Full verification includes the lightweight verification for CFI but also
        // ensures that registers accesses are valid (i.e. don't read/write
        // out-of-bounds on the stack). In addition, we also need to check a few more
        // invariants, for example that various IDs embedded in the bytecode are
        // valid, but that is mostly for fuzzer cleanliness.

        let verify_register = move |reg: Register, is_output: bool| {
            if reg.is_parameter() {
                let param_index = reg.to_parameter_index();
                let parameter_count = bytecode.parameter_count() as i32;
                if !is_in_half_open_range_i32(param_index, 0, parameter_count) {
                    // Access to these special objects is fine as they are inside the
                    // sandbox and so anyway untrusted. However, we must not access trusted
                    // objects/values such as the BytecodeArray itself
                    // (is_bytecode_array()) or the bytecode offset (is_bytecode_offset()).
                    if !reg.is_current_context() && !reg.is_function_closure() {
                        Self::fail_verification(c"Parameter index out of bounds".p());
                    } else if is_output {
                        // However, we should not write to these special registers as they
                        // are not "real" parameters. This would be fine if we were only
                        // executing the bytecode (these objects are inside the sandbox, so
                        // it doesn't matter if they or pointers to them get corrupted), but
                        // for example our compilers sometimes assume that writes only go to
                        // "normal" parameters or registers and would otherwise crash in
                        // potentially unsafe ways. See e.g. https://crbug.com/467843950.
                        Self::fail_verification(c"Invalid write to special register".p());
                    }
                }
            } else {
                Self::check(
                    is_in_half_open_range_i32(reg.index(), 0, bytecode.register_count()),
                    c"Register index out of bounds".p(),
                );
            }
        };
        let incoming_new_target_or_generator = bytecode.incoming_new_target_or_generator_register();
        if incoming_new_target_or_generator.is_valid() {
            verify_register(incoming_new_target_or_generator, true);
        }
        let constant_pool_length = *Ptr::to(&mut bytecode.constant_pool().ulength()).value_move();
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode, 0));
        let mut previous_bytecode = Bytecode::Illegal;
        let mut previous_bytecode_end: i32 = 0;
        while !iterator.done() {
            let current_bytecode = iterator.current_bytecode();
            previous_bytecode = current_bytecode;
            Self::check(current_bytecode as u8 <= Bytecode::LAST as u8, c"Invalid bytecode".p());
            // We don't really care about this one as it will terminate the process
            // upon execution, but it will terminate it in a way that we detect as
            // a bug, so we have to disallow it here for fuzzer cleanliness.
            Self::check(!matches!(current_bytecode, Bytecode::Illegal), c"Illegal bytecode".p());
            let current_bytecode_start = iterator.current_offset();
            let current_bytecode_end = current_bytecode_start.wrapping_add(iterator.current_bytecode_size());
            previous_bytecode_end = current_bytecode_end;
            if iterator.current_operand_scale() > operand_scale::SINGLE {
                let bytecode_can_be_scaled = Bytecodes::is_bytecode_with_scalable_operands(current_bytecode);
                Self::check(bytecode_can_be_scaled, c"Invalid scaled bytecode".p());
            }
            let operand_count = Bytecodes::number_of_operands(current_bytecode);
            let operand_types = Bytecodes::get_operand_types(current_bytecode);
            for i in 0..operand_count {
                let operand_type = *operand_types.offset(i as isize);
                match operand_type {
                    OperandType::Reg | OperandType::RegOut | OperandType::RegInOut => {
                        let reg = iterator.get_register_operand(i);
                        let is_output = Bytecodes::is_register_output_operand_type(operand_type);
                        verify_register(reg, is_output);
                    }
                    OperandType::RegPair
                    | OperandType::RegOutPair
                    | OperandType::RegOutTriple
                    | OperandType::RegList
                    | OperandType::RegOutList => {
                        let is_output = Bytecodes::is_register_output_operand_type(operand_type);
                        let count = iterator.get_register_operand_range(i);
                        let start = iterator.get_register_operand(i);
                        if count == 0 {
                            Self::check(start.eq(Register::new(0)), c"Invalid empty register list".p());
                        } else {
                            verify_register(start, is_output);
                            if is_output || count > 1 {
                                Self::check(!start.is_parameter(), c"Register list cannot use parameter registers".p());
                            }
                            if count > 1 {
                                let end_index = CheckedNumeric::from_value(start.index());
                                end_index.add_assign(count - 1);
                                Self::check(
                                    end_index.is_valid::<{ IntegerRepresentation::Signed as i32 }>(),
                                    c"Register range end overflows".p(),
                                );
                                let end = Register::new(
                                    end_index.value_or_die::<{ IntegerRepresentation::Signed as i32 }>().to_value(),
                                );
                                verify_register(end, is_output);
                            }
                        }
                    }
                    OperandType::ConstantPoolIndex => {
                        let index = iterator.get_constant_pool_index_operand(i);
                        Self::check(index < constant_pool_length, c"Constant pool index out of bounds".p());
                    }
                    OperandType::RuntimeId => {
                        let id = iterator.get_runtime_id_operand(i);
                        Self::check((id as i32) < FunctionId::NumFunctions as i32, c"Invalid runtime function id".p());
                        Self::check(Self::is_allowed_runtime_function(id), c"Disallowed runtime function".p());
                    }
                    OperandType::AbortReason => {
                        // This is mostly just needed for fuzzer cleanliness. Otherwise we'll
                        // perform some OOB memory reads in the abort handler.
                        let reason = iterator.get_abort_reason_operand(i) as i32;
                        Self::check(is_valid_abort_reason(reason), c"Invalid abort reason".p());
                    }
                    OperandType::Flag8
                    | OperandType::Flag16
                    | OperandType::EmbeddedFeedback
                    | OperandType::IntrinsicId
                    | OperandType::NativeContextIndex
                    | OperandType::UImm
                    | OperandType::Imm
                    | OperandType::FeedbackSlot
                    | OperandType::ContextSlot
                    | OperandType::CoverageSlot
                    | OperandType::RegCount => {}
                    OperandType::None => {
                        unreachable!();
                    }
                }
            }
            if Bytecodes::writes_implicit_register(current_bytecode) {
                let reg = iterator.get_star_target_register();
                verify_register(reg, true);
            }
            if matches!(
                current_bytecode,
                Bytecode::SuspendGenerator | Bytecode::ResumeGenerator | Bytecode::SwitchOnGeneratorState
            ) {
                let generator = iterator.get_register_operand(0);
                Self::check(!generator.is_parameter(), c"Generator register cannot be a parameter".p());
            }
            iterator.advance();
        }
        Self::check(
            previous_bytecode_end == bytecode.length(),
            c"Final instruction does not end at the end of the bytecode array".p(),
        );
        if !Bytecodes::returns(previous_bytecode)
            && !Bytecodes::unconditionally_throws(previous_bytecode)
            && !Bytecodes::is_unconditional_jump(previous_bytecode)
        {
            Self::fail_verification(c"Bytecode does not end with a control-flow terminating instruction".p());
        }
        Self::check(bytecode.frame_size() >= 0, c"Invalid bytecode array frame size".p());
        Self::check(
            bytecode.parameter_count() as i32 >= kJSArgcReceiverSlots,
            c"Invalid bytecode array parameter count".p(),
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
        Self::verify_light(isolate, bytecode, zone);
    }

    pub unsafe fn is_allowed_runtime_function(id: FunctionId) -> bool {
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

        if !V8_FLAGS.fuzzing.to_value() {
            return true;
        }
        match id {
            FunctionId::LoadLookupSlotForCall_Baseline
            | FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug
            | FunctionId::BytecodeBudgetInterrupt_Sparkplug
            | FunctionId::BytecodeBudgetInterrupt_Maglev
            | FunctionId::BytecodeBudgetLoopInterrupt_Maglev
            | FunctionId::PatchLoadICUninitializedBaseline
            | FunctionId::LoadIC_Miss_FromBaseline
            | FunctionId::InstallBaselineCode
            | FunctionId::SwissTableAdd
            | FunctionId::SwissTableAllocate
            | FunctionId::SwissTableDelete
            | FunctionId::SwissTableDetailsAt
            | FunctionId::SwissTableElementsCount
            | FunctionId::SwissTableEquals
            | FunctionId::SwissTableFindEntry
            | FunctionId::SwissTableUpdate
            | FunctionId::SwissTableValueAt
            | FunctionId::SwissTableKeyAt
            | FunctionId::DebugPrintPtr
            | FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack
            | FunctionId::PatchCompareOpBaselineCode
            | FunctionId::PatchCompareOpBaselineCodeAndThrow
            | FunctionId::PatchBinopBaselineCode
            | FunctionId::PatchBinopBaselineCodeAndThrow
            | FunctionId::PatchUnaryOpBaselineCode
            | FunctionId::PatchUnaryOpBaselineCodeAndThrow => false,
            FunctionId::ThrowWasmJSPISuspendError
            | FunctionId::ThrowWasmFXSuspendError
            | FunctionId::ThrowWasmError
            | FunctionId::ThrowWasmStackOverflow
            | FunctionId::WasmI32AtomicWait
            | FunctionId::WasmI64AtomicWait
            | FunctionId::WasmManagedObjectWait32
            | FunctionId::WasmManagedObjectWait64
            | FunctionId::WasmManagedObjectWaitRef
            | FunctionId::WasmWaitqueueNew
            | FunctionId::WasmMemoryGrow
            | FunctionId::WasmStackGuard
            | FunctionId::WasmStackGuardLoop
            | FunctionId::WasmThrow
            | FunctionId::WasmReThrow
            | FunctionId::WasmThrowJSTypeError
            | FunctionId::WasmThrowTypeError
            | FunctionId::WasmThrowRangeError
            | FunctionId::WasmThrowDataViewTypeError
            | FunctionId::WasmThrowDataViewDetachedError
            | FunctionId::WasmRefFunc
            | FunctionId::WasmInternalFunctionCreateExternal
            | FunctionId::WasmFunctionTableGet
            | FunctionId::WasmFunctionTableSet
            | FunctionId::WasmTableInit
            | FunctionId::WasmTableCopy
            | FunctionId::WasmTableGrow
            | FunctionId::WasmTableFill
            | FunctionId::WasmJSToWasmObject
            | FunctionId::WasmWasmToJSObject
            | FunctionId::WasmExternConvertAny
            | FunctionId::WasmCompileLazy
            | FunctionId::WasmAllocateFeedbackVector
            | FunctionId::WasmLiftoffDeoptFinish
            | FunctionId::TierUpJSToWasmWrapper
            | FunctionId::IsWasmExternalFunction
            | FunctionId::TierUpWasmToJSWrapper
            | FunctionId::WasmTriggerTierUp
            | FunctionId::WasmDebugBreak
            | FunctionId::WasmAllocateDescriptorStruct
            | FunctionId::WasmArrayCopy
            | FunctionId::WasmArrayNewSegment
            | FunctionId::WasmArrayInitSegment
            | FunctionId::WasmAllocateSuspender
            | FunctionId::WasmSuspended
            | FunctionId::WasmAllocateContinuation
            | FunctionId::ClearWasmSuspenderResumeField
            | FunctionId::WasmCastToSpecialPrimitiveArray
            | FunctionId::WasmStringAdd_NoMapCheck_Shared
            | FunctionId::WasmStringNewSegmentWtf8
            | FunctionId::WasmStringNewWtf8
            | FunctionId::WasmStringNewWtf8Array
            | FunctionId::WasmStringNewWtf16
            | FunctionId::WasmStringNewWtf16Array
            | FunctionId::WasmStringConst
            | FunctionId::WasmStringMeasureUtf8
            | FunctionId::WasmStringMeasureWtf8
            | FunctionId::WasmStringEncodeWtf8
            | FunctionId::WasmStringEncodeWtf16
            | FunctionId::WasmStringEncodeWtf8Array
            | FunctionId::WasmStringToUtf8Array
            | FunctionId::WasmStringAsWtf8
            | FunctionId::WasmStringViewWtf8Encode
            | FunctionId::WasmStringViewWtf8Slice
            | FunctionId::WasmStringFromCodePoint
            | FunctionId::WasmStringHash
            | FunctionId::WasmSubstring
            | FunctionId::WasmSubstringShared
            | FunctionId::WasmConfigureAllPrototypes
            | FunctionId::WasmConfigureAllPrototypesOpt
            | FunctionId::DebugCollectWasmCoverage
            | FunctionId::WasmTypeAssertionFailed
            | FunctionId::BuildRefTypeBitfield
            | FunctionId::CheckIsOnCentralStack
            | FunctionId::CountUnoptimizedWasmToJSWrapper
            | FunctionId::DisallowWasmCodegen
            | FunctionId::EstimateCurrentMemoryConsumption
            | FunctionId::FlushLiftoffCode
            | FunctionId::FreezeWasmLazyCompilation
            | FunctionId::GenerateWasmCompilationHints
            | FunctionId::GetWasmExceptionTagId
            | FunctionId::GetWasmExceptionValues
            | FunctionId::GetWasmRecoveredTrapCount
            | FunctionId::HasUnoptimizedWasmToJSWrapper
            | FunctionId::IsLiftoffFunction
            | FunctionId::IsTurboFanFunction
            | FunctionId::IsUncompiledWasmFunction
            | FunctionId::IsWasmCode
            | FunctionId::IsWasmDebugFunction
            | FunctionId::IsWasmPartialOOBWriteNoop
            | FunctionId::IsWasmTrapHandlerEnabled
            | FunctionId::SetWasmCompileControls
            | FunctionId::SetWasmInstantiateControls
            | FunctionId::WasmArray
            | FunctionId::WasmCompiledExportWrappersCount
            | FunctionId::WasmDeoptsExecutedCount
            | FunctionId::WasmDeoptsExecutedForFunction
            | FunctionId::WasmEnterDebugging
            | FunctionId::WasmGenerateRandomModule
            | FunctionId::WasmGetNumberOfInstances
            | FunctionId::WasmLeaveDebugging
            | FunctionId::WasmNumCodeSpaces
            | FunctionId::WasmStruct
            | FunctionId::WasmSwitchToTheCentralStackCount
            | FunctionId::WasmTierUpFunction
            | FunctionId::WasmTraceEnter
            | FunctionId::WasmTraceExit
            | FunctionId::WasmTraceMemory
            | FunctionId::WasmTriggerCodeGC
            | FunctionId::WasmTraceGlobal
            | FunctionId::WasmTriggerTierUpForTesting => Runtime::is_enabled_for_fuzzing(id),
            _ => true,
        }
    }
}
