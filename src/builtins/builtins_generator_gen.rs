// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-generator-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncModuleEvaluate_InterfaceDescriptor, Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices,
    Builtin_GeneratorPrototypeNext_InterfaceDescriptor,
    Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    Builtin_GeneratorPrototypeReturn_InterfaceDescriptor,
    Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    Builtin_GeneratorPrototypeThrow_InterfaceDescriptor,
    Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_dc6de;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_28468, __Cr_source_location___impl_value_47f80,
    __Cr_source_location___impl_value_629e3, __Cr_source_location___impl_value_7ee33,
    __Cr_source_location___impl_value_8221d, __Cr_source_location___impl_value_97a84,
    __Cr_source_location___impl_value_c0bba, __Cr_source_location___impl_value_dd1e6,
    __Cr_source_location___impl_value_fe0a1,
};
use crate::src::builtins::copies::src::codegen::tnode::TNode_JSGeneratorObject;
use crate::src::builtins::copies::src::compiler::code_assembler::CodeAssembler_CheckedNode_Object_1;
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::interface_descriptors::{
    ResumeGeneratorBaselineDescriptor, ResumeGeneratorBaselineDescriptor_ParameterIndices, ResumeGeneratorDescriptor,
    ResumeGeneratorDescriptor_ParameterIndices, SuspendGeneratorBaselineDescriptor,
    SuspendGeneratorBaselineDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_Context, TNode_FixedArray, TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT,
    TNode_IntegralT, TNode_JSAny, TNode_Object, TNode_RawPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::goto_hint;
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::instance_type::{JS_ASYNC_FUNCTION_OBJECT_TYPE, JS_GENERATOR_OBJECT_TYPE};
use crate::src::objects::js_generator::{JSGeneratorObject, JSGeneratorObject_ResumeMode};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl GeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn LoadParameterCountWithoutReceiverFromBaseline(this: *mut Self) -> TNode_IntPtrT {
        let parameter_count = CodeStubAssembler::LoadBytecodeArrayParameterCountWithoutReceiver(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
        );
        CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(parameter_count),
            )),
        )
    }

    pub unsafe fn InnerResume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode_JSGeneratorObject,
        value: TNode_Object,
        context: TNode_Context,
        resume_mode: JSGeneratorObject_ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = CodeStubAssembler::LoadObjectField_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
        );
        let mut if_receiverisclosed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_receiverisclosed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisclosed = rt::guard(&raw mut if_receiverisclosed);
        let mut if_receiverisrunning = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_receiverisrunning,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisrunning = rt::guard(&raw mut if_receiverisrunning);
        let closed =
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, JSGeneratorObject::kGeneratorClosed);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            &raw mut if_receiverisclosed,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiLessThan(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            &raw mut if_receiverisrunning,
            goto_hint::kNone,
        );
        // Remember the {resume_mode} for the {receiver}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::SmiConstant_ResumeMode(&raw mut (*this).base.base_CodeAssembler, resume_mode),
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut if_final_return = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_final_return,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_final_return = rt::guard(&raw mut if_final_return);
        let mut result = TNode_JSAny::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeAssembler::CallBuiltin_JSAny_7db4(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode_Object::new_Context(context),
                value,
                receiver,
            );
        }
        // If the generator is not suspended (i.e., its state is 'executing'),
        // close it and wrap the return value in IteratorResult.
        let result_continuation = CodeStubAssembler::LoadObjectField_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
        );
        let executing = CodeAssembler::SmiConstant(
            &raw mut (*this).base.base_CodeAssembler,
            JSGeneratorObject::kGeneratorExecuting,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                result_continuation,
                executing,
            )),
            &raw mut if_final_return,
            goto_hint::kNone,
        );
        CodeStubArguments::PopAndReturn(args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_final_return);
        // Close the generator.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            closed,
        );
        // Return the wrapped result.
        CodeStubArguments::PopAndReturn(
            args,
            CodeAssembler::CallBuiltin_JSAny_b0fa(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CreateIterResultObject,
                TNode_Object::new_Context(context),
                result,
                CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_receiverisclosed);
        // The {receiver} is closed already.
        let mut builtin_result = TNode_JSAny::new();
        match resume_mode {
            JSGeneratorObject::kNext => {
                builtin_result = CodeAssembler::CallBuiltin_JSAny_3e6f(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CreateIterResultObject,
                    TNode_Object::new_Context(context),
                    CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
                    CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
                );
            }
            JSGeneratorObject::kReturn => {
                builtin_result = CodeAssembler::CallBuiltin_JSAny_ae62(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CreateIterResultObject,
                    TNode_Object::new_Context(context),
                    value,
                    CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
                );
            }
            JSGeneratorObject::kThrow => {
                builtin_result = CodeAssembler::CallRuntime_JSAny_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kThrow,
                    TNode_Object::new_Context(context),
                    value,
                );
            }
            JSGeneratorObject::kRethrow => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JSGeneratorObject::kNextTrySkipAlloc | JSGeneratorObject::kNextAllocSkipped => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        CodeStubArguments::PopAndReturn(args, builtin_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_receiverisrunning);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kGeneratorRunning,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            closed,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    pub unsafe fn GeneratorPrototypeResume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode_Object,
        value: TNode_Object,
        context: TNode_Context,
        resume_mode: JSGeneratorObject_ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is actually a JSGeneratorObject.
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            JS_GENERATOR_OBJECT_TYPE,
            method_name,
        );
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, receiver, rt::EMPTY.as_ptr()),
        );
        Self::InnerResume(this, args, generator, value, context, resume_mode, method_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncModuleEvaluateAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncModuleEvaluateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncModuleEvaluateAssembler) { AsyncModuleEvaluateAssembler::dtor(this) }
}

impl AsyncModuleEvaluateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncModuleEvaluateImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_AsyncModuleEvaluate_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let value = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncModuleEvaluate_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28468.p() }),
        );
        // AsyncModules act like JSAsyncFunctions. Thus we check here
        // that the {receiver} is a JSAsyncFunction.
        let method_name: *const i8 = c"[AsyncModule].evaluate".as_ptr();
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base,
            context,
            receiver,
            JS_ASYNC_FUNCTION_OBJECT_TYPE,
            method_name,
        );
        let async_function = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAsyncFunctionObject_JSAsyncFunctionObject(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        GeneratorBuiltinsAssembler::InnerResume(
            this as *mut GeneratorBuiltinsAssembler,
            &raw mut args,
            TNode_JSGeneratorObject::new_JSAsyncFunctionObject(async_function),
            value,
            context,
            JSGeneratorObject::kNext,
            method_name,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn AsyncModuleEvaluate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncModuleEvaluateAssembler);
        AsyncModuleEvaluateAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncModuleEvaluate".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            156,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AsyncModuleEvaluate);
        AsyncModuleEvaluateAssembler::GenerateAsyncModuleEvaluateImpl(&raw mut assembler);
    }

    pub unsafe fn GeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GeneratorPrototypeNextAssembler);
        GeneratorPrototypeNextAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            177,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::GeneratorPrototypeNext);
        GeneratorPrototypeNextAssembler::GenerateGeneratorPrototypeNextImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeNextAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for GeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeNextAssembler) { GeneratorPrototypeNextAssembler::dtor(this) }
}

impl GeneratorPrototypeNextAssembler {
    pub unsafe fn GenerateGeneratorPrototypeNextImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_GeneratorPrototypeNext_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let value = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ee33.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            &raw mut args,
            receiver,
            value,
            context,
            JSGeneratorObject::kNext,
            c"[Generator].prototype.next".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn GeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GeneratorPrototypeReturnAssembler);
        GeneratorPrototypeReturnAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::GeneratorPrototypeReturn);
        GeneratorPrototypeReturnAssembler::GenerateGeneratorPrototypeReturnImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeReturnAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for GeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeReturnAssembler) { GeneratorPrototypeReturnAssembler::dtor(this) }
}

impl GeneratorPrototypeReturnAssembler {
    pub unsafe fn GenerateGeneratorPrototypeReturnImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_GeneratorPrototypeReturn_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let value = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeReturn_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47f80.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            &raw mut args,
            receiver,
            value,
            context,
            JSGeneratorObject::kReturn,
            c"[Generator].prototype.return".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn GeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GeneratorPrototypeThrowAssembler);
        GeneratorPrototypeThrowAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            209,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::GeneratorPrototypeThrow);
        GeneratorPrototypeThrowAssembler::GenerateGeneratorPrototypeThrowImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeThrowAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for GeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeThrowAssembler) { GeneratorPrototypeThrowAssembler::dtor(this) }
}

impl GeneratorPrototypeThrowAssembler {
    pub unsafe fn GenerateGeneratorPrototypeThrowImpl(this: *mut Self) {
        let kExceptionArg: i32 = 0;
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_GeneratorPrototypeThrow_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let exception =
            TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, kExceptionArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeThrow_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8221d.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            &raw mut args,
            receiver,
            exception,
            context,
            JSGeneratorObject::kThrow,
            c"[Generator].prototype.throw".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn SuspendGeneratorBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SuspendGeneratorBaselineAssembler);
        SuspendGeneratorBaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SuspendGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            225,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::SuspendGeneratorBaseline);
        SuspendGeneratorBaselineAssembler::GenerateSuspendGeneratorBaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for SuspendGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendGeneratorBaselineAssembler) { SuspendGeneratorBaselineAssembler::dtor(this) }
}

impl SuspendGeneratorBaselineAssembler {
    pub unsafe fn GenerateSuspendGeneratorBaselineImpl(this: *mut Self) {
        let generator = Self::Parameter_JSGeneratorObject(
            this,
            SuspendGeneratorBaselineDescriptor::kGeneratorObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0bba.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(&raw mut (*this).base.base);
        TorqueGeneratedExportedMacrosAssembler::StoreJSGeneratorObjectContext(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            generator,
            context,
        );
        let parameter_count = GeneratorBuiltinsAssembler::LoadParameterCountWithoutReceiverFromBaseline(
            this as *mut GeneratorBuiltinsAssembler,
        );
        let suspend_id = CodeStubAssembler::SmiTag(
            &raw mut (*this).base.base,
            Self::UncheckedParameter_IntPtrT(this, SuspendGeneratorBaselineDescriptor::kSuspendId),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSGeneratorObjectContinuation(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            generator,
            suspend_id,
        );
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let bytecode_offset = CodeStubAssembler::SmiTag(
            &raw mut (*this).base.base,
            Self::UncheckedParameter_IntPtrT(this, SuspendGeneratorBaselineDescriptor::kBytecodeOffset),
        );
        // Avoid the write barrier by using the generic helper.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            bytecode_offset,
        );
        let parameters_and_registers =
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectParametersAndRegisters(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                generator,
            );
        let parameters_and_registers_length = CodeStubAssembler::LoadFixedArrayBaseLength(
            &raw mut (*this).base.base,
            TNode_FixedArrayBase::new_FixedArray(parameters_and_registers),
        );
        // Copy over the function parameters
        let parameter_base_index = CodeAssembler::IntPtrConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            Register::FromParameterIndex(0).ToOperand().wrapping_add(1) as isize,
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(parameter_count),
                TNode_WordT::new_IntPtrT(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer = CodeAssembler::LoadParentFramePointer(&raw mut (*this).base.base.base_CodeAssembler);
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut (*this).base.base,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                parameter_count,
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_1da8f(
                        t_1.p(),
                        SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254 {
                            this_: this,
                            parameter_base_index,
                            parent_frame_pointer,
                            parameters_and_registers,
                        },
                    );
                    t_1.live()
                },
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        // Iterate over register file and write values into array.
        // The mapping of register to array index must match that used in
        // BytecodeGraphBuilder::VisitResumeGenerator.
        let register_base_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            parameter_count,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                Register::new(0).ToOperand() as isize,
            ),
        );
        let register_count = Self::UncheckedParameter_IntPtrT(this, SuspendGeneratorBaselineDescriptor::kRegisterCount);
        let end_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            parameter_count,
            register_count,
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(end_index),
                TNode_WordT::new_IntPtrT(parameters_and_registers_length),
            ),
        );
        {
            rt::large_temp!(t_2, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_a7e0a(
                t_2.p(),
                SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272 {
                    this_: this,
                    register_base_index,
                    parent_frame_pointer,
                    parameters_and_registers,
                },
            );
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut (*this).base.base,
                parameter_count,
                end_index,
                t_2.live(),
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        // The return value is unused, defaulting to undefined.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSGeneratorObject {
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254 {
    pub this_: *mut SuspendGeneratorBaselineAssembler,
    pub parameter_base_index: TNode_IntPtrT,
    pub parent_frame_pointer: TNode_RawPtrT,
    pub parameters_and_registers: TNode_FixedArray,
}

impl SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let reg_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).parameter_base_index,
            index,
        );
        let value = CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).parent_frame_pointer.to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(&raw mut (*(*this).this_).base.base, reg_index),
        );
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            value,
            UPDATE_WRITE_BARRIER,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272 {
    pub this_: *mut SuspendGeneratorBaselineAssembler,
    pub register_base_index: TNode_IntPtrT,
    pub parent_frame_pointer: TNode_RawPtrT,
    pub parameters_and_registers: TNode_FixedArray,
}

impl SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let reg_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).register_base_index,
            index,
        );
        let value = CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).parent_frame_pointer.to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(&raw mut (*(*this).this_).base.base, reg_index),
        );
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            value,
            UPDATE_WRITE_BARRIER,
            0,
        );
    }
}

impl Generate {
    pub unsafe fn ResumeGeneratorBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ResumeGeneratorBaselineAssembler);
        ResumeGeneratorBaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            285,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ResumeGeneratorBaseline);
        ResumeGeneratorBaselineAssembler::GenerateResumeGeneratorBaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for ResumeGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorBaselineAssembler) { ResumeGeneratorBaselineAssembler::dtor(this) }
}

impl ResumeGeneratorBaselineAssembler {
    pub unsafe fn GenerateResumeGeneratorBaselineImpl(this: *mut Self) {
        let generator = Self::Parameter_JSGeneratorObject(
            this,
            ResumeGeneratorBaselineDescriptor::kGeneratorObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_629e3.p() }),
        );
        let parameter_count = GeneratorBuiltinsAssembler::LoadParameterCountWithoutReceiverFromBaseline(
            this as *mut GeneratorBuiltinsAssembler,
        );
        let parameters_and_registers =
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectParametersAndRegisters(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                generator,
            );
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        let register_base_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            parameter_count,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                Register::new(0).ToOperand() as isize,
            ),
        );
        let register_count = Self::UncheckedParameter_IntPtrT(this, ResumeGeneratorBaselineDescriptor::kRegisterCount);
        let end_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            parameter_count,
            register_count,
        );
        let parameters_and_registers_length = CodeStubAssembler::LoadFixedArrayBaseLength(
            &raw mut (*this).base.base,
            TNode_FixedArrayBase::new_FixedArray(parameters_and_registers),
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(end_index),
                TNode_WordT::new_IntPtrT(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer = CodeAssembler::LoadParentFramePointer(&raw mut (*this).base.base.base_CodeAssembler);
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_5ef8b(
                t_1.p(),
                ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda {
                    this_: this,
                    parameters_and_registers,
                    register_base_index,
                    parent_frame_pointer,
                },
            );
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut (*this).base.base,
                parameter_count,
                end_index,
                t_1.live(),
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectInputOrDebugPos(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                generator,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: ResumeGeneratorBaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSGeneratorObject {
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: ResumeGeneratorBaselineDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda {
    pub this_: *mut ResumeGeneratorBaselineAssembler,
    pub parameters_and_registers: TNode_FixedArray,
    pub register_base_index: TNode_IntPtrT,
    pub parent_frame_pointer: TNode_RawPtrT,
}

impl ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        let value = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            0,
        );
        let reg_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).register_base_index,
            index,
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            (*this).parent_frame_pointer,
            CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(&raw mut (*(*this).this_).base.base, reg_index),
            value,
        );
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            TNode_Object::new_ReadOnly_StaleRegister(CodeStubAssembler::StaleRegisterConstant(
                &raw mut (*(*this).this_).base.base,
            )),
            SKIP_WRITE_BARRIER,
            0,
        );
    }
}

impl Generate {
    pub unsafe fn ResumeGeneratorTrampoline_WithCatch(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ResumeGeneratorTrampoline_WithCatchAssembler);
        ResumeGeneratorTrampoline_WithCatchAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGeneratorTrampoline_WithCatch".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            319,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::ResumeGeneratorTrampoline_WithCatch,
        );
        ResumeGeneratorTrampoline_WithCatchAssembler::GenerateResumeGeneratorTrampoline_WithCatchImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorTrampoline_WithCatchAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl rt::Destroy for ResumeGeneratorTrampoline_WithCatchAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorTrampoline_WithCatchAssembler) {
        ResumeGeneratorTrampoline_WithCatchAssembler::dtor(this)
    }
}

impl ResumeGeneratorTrampoline_WithCatchAssembler {
    pub unsafe fn GenerateResumeGeneratorTrampoline_WithCatchImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            ResumeGeneratorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd1e6.p() }),
        );
        let receiver = Self::Parameter_JSGeneratorObject(
            this,
            ResumeGeneratorDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe0a1.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ResumeGeneratorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97a84.p() }),
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_JSAny::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeAssembler::CallBuiltin_JSAny_7db4(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode_Object::new_Context(context),
                value,
                receiver,
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSAny(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_exception);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSGeneratorObject(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSGeneratorObject {
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}
