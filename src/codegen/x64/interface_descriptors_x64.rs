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
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 6> {
        RegisterArray_Register_e0e1(rdi, rbx, rdx, rcx, rax, rsi)
    }
}

impl LoadDescriptor {
    // static
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    // static
    #[inline]
    pub unsafe fn NameRegister() -> Register { rcx }

    // static
    #[inline]
    pub unsafe fn SlotRegister() -> Register { rax }
}

impl LoadWithVectorDescriptor {
    // static
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl KeyedLoadBaselineDescriptor {
    // static
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    // static
    #[inline]
    pub unsafe fn NameRegister() -> Register { kInterpreterAccumulatorRegister }

    // static
    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedLoadWithVectorDescriptor {
    // static
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl EnumeratedKeyedLoadBaselineDescriptor {
    // static
    #[inline]
    pub unsafe fn EnumIndexRegister() -> Register { rdi }

    // static
    #[inline]
    pub unsafe fn CacheTypeRegister() -> Register { r8 }

    // static
    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedHasICBaselineDescriptor {
    // static
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { kInterpreterAccumulatorRegister }

    // static
    #[inline]
    pub unsafe fn NameRegister() -> Register { rdx }

    // static
    #[inline]
    pub unsafe fn SlotRegister() -> Register { rcx }
}

impl KeyedHasICWithVectorDescriptor {
    // static
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl LoadWithReceiverAndVectorDescriptor {
    // static
    #[inline]
    pub unsafe fn LookupStartObjectRegister() -> Register { rdi }
}

impl StoreDescriptor {
    // static
    #[inline]
    pub unsafe fn ReceiverRegister() -> Register { rdx }

    // static
    #[inline]
    pub unsafe fn NameRegister() -> Register { rcx }

    // static
    #[inline]
    pub unsafe fn ValueRegister() -> Register { rax }

    // static
    #[inline]
    pub unsafe fn SlotRegister() -> Register { rdi }
}

impl StoreWithVectorDescriptor {
    // static
    #[inline]
    pub unsafe fn VectorRegister() -> Register { rbx }
}

impl DefineKeyedOwnDescriptor {
    // static
    #[inline]
    pub unsafe fn FlagsRegister() -> Register { r11 }
}

impl StoreTransitionDescriptor {
    // static
    #[inline]
    pub unsafe fn MapRegister() -> Register { r11 }
}

impl CallApiGetterDescriptor {
    // static
    #[inline]
    pub unsafe fn NameRegister() -> Register { (*kCArgRegs.p())[0] }

    // static
    #[inline]
    pub unsafe fn CallbackRegister() -> Register { rbx }
}

impl GrowArrayElementsDescriptor {
    // static
    #[inline]
    pub unsafe fn ObjectRegister() -> Register { rax }

    // static
    #[inline]
    pub unsafe fn KeyRegister() -> Register { rbx }
}

impl BaselineLeaveFrameDescriptor {
    // static
    #[inline]
    pub unsafe fn ParamsSizeRegister() -> Register { rbx }

    // static
    #[inline]
    pub unsafe fn WeightRegister() -> Register { rcx }
}

impl MaglevOptimizeCodeOrTailCallOptimizedCodeSlotDescriptor {
    // static
    #[inline]
    pub unsafe fn FlagsRegister() -> Register { r8 }

    // static
    #[inline]
    pub unsafe fn FeedbackVectorRegister() -> Register { r9 }

    // static
    #[inline]
    pub unsafe fn TemporaryRegister() -> Register { r11 }
}

impl TypeConversionDescriptor {
    // static
    #[inline]
    pub unsafe fn ArgumentRegister() -> Register { rax }
}

impl TypeofDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> { RegisterArray_Register_680(rax) }
}

impl CallTrampolineDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rax : number of arguments
        // rdi : the target to call
        RegisterArray_Register_Register_Register_680(rdi, rax)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdi : the source
        // rax : the excluded property count
        RegisterArray_Register_Register_Register_680(rdi, rax)
    }
}

impl CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdi : the source
        // rax : the excluded property count
        // rcx : the excluded property base
        RegisterArray_Register_Register(rdi, rax, rcx)
    }
}

impl CallVarargsDescriptor {
    // static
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
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments
        // rcx : start index (to support rest parameters)
        // rdi : the target to call
        RegisterArray_Register_Register(rdi, rax, rcx)
    }
}

impl CallFunctionTemplateDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        RegisterArray_Register_Register_Register_680(rdx, rcx)
    }
}

impl CallFunctionTemplateGenericDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdx: the function template info
        // rcx: number of arguments (on the stack)
        // rdi: topmost script-having context
        RegisterArray_Register_Register(rdx, rcx, rdi)
    }
}

impl CallWithSpreadDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments (on the stack)
        // rdi : the target to call
        // rbx : the object to spread
        RegisterArray_Register_Register(rdi, rax, rbx)
    }
}

impl CallWithArrayLikeDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        // rdi : the target to call
        // rbx : the arguments list
        RegisterArray_Register_Register_Register_680(rdi, rbx)
    }
}

impl ConstructVarargsDescriptor {
    // static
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
    // static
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
    // static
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
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rdi : the target to call
        // rdx : the new target
        // rbx : the arguments list
        RegisterArray_Register_Register(rdi, rdx, rbx)
    }
}

impl ConstructStubDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> {
        // rax : number of arguments
        // rdx : the new target
        // rdi : the target to call
        RegisterArray_Register_Register(rdi, rdx, rax)
    }
}

impl AbortDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> { RegisterArray_Register_680(rdx) }
}

impl CompareDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rdx, rax)
    }
}

impl BinaryOpDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rdx, rax)
    }
}

impl Compare_BaselineDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl CompareAndTryPatchCodeDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        RegisterArray_Register_Register_Register(rdx, rax, rbx, rdi)
    }
}

impl BinaryOpAndTryPatchCodeDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 4> {
        RegisterArray_Register_Register_Register(rdx, rax, rbx, rdi)
    }
}

impl UnaryOpAndTryPatchCodeDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rax, rbx, rdi) }
}

impl Compare_WithEmbeddedFeedbackOffsetDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl BinaryOp_BaselineDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl BinaryOp_WithEmbeddedFeedbackOffsetDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rdx, rax, rbx) }
}

impl CallApiCallbackOptimizedDescriptor {
    // static
    #[inline]
    pub unsafe fn ApiFunctionAddressRegister() -> Register { rdx }

    // static
    #[inline]
    pub unsafe fn ActualArgumentsCountRegister() -> Register { rcx }

    // static
    #[inline]
    pub unsafe fn FunctionTemplateInfoRegister() -> Register { rbx }
}

impl CallApiCallbackGenericDescriptor {
    // static
    #[inline]
    pub unsafe fn ActualArgumentsCountRegister() -> Register { rcx }

    // static
    #[inline]
    pub unsafe fn FunctionTemplateInfoRegister() -> Register { rbx }

    // static
    #[inline]
    pub unsafe fn TopmostScriptHavingContextRegister() -> Register { rdx }
}

impl InterpreterDispatchDescriptor {
    // static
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
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 3> { RegisterArray_Register_Register(rax, rbx, rdi) }
}

impl InterpreterPushArgsThenConstructDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 5> { RegisterArray_Register_fac1(rax, rcx, rdi, rdx, rbx) }
}

impl ConstructForwardAllArgsDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rdi, rdx)
    }
}

impl ResumeGeneratorDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680(rax, rdx)
    }
}

impl RunMicrotasksEntryDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 2> {
        RegisterArray_Register_Register_Register_680((*kCArgRegs.p())[0], (*kCArgRegs.p())[1])
    }
}

impl WasmJSToWasmWrapperDescriptor {
    #[inline]
    pub unsafe fn registers() -> __Cr_array_b7f31<Register, 1> {
        // Arbitrarily picked register.
        RegisterArray_Register_680(rdi)
    }
}
