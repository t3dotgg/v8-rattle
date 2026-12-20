// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/interface-descriptors-x64-inl.h

use crate::lib::array::array;
use crate::src::codegen::interface_descriptors::{
    AbortDescriptor, BaselineLeaveFrameDescriptor, BinaryOpAndTryPatchCodeDescriptor, BinaryOpBaselineDescriptor,
    BinaryOpDescriptor, BinaryOpWithEmbeddedFeedbackOffsetDescriptor, CallApiCallbackGenericDescriptor,
    CallApiCallbackOptimizedDescriptor, CallApiGetterDescriptor, CallForwardVarargsDescriptor,
    CallFunctionTemplateDescriptor, CallFunctionTemplateGenericDescriptor, CallInterfaceDescriptor,
    CallTrampolineDescriptor, CallVarargsDescriptor, CallWithArrayLikeDescriptor, CallWithSpreadDescriptor,
    CompareAndTryPatchCodeDescriptor, CompareBaselineDescriptor, CompareDescriptor,
    CompareWithEmbeddedFeedbackOffsetDescriptor, ConstructForwardAllArgsDescriptor, ConstructForwardVarargsDescriptor,
    ConstructStubDescriptor, ConstructVarargsDescriptor, ConstructWithArrayLikeDescriptor,
    ConstructWithSpreadDescriptor, CopyDataPropertiesWithExcludedPropertiesDescriptor,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor, DefineKeyedOwnDescriptor,
    EnumeratedKeyedLoadBaselineDescriptor, GrowArrayElementsDescriptor, InterpreterDispatchDescriptor,
    InterpreterPushArgsThenCallDescriptor, InterpreterPushArgsThenConstructDescriptor, KeyedHasICBaselineDescriptor,
    KeyedHasICWithVectorDescriptor, KeyedLoadBaselineDescriptor, KeyedLoadWithVectorDescriptor, LoadDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor,
    MaglevOptimizeCodeOrTailCallOptimizedCodeSlotDescriptor, Registers, ResumeGeneratorDescriptor,
    RunMicrotasksEntryDescriptor, StoreDescriptor, StoreTransitionDescriptor, StoreWithVectorDescriptor,
    TypeConversionDescriptor, TypeofDescriptor, UnaryOpAndTryPatchCodeDescriptor, WasmJSToWasmWrapperDescriptor,
    WriteBarrierDescriptor, double_register_array, register_array_with_first_reg,
    register_array_with_first_reg_register, register_array_with_first_reg_register_register,
    register_array_with_first_reg_register_register_register,
    register_array_with_first_reg_register_register_register_2,
    register_array_with_first_reg_register_register_register_3,
};
use crate::src::codegen::x64::register_x64::{
    C_ARG_REGS, INTERPRETER_ACCUMULATOR_REGISTER, INTERPRETER_BYTECODE_ARRAY_REGISTER,
    INTERPRETER_BYTECODE_OFFSET_REGISTER, INTERPRETER_DISPATCH_TABLE_REGISTER, R11, R8, R9, RAX, RBX, RCX, RDI, RDX,
    RSI, Register, XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMMRegister,
};

impl CallInterfaceDescriptor {
    /// Helper for defining the default register set.
    ///
    /// Use auto for the return type to allow different architectures to have
    /// differently sized default register arrays.
    #[inline]
    pub unsafe fn default_register_array() -> array<Register, 5> {
        let registers = register_array_with_first_reg_register_register_register_2(RAX, RBX, RCX, RDX, RDI);
        registers
    }

    #[inline]
    pub unsafe fn default_double_register_array() -> array<XMMRegister, 7> {
        let registers = double_register_array(XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6);
        registers
    }
}

impl WriteBarrierDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 6> {
        register_array_with_first_reg_register_register_register(RDI, RBX, RDX, RCX, RAX, RSI)
    }
}

impl Registers<6> for WriteBarrierDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 6> { WriteBarrierDescriptor::registers() }
}

impl LoadDescriptor {
    #[inline]
    pub unsafe fn receiver_register() -> Register { RDX }

    #[inline]
    pub unsafe fn name_register() -> Register { RCX }

    #[inline]
    pub unsafe fn slot_register() -> Register { RAX }
}

impl LoadWithVectorDescriptor {
    #[inline]
    pub unsafe fn vector_register() -> Register { RBX }
}

impl KeyedLoadBaselineDescriptor {
    #[inline]
    pub unsafe fn receiver_register() -> Register { RDX }

    #[inline]
    pub unsafe fn name_register() -> Register { INTERPRETER_ACCUMULATOR_REGISTER }

    #[inline]
    pub unsafe fn slot_register() -> Register { RCX }
}

impl KeyedLoadWithVectorDescriptor {
    #[inline]
    pub unsafe fn vector_register() -> Register { RBX }
}

impl EnumeratedKeyedLoadBaselineDescriptor {
    #[inline]
    pub unsafe fn enum_index_register() -> Register { RDI }

    #[inline]
    pub unsafe fn cache_type_register() -> Register { R8 }

    #[inline]
    pub unsafe fn slot_register() -> Register { RCX }
}

impl KeyedHasICBaselineDescriptor {
    #[inline]
    pub unsafe fn receiver_register() -> Register { INTERPRETER_ACCUMULATOR_REGISTER }

    #[inline]
    pub unsafe fn name_register() -> Register { RDX }

    #[inline]
    pub unsafe fn slot_register() -> Register { RCX }
}

impl KeyedHasICWithVectorDescriptor {
    #[inline]
    pub unsafe fn vector_register() -> Register { RBX }
}

impl LoadWithReceiverAndVectorDescriptor {
    #[inline]
    pub unsafe fn lookup_start_object_register() -> Register { RDI }
}

impl StoreDescriptor {
    #[inline]
    pub unsafe fn receiver_register() -> Register { RDX }

    #[inline]
    pub unsafe fn name_register() -> Register { RCX }

    #[inline]
    pub unsafe fn value_register() -> Register { RAX }

    #[inline]
    pub unsafe fn slot_register() -> Register { RDI }
}

impl StoreWithVectorDescriptor {
    #[inline]
    pub unsafe fn vector_register() -> Register { RBX }
}

impl DefineKeyedOwnDescriptor {
    #[inline]
    pub unsafe fn flags_register() -> Register { R11 }
}

impl StoreTransitionDescriptor {
    #[inline]
    pub unsafe fn map_register() -> Register { R11 }
}

impl CallApiGetterDescriptor {
    #[inline]
    pub unsafe fn name_register() -> Register { (*C_ARG_REGS.p())[0] }

    #[inline]
    pub unsafe fn callback_register() -> Register { RBX }
}

impl GrowArrayElementsDescriptor {
    #[inline]
    pub unsafe fn object_register() -> Register { RAX }

    #[inline]
    pub unsafe fn key_register() -> Register { RBX }
}

impl BaselineLeaveFrameDescriptor {
    #[inline]
    pub unsafe fn params_size_register() -> Register { RBX }

    #[inline]
    pub unsafe fn weight_register() -> Register { RCX }
}

impl MaglevOptimizeCodeOrTailCallOptimizedCodeSlotDescriptor {
    #[inline]
    pub unsafe fn flags_register() -> Register { R8 }

    #[inline]
    pub unsafe fn feedback_vector_register() -> Register { R9 }

    #[inline]
    pub unsafe fn temporary_register() -> Register { R11 }
}

impl TypeConversionDescriptor {
    #[inline]
    pub unsafe fn argument_register() -> Register { RAX }
}

impl TypeofDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 1> { register_array_with_first_reg(RAX) }
}

impl Registers<1> for TypeofDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 1> { TypeofDescriptor::registers() }
}

impl CallTrampolineDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // rax : number of arguments
        // rdi : the target to call
        register_array_with_first_reg_register(RDI, RAX)
    }
}

impl Registers<2> for CallTrampolineDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { CallTrampolineDescriptor::registers() }
}

impl CopyDataPropertiesWithExcludedPropertiesDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // rdi : the source
        // rax : the excluded property count
        register_array_with_first_reg_register(RDI, RAX)
    }
}

impl Registers<2> for CopyDataPropertiesWithExcludedPropertiesDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { CopyDataPropertiesWithExcludedPropertiesDescriptor::registers() }
}

impl CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rdi : the source
        // rax : the excluded property count
        // rcx : the excluded property base
        register_array_with_first_reg_register_register(RDI, RAX, RCX)
    }
}

impl Registers<3> for CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> {
        CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor::registers()
    }
}

impl CallVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rcx : arguments list length (untagged)
        // rbx : arguments list (FixedArray)
        register_array_with_first_reg_register_register_register_3(RDI, RAX, RCX, RBX)
    }
}

impl Registers<4> for CallVarargsDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { CallVarargsDescriptor::registers() }
}

impl CallForwardVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rax : number of arguments
        // rcx : start index (to support rest parameters)
        // rdi : the target to call
        register_array_with_first_reg_register_register(RDI, RAX, RCX)
    }
}

impl Registers<3> for CallForwardVarargsDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { CallForwardVarargsDescriptor::registers() }
}

impl CallFunctionTemplateDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        register_array_with_first_reg_register(RDX, RCX)
    }
}

impl Registers<2> for CallFunctionTemplateDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { CallFunctionTemplateDescriptor::registers() }
}

impl CallFunctionTemplateGenericDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        // rdi: topmost script-having context
        register_array_with_first_reg_register_register(RDX, RCX, RDI)
    }
}

impl Registers<3> for CallFunctionTemplateGenericDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { CallFunctionTemplateGenericDescriptor::registers() }
}

impl CallWithSpreadDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rbx : the object to spread
        register_array_with_first_reg_register_register(RDI, RAX, RBX)
    }
}

impl Registers<3> for CallWithSpreadDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { CallWithSpreadDescriptor::registers() }
}

impl CallWithArrayLikeDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // rdi : the target to call
        // rbx : the arguments list
        register_array_with_first_reg_register(RDI, RBX)
    }
}

impl Registers<2> for CallWithArrayLikeDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { CallWithArrayLikeDescriptor::registers() }
}

impl ConstructVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 5> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rdx : the new target
        // rcx : arguments list length (untagged)
        // rbx : arguments list (FixedArray)
        register_array_with_first_reg_register_register_register_2(RDI, RDX, RAX, RCX, RBX)
    }
}

impl Registers<5> for ConstructVarargsDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 5> { ConstructVarargsDescriptor::registers() }
}

impl ConstructForwardVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        // rax : number of arguments
        // rdx : the new target
        // rcx : start index (to support rest parameters)
        // rdi : the target to call
        register_array_with_first_reg_register_register_register_3(RDI, RDX, RAX, RCX)
    }
}

impl Registers<4> for ConstructForwardVarargsDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { ConstructForwardVarargsDescriptor::registers() }
}

impl ConstructWithSpreadDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rdx : the new target
        // rbx : the object to spread
        register_array_with_first_reg_register_register_register_3(RDI, RDX, RAX, RBX)
    }
}

impl Registers<4> for ConstructWithSpreadDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { ConstructWithSpreadDescriptor::registers() }
}

impl ConstructWithArrayLikeDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rdi : the target to call
        // rdx : the new target
        // rbx : the arguments list
        register_array_with_first_reg_register_register(RDI, RDX, RBX)
    }
}

impl Registers<3> for ConstructWithArrayLikeDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { ConstructWithArrayLikeDescriptor::registers() }
}

impl ConstructStubDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // rax : number of arguments
        // rdx : the new target
        // rdi : the target to call
        register_array_with_first_reg_register_register(RDI, RDX, RAX)
    }
}

impl Registers<3> for ConstructStubDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { ConstructStubDescriptor::registers() }
}

impl AbortDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 1> { register_array_with_first_reg(RDX) }
}

impl Registers<1> for AbortDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 1> { AbortDescriptor::registers() }
}

impl CompareDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> { register_array_with_first_reg_register(RDX, RAX) }
}

impl Registers<2> for CompareDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { CompareDescriptor::registers() }
}

impl BinaryOpDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> { register_array_with_first_reg_register(RDX, RAX) }
}

impl Registers<2> for BinaryOpDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { BinaryOpDescriptor::registers() }
}

impl CompareBaselineDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> { register_array_with_first_reg_register_register(RDX, RAX, RBX) }
}

impl Registers<3> for CompareBaselineDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { CompareBaselineDescriptor::registers() }
}

impl CompareAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        register_array_with_first_reg_register_register_register_3(RDX, RAX, RBX, RDI)
    }
}

impl Registers<4> for CompareAndTryPatchCodeDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { CompareAndTryPatchCodeDescriptor::registers() }
}

impl BinaryOpAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        register_array_with_first_reg_register_register_register_3(RDX, RAX, RBX, RDI)
    }
}

impl Registers<4> for BinaryOpAndTryPatchCodeDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { BinaryOpAndTryPatchCodeDescriptor::registers() }
}

impl UnaryOpAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> { register_array_with_first_reg_register_register(RAX, RBX, RDI) }
}

impl Registers<3> for UnaryOpAndTryPatchCodeDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { UnaryOpAndTryPatchCodeDescriptor::registers() }
}

impl CompareWithEmbeddedFeedbackOffsetDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> { register_array_with_first_reg_register_register(RDX, RAX, RBX) }
}

impl Registers<3> for CompareWithEmbeddedFeedbackOffsetDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { CompareWithEmbeddedFeedbackOffsetDescriptor::registers() }
}

impl BinaryOpBaselineDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> { register_array_with_first_reg_register_register(RDX, RAX, RBX) }
}

impl Registers<3> for BinaryOpBaselineDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { BinaryOpBaselineDescriptor::registers() }
}

impl BinaryOpWithEmbeddedFeedbackOffsetDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> { register_array_with_first_reg_register_register(RDX, RAX, RBX) }
}

impl Registers<3> for BinaryOpWithEmbeddedFeedbackOffsetDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { BinaryOpWithEmbeddedFeedbackOffsetDescriptor::registers() }
}

impl CallApiCallbackOptimizedDescriptor {
    #[inline]
    pub unsafe fn api_function_address_register() -> Register { RDX }

    #[inline]
    pub unsafe fn actual_arguments_count_register() -> Register { RCX }

    #[inline]
    pub unsafe fn function_template_info_register() -> Register { RBX }
}

impl CallApiCallbackGenericDescriptor {
    #[inline]
    pub unsafe fn actual_arguments_count_register() -> Register { RCX }

    #[inline]
    pub unsafe fn function_template_info_register() -> Register { RBX }

    #[inline]
    pub unsafe fn topmost_script_having_context_register() -> Register { RDX }
}

impl InterpreterDispatchDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 4> {
        register_array_with_first_reg_register_register_register_3(
            INTERPRETER_ACCUMULATOR_REGISTER,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            INTERPRETER_BYTECODE_ARRAY_REGISTER,
            INTERPRETER_DISPATCH_TABLE_REGISTER,
        )
    }
}

impl Registers<4> for InterpreterDispatchDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 4> { InterpreterDispatchDescriptor::registers() }
}

impl InterpreterPushArgsThenCallDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 3> {
        // the target callable to be call
        register_array_with_first_reg_register_register(
            /* argument count */ RAX, /* address of first argument */ RBX, RDI,
        )
    }
}

impl Registers<3> for InterpreterPushArgsThenCallDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 3> { InterpreterPushArgsThenCallDescriptor::registers() }
}

impl InterpreterPushArgsThenConstructDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 5> {
        // allocation site feedback if available, undefined otherwise
        register_array_with_first_reg_register_register_register_2(
            /* argument count */ RAX, /* address of first argument */ RCX,
            /* constructor to call */ RDI, /* new target */ RDX, RBX,
        )
    }
}

impl Registers<5> for InterpreterPushArgsThenConstructDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 5> { InterpreterPushArgsThenConstructDescriptor::registers() }
}

impl ConstructForwardAllArgsDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // new target
        register_array_with_first_reg_register(/* constructor to call */ RDI, RDX)
    }
}

impl Registers<2> for ConstructForwardAllArgsDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { ConstructForwardAllArgsDescriptor::registers() }
}

impl ResumeGeneratorDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        // the JSGeneratorObject / JSAsyncGeneratorObject to resume
        register_array_with_first_reg_register(/* the value to pass to the generator */ RAX, RDX)
    }
}

impl Registers<2> for ResumeGeneratorDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { ResumeGeneratorDescriptor::registers() }
}

impl RunMicrotasksEntryDescriptor {
    #[inline]
    pub unsafe fn registers() -> array<Register, 2> {
        register_array_with_first_reg_register((*C_ARG_REGS.p())[0], (*C_ARG_REGS.p())[1])
    }
}

impl Registers<2> for RunMicrotasksEntryDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 2> { RunMicrotasksEntryDescriptor::registers() }
}

impl WasmJSToWasmWrapperDescriptor {
    /// Only the first parameter, `WrapperBuffer` gets passed over a register, the
    /// instance and the js-array get passed over the stack. The reason is that
    /// these parameters get forwarded to another function, and GC's may happen
    /// until this other function gets called. By passing these parameters over the
    /// stack the references get scanned as part of the caller frame, and the GC
    /// does not have to scan anything on the `WasmJSToWasmWrapper` frame.
    #[inline]
    pub unsafe fn registers() -> array<Register, 1> {
        // Arbitrarily picked register.
        register_array_with_first_reg(RDI)
    }
}

impl Registers<1> for WasmJSToWasmWrapperDescriptor {
    #[inline(always)]
    unsafe fn registers() -> array<Register, 1> { WasmJSToWasmWrapperDescriptor::registers() }
}
