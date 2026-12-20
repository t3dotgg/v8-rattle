// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/interface-descriptors-x64-inl.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::codegen::interface_descriptors::{
    AbortDescriptor, BaselineLeaveFrameDescriptor, BinaryOpAndTryPatchCodeDescriptor, BinaryOpDescriptor,
    BinaryOp_BaselineDescriptor, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor, CallApiCallbackGenericDescriptor,
    CallApiCallbackOptimizedDescriptor, CallApiGetterDescriptor, CallForwardVarargsDescriptor,
    CallFunctionTemplateDescriptor, CallFunctionTemplateGenericDescriptor, CallInterfaceDescriptor,
    CallTrampolineDescriptor, CallVarargsDescriptor, CallWithArrayLikeDescriptor, CallWithSpreadDescriptor,
    CompareAndTryPatchCodeDescriptor, CompareDescriptor, Compare_BaselineDescriptor,
    Compare_WithEmbeddedFeedbackOffsetDescriptor, ConstructForwardAllArgsDescriptor, ConstructForwardVarargsDescriptor,
    ConstructStubDescriptor, ConstructVarargsDescriptor, ConstructWithArrayLikeDescriptor,
    ConstructWithSpreadDescriptor, CopyDataPropertiesWithExcludedPropertiesDescriptor,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor, DefineKeyedOwnDescriptor,
    DoubleRegisterArray_XMMRegister_b5e3, EnumeratedKeyedLoadBaselineDescriptor, GrowArrayElementsDescriptor,
    InterpreterDispatchDescriptor, InterpreterPushArgsThenCallDescriptor, InterpreterPushArgsThenConstructDescriptor,
    KeyedHasICBaselineDescriptor, KeyedHasICWithVectorDescriptor, KeyedLoadBaselineDescriptor,
    KeyedLoadWithVectorDescriptor, LoadDescriptor, LoadWithReceiverAndVectorDescriptor, LoadWithVectorDescriptor,
    MaglevOptimizeCodeOrTailCallOptimizedCodeSlotDescriptor, RegisterArray_Register_680,
    RegisterArray_Register_Register, RegisterArray_Register_Register_Register,
    RegisterArray_Register_Register_Register_680, RegisterArray_Register_e0e1, RegisterArray_Register_fac1,
    ResumeGeneratorDescriptor, RunMicrotasksEntryDescriptor, StoreDescriptor, StoreTransitionDescriptor,
    StoreWithVectorDescriptor, TypeConversionDescriptor, TypeofDescriptor, UnaryOpAndTryPatchCodeDescriptor,
    WasmJSToWasmWrapperDescriptor, WriteBarrierDescriptor,
};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kCArgRegs, kInterpreterAccumulatorRegister, kInterpreterBytecodeArrayRegister,
    kInterpreterBytecodeOffsetRegister, kInterpreterDispatchTableRegister, r11, r8, r9, rax, rbx, rcx, rdi, rdx, rsi,
    xmm0, xmm1, xmm2, xmm3, xmm4, xmm5, xmm6,
};

impl CallInterfaceDescriptor {
    /// Helper for defining the default register set.
    ///
    /// Use auto for the return type to allow different architectures to have
    /// differently sized default register arrays.
    #[inline]
    pub unsafe fn DefaultRegisterArray() -> __Cr_array_b7f31<Register, 5> {
        let registers = RegisterArray_Register_fac1(rax, rbx, rcx, rdx, rdi);
        registers
    }

    #[inline]
    pub unsafe fn DefaultDoubleRegisterArray() -> __Cr_array_b7f31<XMMRegister, 7> {
        let registers = DoubleRegisterArray_XMMRegister_b5e3(xmm0, xmm1, xmm2, xmm3, xmm4, xmm5, xmm6);
        registers
    }
}

impl WriteBarrierDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 6> {
        RegisterArray_Register_e0e1(rdi, rbx, rdx, rcx, rax, rsi)
    }
}

impl LoadDescriptor {
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    #[inline]
    pub unsafe fn NameRegister() -> Register { rcx }

    #[inline]
    pub unsafe fn SlotRegister() -> Register { rax }
}

impl LoadWithVectorDescriptor {
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl KeyedLoadBaselineDescriptor {
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    #[inline]
    pub unsafe fn NameRegister() -> Register { kInterpreterAccumulatorRegister }

    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedLoadWithVectorDescriptor {
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl EnumeratedKeyedLoadBaselineDescriptor {
    #[inline]
    pub unsafe fn EnumIndexRegister() -> Register { rdi }

    #[inline]
    pub unsafe fn CacheTypeRegister() -> Register { r8 }

    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedHasICBaselineDescriptor {
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { kInterpreterAccumulatorRegister }

    #[inline]
    pub unsafe fn NameRegister() -> Register { rdx }

    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedHasICWithVectorDescriptor {
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl LoadWithReceiverAndVectorDescriptor {
    #[inline]
    pub unsafe fn LookupStartObjectRegister() -> Register { rdi }
}

impl StoreDescriptor {
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    #[inline]
    pub unsafe fn NameRegister() -> Register { rcx }

    #[inline]
    pub unsafe fn ValueRegister() -> Register { rax }

    #[inline]
    pub unsafe fn SlotRegister() -> Register { rdi }
}

impl StoreWithVectorDescriptor {
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl DefineKeyedOwnDescriptor {
    #[inline]
    pub unsafe fn FlagsRegister() -> Register { r11 }
}

impl StoreTransitionDescriptor {
    #[inline]
    pub unsafe fn MapRegister() -> Register { r11 }
}

impl CallApiGetterDescriptor {
    #[inline]
    pub unsafe fn NameRegister() -> Register { (*kCArgRegs.p())[0] }

    #[inline]
    pub unsafe fn CallbackRegister() -> Register { rbx }
}

impl GrowArrayElementsDescriptor {
    #[inline]
    pub unsafe fn ObjectRegister() -> Register { rax }

    #[inline]
    pub unsafe fn KeyRegister() -> Register { rbx }
}

impl BaselineLeaveFrameDescriptor {
    #[inline]
    pub unsafe fn ParamsSizeRegister() -> Register { rbx }

    #[inline]
    pub unsafe fn WeightRegister() -> Register { rcx }
}

impl MaglevOptimizeCodeOrTailCallOptimizedCodeSlotDescriptor {
    #[inline]
    pub unsafe fn FlagsRegister() -> Register { r8 }

    #[inline]
    pub unsafe fn FeedbackVectorRegister() -> Register { r9 }

    #[inline]
    pub unsafe fn TemporaryRegister() -> Register { r11 }
}

impl TypeConversionDescriptor {
    #[inline]
    pub unsafe fn ArgumentRegister() -> Register { rax }
}

impl TypeofDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> { RegisterArray_Register_680(rax) }
}

impl CallTrampolineDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rax : number of arguments
        // rdi : the target to call
        RegisterArray_Register_Register_Register_680(rdi, rax)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdi : the source
        // rax : the excluded property count
        RegisterArray_Register_Register_Register_680(rdi, rax)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdi : the source
        // rax : the excluded property count
        // rcx : the excluded property base
        RegisterArray_Register_Register(rdi, rax, rcx)
    }
}

impl CallVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rcx : arguments list length (untagged)
        // rbx : arguments list (FixedArray)
        RegisterArray_Register_Register_Register(rdi, rax, rcx, rbx)
    }
}

impl CallForwardVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments
        // rcx : start index (to support rest parameters)
        // rdi : the target to call
        RegisterArray_Register_Register(rdi, rax, rcx)
    }
}

impl CallFunctionTemplateDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        RegisterArray_Register_Register_Register_680(rdx, rcx)
    }
}

impl CallFunctionTemplateGenericDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        // rdi: topmost script-having context
        RegisterArray_Register_Register(rdx, rcx, rdi)
    }
}

impl CallWithSpreadDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rbx : the object to spread
        RegisterArray_Register_Register(rdi, rax, rbx)
    }
}

impl CallWithArrayLikeDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdi : the target to call
        // rbx : the arguments list
        RegisterArray_Register_Register_Register_680(rdi, rbx)
    }
}

impl ConstructVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 5> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rdx : the new target
        // rcx : arguments list length (untagged)
        // rbx : arguments list (FixedArray)
        RegisterArray_Register_fac1(rdi, rdx, rax, rcx, rbx)
    }
}

impl ConstructForwardVarargsDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        // rax : number of arguments
        // rdx : the new target
        // rcx : start index (to support rest parameters)
        // rdi : the target to call
        RegisterArray_Register_Register_Register(rdi, rdx, rax, rcx)
    }
}

impl ConstructWithSpreadDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rdx : the new target
        // rbx : the object to spread
        RegisterArray_Register_Register_Register(rdi, rdx, rax, rbx)
    }
}

impl ConstructWithArrayLikeDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdi : the target to call
        // rdx : the new target
        // rbx : the arguments list
        RegisterArray_Register_Register(rdi, rdx, rbx)
    }
}

impl ConstructStubDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments
        // rdx : the new target
        // rdi : the target to call
        RegisterArray_Register_Register(rdi, rdx, rax)
    }
}

impl AbortDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> { RegisterArray_Register_680(rdx) }
}

impl CompareDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rdx, rax)
    }
}

impl BinaryOpDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rdx, rax)
    }
}

impl Compare_BaselineDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl CompareAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        RegisterArray_Register_Register_Register(rdx, rax, rbx, rdi)
    }
}

impl BinaryOpAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        RegisterArray_Register_Register_Register(rdx, rax, rbx, rdi)
    }
}

impl UnaryOpAndTryPatchCodeDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rax, rbx, rdi) }
}

impl Compare_WithEmbeddedFeedbackOffsetDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl BinaryOp_BaselineDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl BinaryOp_WithEmbeddedFeedbackOffsetDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl CallApiCallbackOptimizedDescriptor {
    #[inline]
    pub unsafe fn ApiFunctionAddressRegister() -> Register { rdx }

    #[inline]
    pub unsafe fn ActualArgumentsCountRegister() -> Register { rcx }

    #[inline]
    pub unsafe fn FunctionTemplateInfoRegister() -> Register { rbx }
}

impl CallApiCallbackGenericDescriptor {
    #[inline]
    pub unsafe fn ActualArgumentsCountRegister() -> Register { rcx }

    #[inline]
    pub unsafe fn FunctionTemplateInfoRegister() -> Register { rbx }

    #[inline]
    pub unsafe fn TopmostScriptHavingContextRegister() -> Register { rdx }
}

impl InterpreterDispatchDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        RegisterArray_Register_Register_Register(
            kInterpreterAccumulatorRegister,
            kInterpreterBytecodeOffsetRegister,
            kInterpreterBytecodeArrayRegister,
            kInterpreterDispatchTableRegister,
        )
    }
}

impl InterpreterPushArgsThenCallDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // the target callable to be call
        RegisterArray_Register_Register(/* argument count */ rax, /* address of first argument */ rbx, rdi)
    }
}

impl InterpreterPushArgsThenConstructDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 5> {
        // allocation site feedback if available, undefined otherwise
        RegisterArray_Register_fac1(
            /* argument count */ rax, /* address of first argument */ rcx,
            /* constructor to call */ rdi, /* new target */ rdx, rbx,
        )
    }
}

impl ConstructForwardAllArgsDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // new target
        RegisterArray_Register_Register_Register_680(/* constructor to call */ rdi, rdx)
    }
}

impl ResumeGeneratorDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // the JSGeneratorObject / JSAsyncGeneratorObject to resume
        RegisterArray_Register_Register_Register_680(/* the value to pass to the generator */ rax, rdx)
    }
}

impl RunMicrotasksEntryDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680((*kCArgRegs.p())[0], (*kCArgRegs.p())[1])
    }
}

impl WasmJSToWasmWrapperDescriptor {
    /// Only the first parameter, `WrapperBuffer` gets passed over a register, the
    /// instance and the js-array get passed over the stack. The reason is that
    /// these parameters get forwarded to another function, and GC's may happen
    /// until this other function gets called. By passing these parameters over the
    /// stack the references get scanned as part of the caller frame, and the GC
    /// does not have to scan anything on the `WasmJSToWasmWrapper` frame.
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> {
        // Arbitrarily picked register.
        RegisterArray_Register_680(rdi)
    }
}
