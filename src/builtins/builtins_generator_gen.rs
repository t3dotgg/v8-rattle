// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_dc6de;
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
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_28468, __Cr_source_location___impl_value_47f80,
    __Cr_source_location___impl_value_629e3, __Cr_source_location___impl_value_7ee33,
    __Cr_source_location___impl_value_8221d, __Cr_source_location___impl_value_97a84,
    __Cr_source_location___impl_value_c0bba, __Cr_source_location___impl_value_dd1e6,
    __Cr_source_location___impl_value_fe0a1,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::interface_descriptors::{
    ResumeGeneratorBaselineDescriptor, ResumeGeneratorBaselineDescriptor_ParameterIndices, ResumeGeneratorDescriptor,
    ResumeGeneratorDescriptor_ParameterIndices, SuspendGeneratorBaselineDescriptor,
    SuspendGeneratorBaselineDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, RawPtrT, TNode, UintPtrT, Word32T, WordT,
    internal_MachineRepresentationOf_01265,
};
use crate::src::common::globals::goto_hint;
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, ScopedExceptionHandler,
    TypedCodeAssemblerVariable,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::StaleRegister;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, JSGeneratorObject_ResumeMode};
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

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

    pub unsafe fn LoadParameterCountWithoutReceiverFromBaseline(this: *mut Self) -> TNode<IntPtrT> {
        let parameter_count = CodeStubAssembler::LoadBytecodeArrayParameterCountWithoutReceiver(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
        );
        CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(parameter_count),
            )),
        )
    }

    /// Currently, AsyncModules in V8 are built on top of JSAsyncFunctionObjects
    /// with an initial yield. Thus, we need some way to 'resume' the
    /// underlying JSAsyncFunctionObject owned by an AsyncModule. To support this
    /// the body of resume is factored out below, and shared by JSGeneratorObject
    /// prototype methods as well as AsyncModuleEvaluate. The only difference
    /// between AsyncModuleEvaluate and JSGeneratorObject::PrototypeNext is
    /// the expected receiver.
    pub unsafe fn InnerResume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: JSGeneratorObject_ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = CodeStubAssembler::LoadObjectField_Smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
        );
        rt::local!(if_receiverisclosed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiverisclosed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisclosed = rt::guard(if_receiverisclosed);
        rt::local!(if_receiverisrunning, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiverisrunning,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisrunning = rt::guard(if_receiverisrunning);
        let closed =
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, JSGeneratorObject::kGeneratorClosed);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            if_receiverisclosed,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiLessThan(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            if_receiverisrunning,
            goto_hint::kNone,
        );
        // Remember the {resume_mode} for the {receiver}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(&raw mut (*this).base.base_CodeAssembler, resume_mode),
        );
        // Resume the {receiver} using our trampoline.
        // Close the generator if there was an exception.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        rt::local!(if_final_return, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_final_return,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_final_return = rt::guard(if_final_return);
        let result: TNode<JSAny> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, JSGeneratorObject, JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::new_T::<Context>(context),
                value,
                receiver,
            )
        };
        // If the generator is not suspended (i.e., its state is 'executing'),
        // close it and wrap the return value in IteratorResult.
        let result_continuation = CodeStubAssembler::LoadObjectField_Smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
        );
        // The generator function should not close the generator by itself, let's
        // check it is indeed not closed yet.
        let executing = CodeAssembler::SmiConstant(
            &raw mut (*this).base.base_CodeAssembler,
            JSGeneratorObject::kGeneratorExecuting,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                result_continuation,
                executing,
            )),
            if_final_return,
            goto_hint::kNone,
        );
        CodeStubArguments::PopAndReturn(args, result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_final_return);
        // Close the generator.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            closed,
        );
        // Return the wrapped result.
        CodeStubArguments::PopAndReturn(
            args,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAny, ReadOnly<True>, JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CreateIterResultObject,
                TNode::<Object>::new_T::<Context>(context),
                result,
                CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_receiverisclosed);
        // The {receiver} is closed already.
        let mut builtin_result = TNode::<JSAny>::new();
        match resume_mode {
            JSGeneratorObject::kNext => {
                builtin_result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<
                    ReadOnly<Undefined>,
                    ReadOnly<True>,
                    JSAny,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CreateIterResultObject,
                    TNode::<Object>::new_T::<Context>(context),
                    CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
                    CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
                );
            }
            JSGeneratorObject::kReturn => {
                builtin_result =
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, ReadOnly<True>, JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::CreateIterResultObject,
                        TNode::<Object>::new_T::<Context>(context),
                        value,
                        CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler),
                    );
            }
            JSGeneratorObject::kThrow => {
                builtin_result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kThrow,
                    TNode::<Object>::new_T::<Context>(context),
                    value,
                );
            }
            JSGeneratorObject::kRethrow => {
                // Currently only async generators use this mode.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            JSGeneratorObject::kNextTrySkipAlloc | JSGeneratorObject::kNextAllocSkipped => {
                // Handshake states only set by optimized callers or the generator body.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        CodeStubArguments::PopAndReturn(args, builtin_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_receiverisrunning);
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kGeneratorRunning,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            closed,
        );
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    pub unsafe fn GeneratorPrototypeResume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode<Object>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: JSGeneratorObject_ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is actually a JSGeneratorObject.
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_GENERATOR_OBJECT_TYPE,
            method_name,
        );
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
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
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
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
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE,
            method_name,
        );
        let async_function =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncFunctionObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        GeneratorBuiltinsAssembler::InnerResume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncFunctionObject>(async_function),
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn AsyncModuleEvaluate(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncModuleEvaluateAssembler);
        AsyncModuleEvaluateAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncModuleEvaluate".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            156,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AsyncModuleEvaluate);
        AsyncModuleEvaluateAssembler::GenerateAsyncModuleEvaluateImpl(assembler);
    }

    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn GeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        rt::local!(assembler, GeneratorPrototypeNextAssembler);
        GeneratorPrototypeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            177,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeNext);
        GeneratorPrototypeNextAssembler::GenerateGeneratorPrototypeNextImpl(assembler);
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
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ee33.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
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
        // https://tc39.es/ecma262/#sec-generator.prototype.next
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.return
    pub unsafe fn GeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        rt::local!(assembler, GeneratorPrototypeReturnAssembler);
        GeneratorPrototypeReturnAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeReturn);
        GeneratorPrototypeReturnAssembler::GenerateGeneratorPrototypeReturnImpl(assembler);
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
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeReturn_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47f80.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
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
        // https://tc39.es/ecma262/#sec-generator.prototype.return
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.throw
    pub unsafe fn GeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        rt::local!(assembler, GeneratorPrototypeThrowAssembler);
        GeneratorPrototypeThrowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GeneratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            209,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeThrow);
        GeneratorPrototypeThrowAssembler::GenerateGeneratorPrototypeThrowImpl(assembler);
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
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let exception =
            TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kExceptionArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_GeneratorPrototypeThrow_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8221d.p() }),
        );
        GeneratorBuiltinsAssembler::GeneratorPrototypeResume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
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
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

impl Generate {
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn SuspendGeneratorBaseline(state: *mut CodeAssemblerState) {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::local!(assembler, SuspendGeneratorBaselineAssembler);
        SuspendGeneratorBaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SuspendGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            225,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::SuspendGeneratorBaseline);
        SuspendGeneratorBaselineAssembler::GenerateSuspendGeneratorBaselineImpl(assembler);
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
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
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
            TNode::<FixedArrayBase>::new_T::<FixedArray>(parameters_and_registers),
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
                TNode::<WordT>::new_T::<IntPtrT>(parameter_count),
                TNode::<WordT>::new_T::<IntPtrT>(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer = CodeAssembler::LoadParentFramePointer(&raw mut (*this).base.base.base_CodeAssembler);
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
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
                TNode::<WordT>::new_T::<IntPtrT>(end_index),
                TNode::<WordT>::new_T::<IntPtrT>(parameters_and_registers_length),
            ),
        );
        {
            rt::temp!(t_2, __Cr_function_fn_dc6de);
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
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254 {
    pub this_: *mut SuspendGeneratorBaselineAssembler,
    pub parameter_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
    pub parameters_and_registers: TNode<FixedArray>,
}

impl SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_254 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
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
    pub register_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
    pub parameters_and_registers: TNode<FixedArray>,
}

impl SuspendGeneratorBaselineAssembler_GenerateSuspendGeneratorBaselineImpl_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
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
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn ResumeGeneratorBaseline(state: *mut CodeAssemblerState) {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::local!(assembler, ResumeGeneratorBaselineAssembler);
        ResumeGeneratorBaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            285,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ResumeGeneratorBaseline);
        ResumeGeneratorBaselineAssembler::GenerateResumeGeneratorBaselineImpl(assembler);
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
            TNode::<FixedArrayBase>::new_T::<FixedArray>(parameters_and_registers),
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(end_index),
                TNode::<WordT>::new_T::<IntPtrT>(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer = CodeAssembler::LoadParentFramePointer(&raw mut (*this).base.base.base_CodeAssembler);
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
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
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: ResumeGeneratorBaselineDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda {
    pub this_: *mut ResumeGeneratorBaselineAssembler,
    pub parameters_and_registers: TNode<FixedArray>,
    pub register_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
}

impl ResumeGeneratorBaselineAssembler_GenerateResumeGeneratorBaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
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
            TNode::<Object>::new_T::<ReadOnly<StaleRegister>>(CodeStubAssembler::StaleRegisterConstant(
                &raw mut (*(*this).this_).base.base,
            )),
            SKIP_WRITE_BARRIER,
            0,
        );
    }
}

impl Generate {
    pub unsafe fn ResumeGeneratorTrampoline_WithCatch(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ResumeGeneratorTrampoline_WithCatchAssembler);
        ResumeGeneratorTrampoline_WithCatchAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGeneratorTrampoline_WithCatch".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            319,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ResumeGeneratorTrampoline_WithCatch,
        );
        ResumeGeneratorTrampoline_WithCatchAssembler::GenerateResumeGeneratorTrampoline_WithCatchImpl(assembler);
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
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(if_exception);
        let result: TNode<JSAny> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, JSGeneratorObject, JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::new_T::<Context>(context),
                value,
                receiver,
            )
        };
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_exception);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(receiver),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        );
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ResumeGeneratorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::ctor(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GeneratorBuiltinsAssembler::dtor(this as *mut GeneratorBuiltinsAssembler); }
}
