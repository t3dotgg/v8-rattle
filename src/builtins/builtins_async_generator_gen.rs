// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_b5a29;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_TNode_JSFunction_3615};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::{AsyncBuiltinsAssembler, async_builtins_assembler_await_behavior};
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor,
    Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor,
    Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor,
    Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor,
    Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_06be1, __Cr_source_location___impl_value_1192c,
    __Cr_source_location___impl_value_13de3, __Cr_source_location___impl_value_20cb5,
    __Cr_source_location___impl_value_239d4, __Cr_source_location___impl_value_2a14e,
    __Cr_source_location___impl_value_2e5e9, __Cr_source_location___impl_value_30a44,
    __Cr_source_location___impl_value_34b6e, __Cr_source_location___impl_value_3adb9,
    __Cr_source_location___impl_value_428a9, __Cr_source_location___impl_value_4867e,
    __Cr_source_location___impl_value_49e9d, __Cr_source_location___impl_value_4c715,
    __Cr_source_location___impl_value_515c2, __Cr_source_location___impl_value_5b24f,
    __Cr_source_location___impl_value_6ea20, __Cr_source_location___impl_value_7855f,
    __Cr_source_location___impl_value_7ae18, __Cr_source_location___impl_value_7fecd,
    __Cr_source_location___impl_value_8950d, __Cr_source_location___impl_value_8aa2b,
    __Cr_source_location___impl_value_8f5d6, __Cr_source_location___impl_value_97d93,
    __Cr_source_location___impl_value_a5dac, __Cr_source_location___impl_value_b6267,
    __Cr_source_location___impl_value_b8493, __Cr_source_location___impl_value_bf66d,
    __Cr_source_location___impl_value_cd524, __Cr_source_location___impl_value_d0348,
    __Cr_source_location___impl_value_d0c26, __Cr_source_location___impl_value_d31b0,
    __Cr_source_location___impl_value_d59a1, __Cr_source_location___impl_value_e567a,
    __Cr_source_location___impl_value_e9822, __Cr_source_location___impl_value_f1c24,
    __Cr_source_location___impl_value_f4e43,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_JSFunction, PhiMachineRepresentationOf_Smi,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::interface_descriptors::{
    AsyncGeneratorAwaitDescriptor, AsyncGeneratorRejectDescriptor, AsyncGeneratorRejectDescriptor_ParameterIndices,
    AsyncGeneratorResolveDescriptor, AsyncGeneratorResolveDescriptor_ParameterIndices,
    AsyncGeneratorResumeNextDescriptor, AsyncGeneratorResumeNextDescriptor_ParameterIndices,
    AsyncGeneratorReturnDescriptor, AsyncGeneratorReturnDescriptor_ParameterIndices,
    AsyncGeneratorYieldWithAwaitDescriptor, AsyncGeneratorYieldWithAwaitDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntegralT, PhiMachineRepresentationOf_Object, TNode, TNode_Union_TheHole_JSMessageObject, Word32T,
    internal_MachineRepresentationOf_01265, internal_value_39b55, internal_value_ba666,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncGeneratorObject, JSGeneratorObject, JSGeneratorObject_ResumeMode,
};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{AsyncResumeTask, ObjectTraits_AsyncResumeTask, ObjectTraits_Microtask};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Object_aab6};
use crate::src::roots::roots::root_index;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncGeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::ctor(this as *mut AsyncBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn LoadGeneratorState(this: *mut Self, generator: TNode<JSGeneratorObject>) -> TNode<Smi> {
        CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
        )
    }

    #[inline]
    pub unsafe fn IsGeneratorStateClosed(this: *mut Self, state: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::SmiEqual(
            &raw mut (*this).base.base.base,
            state,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        )
    }

    #[inline]
    pub unsafe fn IsGeneratorStateSuspendedAtStart(this: *mut Self, state: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::SmiEqual(
            &raw mut (*this).base.base.base,
            state,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
        )
    }

    #[inline]
    pub unsafe fn IsGeneratorAwaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) -> TNode<BoolT> {
        let is_generator_awaiting = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
        );
        CodeStubAssembler::TaggedEqual(
            &raw mut (*this).base.base.base,
            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(is_generator_awaiting),
            TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                1,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf66d.p() }),
        )
    }

    #[inline]
    pub unsafe fn SetGeneratorAwaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 1),
        );
    }

    #[inline]
    pub unsafe fn SetGeneratorNotAwaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
        );
    }

    #[inline]
    pub unsafe fn CloseGenerator(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        );
    }

    #[inline]
    pub unsafe fn LoadFirstAsyncGeneratorRequestFromQueue(
        this: *mut Self,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<HeapObject> {
        CodeStubAssembler::LoadObjectField_HeapObject(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, queue_) as i32,
        )
    }

    #[inline]
    pub unsafe fn LoadResumeTypeFromAsyncGeneratorRequest(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Smi> {
        CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(request),
            offset_of!(AsyncGeneratorRequest, resume_mode_) as i32,
        )
    }

    #[inline]
    pub unsafe fn LoadPromiseFromAsyncGeneratorRequest(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<JSPromise> {
        CodeStubAssembler::LoadObjectField_JSPromise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(request),
            offset_of!(AsyncGeneratorRequest, promise_) as i32,
        )
    }

    #[inline]
    pub unsafe fn LoadValueFromAsyncGeneratorRequest(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Object> {
        CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(request),
            offset_of!(AsyncGeneratorRequest, value_) as i32,
        )
    }

    #[inline]
    pub unsafe fn IsAbruptResumeType(this: *mut Self, resume_type: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::SmiNotEqual(
            &raw mut (*this).base.base.base,
            resume_type,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                JSGeneratorObject::kNext,
            ),
        )
    }

    /// Shared implementation for the 3 Async Iterator protocol methods of Async
    /// Generators.
    pub unsafe fn AsyncGeneratorEnqueue(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode<Context>,
        receiver: TNode<Object>,
        value: TNode<Object>,
        resume_mode: JSGeneratorObject_ResumeMode,
        method_name: *const i8,
    ) {
        // AsyncGeneratorEnqueue produces a new Promise, and appends it to the list
        // of async generator requests to be executed. If the generator is not
        // presently executing, then this method will loop through, processing each
        // request from front to back.
        // This loop resides in AsyncGeneratorResumeNext.
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
        );
        rt::local!(if_receiverisincompatible, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiverisincompatible,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiverisincompatible = rt::guard(if_receiverisincompatible);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<Object>(receiver),
            )),
            if_receiverisincompatible,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE,
            )),
            if_receiverisincompatible,
            goto_hint::kNone,
        );
        {
            rt::local!(done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                done,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done = rt::guard(done);
            let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncGeneratorObject(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let req = Self::AllocateAsyncGeneratorRequest(this, resume_mode, value, promise);
            Self::AddAsyncGeneratorRequestToQueue(this, generator, req);
            // Let state be generator.[[AsyncGeneratorState]]
            // If state is not "executing", then
            //     Perform AsyncGeneratorResumeNext(Generator)
            // Check if the {receiver} is running or already closed.
            let continuation =
                Self::LoadGeneratorState(this, TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base.base,
                    continuation,
                    CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        JSGeneratorObject::kGeneratorExecuting,
                    ),
                )),
                done,
                goto_hint::kNone,
            );
            CodeAssembler::CallBuiltin::<JSAsyncGeneratorObject>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::AsyncGeneratorResumeNext,
                TNode::<Object>::new_T::<Context>(context),
                generator,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done);
            CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSPromise>(promise));
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_receiverisincompatible);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSPromise, HeapObject, ReadOnly<True>, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            CodeStubAssembler::MakeTypeError_TNode_String__TNode_Object(
                &raw mut (*this).base.base.base,
                message_template::kIncompatibleMethodReceiver,
                context,
                CodeAssembler::StringConstant(&raw mut (*this).base.base.base.base_CodeAssembler, method_name),
                receiver,
            ),
            CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base),
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSPromise>(promise));
    }

    pub unsafe fn AllocateAsyncGeneratorRequest(
        this: *mut Self,
        resume_mode: JSGeneratorObject_ResumeMode,
        resume_value: TNode<Object>,
        promise: TNode<JSPromise>,
    ) -> TNode<AsyncGeneratorRequest> {
        let request = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base.base,
            size_of::<AsyncGeneratorRequest>() as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier(
            &raw mut (*this).base.base.base,
            request,
            root_index::kAsyncGeneratorRequestMap,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<ReadOnly<Undefined>, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, next_) as i32,
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base.base),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                resume_mode,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, value_) as i32,
            resume_value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSPromise, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, promise_) as i32,
            promise,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, next_) as i32,
            root_index::kUndefinedValue,
        );
        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(&mut CodeAssembler::Cast_T::<
            HeapObject,
        >(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            request,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn CallResumeGeneratorTrampolineAndCatch(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(if_exception);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, JSAsyncGeneratorObject, Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::new_T::<Context>(context),
                value,
                generator,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        CodeStubAssembler::SetPendingMessage(
            &raw mut (*this).base.base.base,
            TNode_Union_TheHole_JSMessageObject::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Close the generator before rejecting so that input_or_debug_pos_ (which
        // ResumeGeneratorTrampoline already overwrote with the resume value) is not
        // left holding a non-Smi value while the generator appears suspended, and
        // so subsequent requests in the queue see a closed generator.
        Self::CloseGenerator(this, TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator));
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAsyncGeneratorObject, Object, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorReject,
            TNode::<Object>::new_T::<Context>(context),
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done);
    }

    pub unsafe fn AsyncGeneratorAwaitResume(
        this: *mut Self,
        context: TNode<Context>,
        async_generator_object: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
        resume_mode: JSGeneratorObject_ResumeMode,
    ) {
        Self::SetGeneratorNotAwaiting(
            this,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(async_generator_object),
        );
        // Remember the {resume_mode} for the {async_generator_object}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(async_generator_object),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                resume_mode,
            ),
        );
        Self::CallResumeGeneratorTrampolineAndCatch(this, context, async_generator_object, value);
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::new_T::<Context>(context),
            async_generator_object,
        );
    }

    pub unsafe fn AsyncGeneratorAwaitResumeClosure(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        resume_mode: JSGeneratorObject_ResumeMode,
    ) {
        let async_generator_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncGeneratorObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        Self::AsyncGeneratorAwaitResume(this, context, async_generator_object, value, resume_mode);
    }

    /// Shared implementation of the catchable and uncatchable variations of Await
    /// for AsyncGenerators.
    pub unsafe fn AsyncGeneratorAwait_AsyncGeneratorAwaitDescriptor(this: *mut Self) {
        let async_generator_object = CodeAssembler::Parameter_JSAsyncGeneratorObject(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncGeneratorAwaitDescriptor::kAsyncGeneratorObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e567a.p() }),
        );
        let value = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncGeneratorAwaitDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d31b0.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncGeneratorAwaitDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4c715.p() }),
        );
        let request = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(
            &mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                Self::LoadFirstAsyncGeneratorRequestFromQueue(
                    this,
                    TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(async_generator_object),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let outer_promise = CodeStubAssembler::LoadObjectField_JSPromise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(request),
            offset_of!(AsyncGeneratorRequest, promise_) as i32,
        );
        // TODO(jgruber): For non-thenable values, use AsyncResumeTask with a new
        // kAwait kind to skip AwaitContext + closure allocation.
        AsyncBuiltinsAssembler::Await(
            this as *mut AsyncBuiltinsAssembler,
            context,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(async_generator_object),
            value,
            outer_promise,
            root_index::kAsyncGeneratorAwaitResolveClosureSharedFun,
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
        );
        Self::SetGeneratorAwaiting(
            this,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(async_generator_object),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    pub unsafe fn AddAsyncGeneratorRequestToQueue(
        this: *mut Self,
        generator: TNode<JSAsyncGeneratorObject>,
        request: TNode<AsyncGeneratorRequest>,
    ) {
        rt::local!(var_current, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_current,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_current = rt::guard(var_current);
        rt::local!(empty, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            empty,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _empty = rt::guard(empty);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            var_current as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_current,
            CodeStubAssembler::LoadObjectField_HeapObject(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(generator),
                offset_of!(JSAsyncGeneratorObject, queue_) as i32,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base.base,
                TNode::<Object>::new_T::<HeapObject>(TypedCodeAssemblerVariable::<HeapObject>::value(var_current)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_428a9.p() }),
            )),
            empty,
            loop_,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, empty);
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, queue_) as i32,
            TNode::<Object>::new_T::<AsyncGeneratorRequest>(request),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, loop_);
        {
            rt::local!(loop_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                loop_next,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop_next = rt::guard(loop_next);
            rt::local!(next_empty, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next_empty,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_empty = rt::guard(next_empty);
            let current = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_current),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let next = CodeStubAssembler::LoadObjectField_HeapObject(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(current),
                offset_of!(AsyncGeneratorRequest, next_) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base.base,
                    TNode::<Object>::new_T::<HeapObject>(next),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b24f.p() }),
                )),
                next_empty,
                loop_next,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, next_empty);
            CodeStubAssembler::StoreObjectField_TNode_Object(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(current),
                offset_of!(AsyncGeneratorRequest, next_) as i32,
                TNode::<Object>::new_T::<AsyncGeneratorRequest>(request),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, loop_next);
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(var_current, next);
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done);
    }

    pub unsafe fn TakeFirstAsyncGeneratorRequestFromQueue(
        this: *mut Self,
        generator: TNode<JSAsyncGeneratorObject>,
    ) -> TNode<AsyncGeneratorRequest> {
        // Removes and returns the first AsyncGeneratorRequest from a
        // JSAsyncGeneratorObject's queue. Asserts that the queue is not empty.
        let request = CodeStubAssembler::LoadObjectField_AsyncGeneratorRequest(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, queue_) as i32,
        );
        let next = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<AsyncGeneratorRequest>(request),
            offset_of!(AsyncGeneratorRequest, next_) as i32,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(generator),
            offset_of!(JSAsyncGeneratorObject, queue_) as i32,
            next,
        );
        request
    }

    pub unsafe fn AsyncGeneratorReturnClosedReject(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
        Self::SetGeneratorNotAwaiting(this, TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator));
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-rejected step 2:
        // Return ! AsyncGeneratorReject(_F_.[[Generator]], _reason_).
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAsyncGeneratorObject, Object, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorReject,
            TNode::<Object>::new_T::<Context>(context),
            generator,
            value,
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::new_T::<Context>(context),
            generator,
        );
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeNextAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeNextAssembler) {
        AsyncGeneratorPrototypeNextAssembler::dtor(this)
    }
}

impl AsyncGeneratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
    }

    pub unsafe fn GenerateAsyncGeneratorPrototypeNextImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let generator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ea20.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorEnqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            JSGeneratorObject::kNext,
            c"[AsyncGenerator].prototype.next".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        rt::local!(assembler, AsyncGeneratorPrototypeNextAssembler);
        AsyncGeneratorPrototypeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            398,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeNext,
        );
        AsyncGeneratorPrototypeNextAssembler::GenerateAsyncGeneratorPrototypeNextImpl(assembler);
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeReturnAssembler) {
        AsyncGeneratorPrototypeReturnAssembler::dtor(this)
    }
}

impl AsyncGeneratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
    }

    pub unsafe fn GenerateAsyncGeneratorPrototypeReturnImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let generator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_06be1.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorEnqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            JSGeneratorObject::kReturn,
            c"[AsyncGenerator].prototype.return".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        rt::local!(assembler, AsyncGeneratorPrototypeReturnAssembler);
        AsyncGeneratorPrototypeReturnAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            416,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeReturn,
        );
        AsyncGeneratorPrototypeReturnAssembler::GenerateAsyncGeneratorPrototypeReturnImpl(assembler);
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeThrowAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeThrowAssembler) {
        AsyncGeneratorPrototypeThrowAssembler::dtor(this)
    }
}

impl AsyncGeneratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
    }

    pub unsafe fn GenerateAsyncGeneratorPrototypeThrowImpl(this: *mut Self) {
        let kValueArg: i32 = 0;
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let generator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, kValueArg));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5dac.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorEnqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            JSGeneratorObject::kThrow,
            c"[AsyncGenerator].prototype.throw".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        rt::local!(assembler, AsyncGeneratorPrototypeThrowAssembler);
        AsyncGeneratorPrototypeThrowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeThrow,
        );
        AsyncGeneratorPrototypeThrowAssembler::GenerateAsyncGeneratorPrototypeThrowImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitResolveClosureAssembler) {
        AsyncGeneratorAwaitResolveClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorAwaitResolveClosureImpl(this: *mut Self) {
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1192c.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_239d4.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwaitResumeClosure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
            JSGeneratorObject::kNext,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorAwaitResolveClosureAssembler);
        AsyncGeneratorAwaitResolveClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            450,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorAwaitResolveClosure,
        );
        AsyncGeneratorAwaitResolveClosureAssembler::GenerateAsyncGeneratorAwaitResolveClosureImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitRejectClosureAssembler) {
        AsyncGeneratorAwaitRejectClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorAwaitRejectClosureImpl(this: *mut Self) {
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4e43.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d0348.p() }),
        );
        // Restart in Rethrow mode, as this exception was already thrown and we don't
        // want to trigger a second debug break event or change the message location.
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwaitResumeClosure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
            JSGeneratorObject::kRethrow,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitRejectClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorAwaitRejectClosureAssembler);
        AsyncGeneratorAwaitRejectClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorAwaitRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            457,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorAwaitRejectClosure,
        );
        AsyncGeneratorAwaitRejectClosureAssembler::GenerateAsyncGeneratorAwaitRejectClosureImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitAssembler) { AsyncGeneratorAwaitAssembler::dtor(this) }
}

impl AsyncGeneratorAwaitAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorAwaitImpl(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwait_AsyncGeneratorAwaitDescriptor(
            this as *mut AsyncGeneratorBuiltinsAssembler,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwait(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorAwaitAssembler);
        AsyncGeneratorAwaitAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorAwait".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            466,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncGeneratorAwait);
        AsyncGeneratorAwaitAssembler::GenerateAsyncGeneratorAwaitImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResumeNextAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorResumeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResumeNextAssembler) { AsyncGeneratorResumeNextAssembler::dtor(this) }
}

impl AsyncGeneratorResumeNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorResumeNextImpl(this: *mut Self) {
        let generator = Self::Parameter_JSAsyncGeneratorObject(
            this,
            AsyncGeneratorResumeNextDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd524.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncGeneratorResumeNextDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1c24.p() }),
        );
        // The penultimate step of
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorresolve and
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorreject both
        // recursively invoke AsyncGeneratorResumeNext() again.
        //
        // This implementation does not implement this recursively, but instead
        // performs a loop in AsyncGeneratorResumeNext, which  continues as long as
        // there is an AsyncGeneratorRequest in the queue, and as long as the
        // generator is not suspended due to an AwaitExpression.
        rt::local!(var_state, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
            var_state,
            AsyncGeneratorBuiltinsAssembler::LoadGeneratorState(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
        );
        let _var_state = rt::guard(var_state);
        rt::local!(var_next, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_next,
            AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
        );
        let _var_next = rt::guard(var_next);
        rt::local!(start, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            start,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_state as *mut CodeAssemblerVariable, var_next as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _start = rt::guard(start);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, start);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, start);
        // Stop resuming if suspended for Await.
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            AsyncGeneratorBuiltinsAssembler::IsGeneratorAwaiting(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        // Stop resuming if request queue is empty.
        CodeAssembler::ReturnIf(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base.base.base,
                TNode::<Object>::new_T::<HeapObject>(TypedCodeAssemblerVariable::<HeapObject>::value(var_next)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13de3.p() }),
            ),
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        let next = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(
            &mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_next),
                rt::EMPTY.as_ptr(),
            ),
        );
        let resume_type = AsyncGeneratorBuiltinsAssembler::LoadResumeTypeFromAsyncGeneratorRequest(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        rt::local!(if_abrupt, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_abrupt,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_abrupt = rt::guard(if_abrupt);
        rt::local!(if_normal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_normal,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_normal = rt::guard(if_normal);
        rt::local!(resume_generator, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            resume_generator,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _resume_generator = rt::guard(resume_generator);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsAbruptResumeType(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                resume_type,
            )),
            if_abrupt,
            if_normal,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_abrupt);
        {
            rt::local!(settle_promise, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                settle_promise,
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _settle_promise = rt::guard(settle_promise);
            rt::local!(if_return, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_return,
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_return = rt::guard(if_return);
            rt::local!(if_throw, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_throw,
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_throw = rt::guard(if_throw);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsGeneratorStateSuspendedAtStart(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TypedCodeAssemblerVariable::<Smi>::value(var_state),
                )),
                settle_promise,
                goto_hint::kNone,
            );
            AsyncGeneratorBuiltinsAssembler::CloseGenerator(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            );
            TypedCodeAssemblerVariable::<Smi>::op_assign(
                var_state,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base.base.base_CodeAssembler,
                    JSGeneratorObject::kGeneratorClosed,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, settle_promise);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, settle_promise);
            let next_value = AsyncGeneratorBuiltinsAssembler::LoadValueFromAsyncGeneratorRequest(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                next,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base.base.base,
                    resume_type,
                    CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                        &raw mut (*this).base.base.base.base.base_CodeAssembler,
                        JSGeneratorObject::kReturn,
                    ),
                )),
                if_return,
                if_throw,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_return);
            // For "return" completions, await the sent value. If the Await succeeds,
            // and the generator is not closed, resume the generator with a "return"
            // completion to allow `finally` blocks to be evaluated. Otherwise, perform
            // AsyncGeneratorResolve(awaitedValue, true). If the await fails and the
            // generator is not closed, resume the generator with a "throw" completion.
            // If the generator was closed, perform AsyncGeneratorReject(thrownValue).
            // In all cases, the last step is to call AsyncGeneratorResumeNext.
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAsyncGeneratorObject, Object>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                builtin::AsyncGeneratorReturn,
                TNode::<Object>::new_T::<Context>(context),
                generator,
                next_value,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_throw);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsGeneratorStateClosed(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TypedCodeAssemblerVariable::<Smi>::value(var_state),
                )),
                resume_generator,
                goto_hint::kNone,
            );
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAsyncGeneratorObject, Object, Object>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                builtin::AsyncGeneratorReject,
                TNode::<Object>::new_T::<Context>(context),
                generator,
                next_value,
            );
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_next,
                AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, start);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_normal);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsGeneratorStateClosed(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(var_state),
            )),
            resume_generator,
            goto_hint::kNone,
        );
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<
            JSAsyncGeneratorObject,
            ReadOnly<Undefined>,
            ReadOnly<True>,
            Object,
        >(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::new_T::<Context>(context),
            generator,
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base.base.base),
            CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base.base),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            var_state,
            AsyncGeneratorBuiltinsAssembler::LoadGeneratorState(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
        );
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_next,
            AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, start);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, resume_generator);
        // Remember the {resume_type} for the {generator}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            resume_type,
        );
        AsyncGeneratorBuiltinsAssembler::CallResumeGeneratorTrampolineAndCatch(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            AsyncGeneratorBuiltinsAssembler::LoadValueFromAsyncGeneratorRequest(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                next,
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            var_state,
            AsyncGeneratorBuiltinsAssembler::LoadGeneratorState(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
        );
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_next,
            AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, start);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncGeneratorResumeNextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncGeneratorObject(
        this: *mut Self,
        index: AsyncGeneratorResumeNextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        CodeAssembler::Parameter_JSAsyncGeneratorObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResumeNext(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorResumeNextAssembler);
        AsyncGeneratorResumeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorResumeNext".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            470,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorResumeNext,
        );
        AsyncGeneratorResumeNextAssembler::GenerateAsyncGeneratorResumeNextImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResolveAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResolveAssembler) { AsyncGeneratorResolveAssembler::dtor(this) }
}

impl AsyncGeneratorResolveAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorResolveImpl(this: *mut Self) {
        let generator = Self::Parameter_JSAsyncGeneratorObject(
            this,
            AsyncGeneratorResolveDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20cb5.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            AsyncGeneratorResolveDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d59a1.p() }),
        );
        let done = Self::Parameter_Object(
            this,
            AsyncGeneratorResolveDescriptor::kDone,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97d93.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncGeneratorResolveDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6267.p() }),
        );
        // This operation should be called only when the `value` parameter has been
        // Await-ed. Typically, this means `value` is not a JSPromise value. However,
        // it may be a JSPromise value whose "then" method has been overridden to a
        // non-callable value. This can't be checked with assertions due to being
        // observable, but keep it in mind.

        let next = AsyncGeneratorBuiltinsAssembler::TakeFirstAsyncGeneratorRequestFromQueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        let promise = AsyncGeneratorBuiltinsAssembler::LoadPromiseFromAsyncGeneratorRequest(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        // Let iteratorResult be CreateIterResultObject(value, done).
        let iter_result = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base.base.base,
            JSIteratorResult::kSize as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::LoadNativeContext(
                    &raw mut (*this).base.base.base.base,
                    context,
                )),
                Context::ITERATOR_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(&raw mut (*this).base.base.base.base, iter_result, map);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            iter_result,
            offset_of!(JSIteratorResult, base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            iter_result,
            offset_of!(JSObject, elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSAny, { internal_value_ba666 }>(
            &raw mut (*this).base.base.base.base,
            iter_result,
            JSIteratorResult::kValueOffset as i32,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base.base.base,
            iter_result,
            JSIteratorResult::kDoneOffset as i32,
            done,
        );
        // We know that {iter_result} itself doesn't have any "then" property (a
        // freshly allocated IterResultObject only has "value" and "done" properties)
        // and we also know that the [[Prototype]] of {iter_result} is the intrinsic
        // %ObjectPrototype%. So we can skip the [[Resolve]] logic here completely
        // and directly call into the FulfillPromise operation if we can prove
        // that the %ObjectPrototype% also doesn't have any "then" property. This
        // is guarded by the Promise#then() protector.
        // If the PromiseHooks are enabled, we cannot take the shortcut here, since
        // the "promiseResolve" hook would not be fired otherwise.
        rt::local!(if_fast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(if_fast);
        rt::local!(if_slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_slow,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_slow = rt::guard(if_slow);
        rt::local!(return_promise, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_promise,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_promise = rt::guard(return_promise);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base.base.base, if_slow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsIsolatePromiseHookEnabledOrHasAsyncEventDelegate(
                &raw mut (*this).base.base.base.base,
            )),
            if_slow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPromiseThenProtectorCellInvalid(
                &raw mut (*this).base.base.base.base,
            )),
            if_slow,
            if_fast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_fast);
        // Skip the "then" on {iter_result} and directly fulfill the {promise}
        // with the {iter_result}.
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSPromise, HeapObject, Object>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::FulfillPromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            iter_result,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, return_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, if_slow);
        // Perform Call(promiseCapability.[[Resolve]], undefined, «iteratorResult»).
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSPromise, HeapObject, Object>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::ResolvePromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            iter_result,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, return_promise);
        // Per spec, AsyncGeneratorResolve() returns undefined. However, for the
        // benefit of %TraceExit(), return the Promise.
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, return_promise);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncGeneratorResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncGeneratorObject(
        this: *mut Self,
        index: AsyncGeneratorResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        CodeAssembler::Parameter_JSAsyncGeneratorObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AsyncGeneratorResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: AsyncGeneratorResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResolve(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorResolveAssembler);
        AsyncGeneratorResolveAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorResolve".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            560,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncGeneratorResolve);
        AsyncGeneratorResolveAssembler::GenerateAsyncGeneratorResolveImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRejectAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorRejectAssembler) { AsyncGeneratorRejectAssembler::dtor(this) }
}

impl AsyncGeneratorRejectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorRejectImpl(this: *mut Self) {
        let generator = Self::Parameter_JSAsyncGeneratorObject(
            this,
            AsyncGeneratorRejectDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8493.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            AsyncGeneratorRejectDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4867e.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncGeneratorRejectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49e9d.p() }),
        );
        let next = AsyncGeneratorBuiltinsAssembler::TakeFirstAsyncGeneratorRequestFromQueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        let promise = AsyncGeneratorBuiltinsAssembler::LoadPromiseFromAsyncGeneratorRequest(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        // No debug event needed, there was already a debug event that got us here.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSPromise, JSAny, ReadOnly<False>, Object>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                builtin::RejectPromise,
                TNode::<Object>::new_T::<Context>(context),
                promise,
                value,
                CodeStubAssembler::FalseConstant(&raw mut (*this).base.base.base.base),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncGeneratorRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncGeneratorObject(
        this: *mut Self,
        index: AsyncGeneratorRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        CodeAssembler::Parameter_JSAsyncGeneratorObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: AsyncGeneratorRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReject(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorRejectAssembler);
        AsyncGeneratorRejectAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorReject".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            631,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncGeneratorReject);
        AsyncGeneratorRejectAssembler::GenerateAsyncGeneratorRejectImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitAssembler) {
        AsyncGeneratorYieldWithAwaitAssembler::dtor(this)
    }
}

impl AsyncGeneratorYieldWithAwaitAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorYieldWithAwaitImpl(this: *mut Self) {
        let generator = Self::Parameter_JSGeneratorObject(
            this,
            AsyncGeneratorYieldWithAwaitDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fecd.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            AsyncGeneratorYieldWithAwaitDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34b6e.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncGeneratorYieldWithAwaitDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_515c2.p() }),
        );
        let request = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(
            &mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    generator,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let outer_promise = AsyncGeneratorBuiltinsAssembler::LoadPromiseFromAsyncGeneratorRequest(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            request,
        );
        // Fast path: for non-thenable values without hooks/debug active, enqueue
        // a specialized AsyncResumeTask instead of going through Await() which
        // allocates closures. This saves ~3 heap allocations per yield.
        rt::local!(slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_path,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(slow_path);
        rt::local!(enqueue_resume_task, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            enqueue_resume_task,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _enqueue_resume_task = rt::guard(enqueue_resume_task);
        AsyncBuiltinsAssembler::BranchIfNonThenable(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
            enqueue_resume_task,
            slow_path,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, enqueue_resume_task);
        // Allocate and enqueue the specialized task directly.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base.base.base, context);
        let task = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base.base.base,
            size_of::<AsyncResumeTask>() as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier(
            &raw mut (*this).base.base.base.base,
            task,
            root_index::kAsyncResumeTaskMap,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraits_Microtask::kContinuationPreservedEmbedderDataOffset,
            root_index::kUndefinedValue,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSGeneratorObject, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraits_AsyncResumeTask::kGeneratorOffset,
            generator,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSAny, { internal_value_ba666 }>(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraits_AsyncResumeTask::kValueOffset,
            value,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraits_AsyncResumeTask::kKindOffset,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                AsyncResumeTask::kYield,
            ),
        );
        CodeAssembler::CallBuiltin::<HeapObject>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::EnqueueMicrotask,
            TNode::<Object>::new_T::<NativeContext>(native_context),
            task,
        );
        AsyncGeneratorBuiltinsAssembler::SetGeneratorAwaiting(this as *mut AsyncGeneratorBuiltinsAssembler, generator);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, slow_path);
        // Thenable or hooks active: fall back to full Await with closures.
        AsyncBuiltinsAssembler::Await(
            &raw mut (*this).base.base,
            context,
            generator,
            value,
            outer_promise,
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
        );
        AsyncGeneratorBuiltinsAssembler::SetGeneratorAwaiting(this as *mut AsyncGeneratorBuiltinsAssembler, generator);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncGeneratorYieldWithAwaitDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSGeneratorObject(
        this: *mut Self,
        index: AsyncGeneratorYieldWithAwaitDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        CodeAssembler::Parameter_JSGeneratorObject(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: AsyncGeneratorYieldWithAwaitDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwait(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorYieldWithAwaitAssembler);
        AsyncGeneratorYieldWithAwaitAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorYieldWithAwait".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            646,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorYieldWithAwait,
        );
        AsyncGeneratorYieldWithAwaitAssembler::GenerateAsyncGeneratorYieldWithAwaitImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitResolveClosureAssembler) {
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorYieldWithAwaitResolveClosureImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e5e9.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8aa2b.p() }),
        );
        let generator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncGeneratorObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        AsyncGeneratorBuiltinsAssembler::SetGeneratorNotAwaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
        );
        // Per https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step
        // 9 Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *false*).
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<
            JSAsyncGeneratorObject,
            JSAny,
            ReadOnly<False>,
            Object,
        >(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::new_T::<Context>(context),
            generator,
            value,
            CodeStubAssembler::FalseConstant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::new_T::<Context>(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorYieldWithAwaitResolveClosureAssembler);
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorYieldWithAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            695,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
        );
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::GenerateAsyncGeneratorYieldWithAwaitResolveClosureImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnAssembler) { AsyncGeneratorReturnAssembler::dtor(this) }
}

impl AsyncGeneratorReturnAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorReturnImpl(this: *mut Self) {
        // AsyncGeneratorReturn is called when resuming requests with "return" resume
        // modes. It is similar to AsyncGeneratorAwait(), but selects different
        // resolve/reject closures depending on whether or not the generator is marked
        // as closed, and handles exception on Await explicitly.
        //
        // In particular, non-closed generators will resume the generator with either
        // "return" or "throw" resume modes, allowing finally blocks or catch blocks
        // to be evaluated, as if the `await` were performed within the body of the
        // generator. (per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.b)
        //
        // Closed generators do not resume the generator in the resolve/reject
        // closures, but instead simply perform AsyncGeneratorResolve or
        // AsyncGeneratorReject with the awaited value
        // (per https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorresumenext
        // step 10.b.i)
        //
        // In all cases, the final step is to jump back to AsyncGeneratorResumeNext.
        let generator = Self::Parameter_JSAsyncGeneratorObject(
            this,
            AsyncGeneratorReturnDescriptor::kGenerator,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f5d6.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            AsyncGeneratorReturnDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ae18.p() }),
        );
        let req = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AsyncGeneratorRequest(
            &mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                AsyncGeneratorBuiltinsAssembler::LoadFirstAsyncGeneratorRequestFromQueue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let state = AsyncGeneratorBuiltinsAssembler::LoadGeneratorState(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
        );
        let MakeClosures = AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda {
            this_: this,
            generator: &raw const generator,
            state: &raw const state,
        };
        AsyncGeneratorBuiltinsAssembler::SetGeneratorAwaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncGeneratorReturnDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9822.p() }),
        );
        let outer_promise = AsyncGeneratorBuiltinsAssembler::LoadPromiseFromAsyncGeneratorRequest(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            req,
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        rt::local!(await_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            await_exception,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _await_exception = rt::guard(await_exception);
        rt::local!(closed_await_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            closed_await_exception,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _closed_await_exception = rt::guard(closed_await_exception);
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                await_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            {
                rt::temp!(t_1, __Cr_function_fn_b5a29);
                AsyncBuiltinsAssembler::Await_function_fn_ref(
                    &raw mut (*this).base.base,
                    context,
                    TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
                    value,
                    outer_promise,
                    {
                        __Cr_function_fn_b5a29::__Cr_ctor_Lambda_void_Lambda_647_2351b(t_1.p(), MakeClosures);
                        t_1.live()
                    },
                    async_builtins_assembler_await_behavior::kNormal,
                );
            }
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, await_exception);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsGeneratorStateClosed(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                state,
            )),
            closed_await_exception,
            goto_hint::kNone,
        );
        // Tail call to AsyncGeneratorResumeNext
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwaitResume(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
            JSGeneratorObject::kThrow,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, closed_await_exception);
        // Tail call to AsyncGeneratorResumeNext
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorReturnClosedReject(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base.base, done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncGeneratorReturnDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncGeneratorObject(
        this: *mut Self,
        index: AsyncGeneratorReturnDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncGeneratorObject> {
        CodeAssembler::Parameter_JSAsyncGeneratorObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: AsyncGeneratorReturnDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturn(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorReturnAssembler);
        AsyncGeneratorReturnAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorReturn".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            711,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncGeneratorReturn);
        AsyncGeneratorReturnAssembler::GenerateAsyncGeneratorReturnImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda {
    pub this_: *mut AsyncGeneratorReturnAssembler,
    pub generator: *const TNode<JSAsyncGeneratorObject>,
    pub state: *const TNode<Smi>,
}

impl AsyncGeneratorReturnAssembler_GenerateAsyncGeneratorReturnImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> pair_TNode_JSFunction_3615 {
        let await_context = AsyncBuiltinsAssembler::AllocateAwaitContext(
            &raw mut (*(*this).this_).base.base,
            native_context,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(*(*this).generator),
        );
        rt::local!(var_on_resolve, TypedCodeAssemblerVariable<JSFunction>);
        TypedCodeAssemblerVariable::<JSFunction>::ctor::<{ PhiMachineRepresentationOf_JSFunction }>(
            var_on_resolve,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
        );
        let _var_on_resolve = rt::guard(var_on_resolve);
        rt::local!(var_on_reject, TypedCodeAssemblerVariable<JSFunction>);
        TypedCodeAssemblerVariable::<JSFunction>::ctor::<{ PhiMachineRepresentationOf_JSFunction }>(
            var_on_reject,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
        );
        let _var_on_reject = rt::guard(var_on_reject);
        rt::local!(closed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            closed,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _closed = rt::guard(closed);
        rt::local!(not_closed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_closed,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_closed = rt::guard(not_closed);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(AsyncGeneratorBuiltinsAssembler::IsGeneratorStateClosed(
                (*this).this_ as *mut AsyncGeneratorBuiltinsAssembler,
                *(*this).state,
            )),
            closed,
            not_closed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base.base.base, closed);
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_resolve,
            CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
                &raw mut (*(*this).this_).base.base.base.base,
                root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun,
                await_context,
                __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
            ),
        );
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_reject,
            CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
                &raw mut (*(*this).this_).base.base.base.base,
                root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun,
                await_context,
                __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base.base.base, not_closed);
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_resolve,
            CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
                &raw mut (*(*this).this_).base.base.base.base,
                root_index::kAsyncGeneratorReturnResolveClosureSharedFun,
                await_context,
                __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
            ),
        );
        TypedCodeAssemblerVariable::<JSFunction>::op_assign(
            var_on_reject,
            CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
                &raw mut (*(*this).this_).base.base.base.base,
                root_index::kAsyncGeneratorAwaitRejectClosureSharedFun,
                await_context,
                __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base.base.base, done);
        __Cr_make_pair_T_T_525_9be21::<TNode<JSFunction>, TNode<JSFunction>>(
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_resolve),
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_reject),
        )
    }
}

/// On-resolve closure for Await in AsyncGeneratorReturn
/// Resume the generator with "return" resume_mode, and finally perform
/// AsyncGeneratorResumeNext. Per
/// https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorReturnResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnResolveClosureAssembler) {
        AsyncGeneratorReturnResolveClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorReturnResolveClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
    }

    pub unsafe fn GenerateAsyncGeneratorReturnResolveClosureImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8950d.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a14e.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorAwaitResumeClosure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
            JSGeneratorObject::kReturn,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnResolveClosure(state: *mut CodeAssemblerState) {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        rt::local!(assembler, AsyncGeneratorReturnResolveClosureAssembler);
        AsyncGeneratorReturnResolveClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorReturnResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            806,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnResolveClosure,
        );
        AsyncGeneratorReturnResolveClosureAssembler::GenerateAsyncGeneratorReturnResolveClosureImpl(assembler);
    }
}

/// On-resolve closure for Await in AsyncGeneratorReturn
/// Perform AsyncGeneratorResolve({awaited_value}, true) and finally perform
/// AsyncGeneratorResumeNext.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnClosedResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedResolveClosureAssembler) {
        AsyncGeneratorReturnClosedResolveClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform AsyncGeneratorResolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
    }

    pub unsafe fn GenerateAsyncGeneratorReturnClosedResolveClosureImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d0c26.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3adb9.p() }),
        );
        let generator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncGeneratorObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        AsyncGeneratorBuiltinsAssembler::SetGeneratorNotAwaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncGeneratorObject>(generator),
        );
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-fulfilled step 2:
        //  Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *true*).
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<
            JSAsyncGeneratorObject,
            JSAny,
            ReadOnly<True>,
            Object,
        >(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::new_T::<Context>(context),
            generator,
            value,
            CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::new_T::<Context>(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform AsyncGeneratorResolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform AsyncGeneratorResolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedResolveClosure(state: *mut CodeAssemblerState) {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform AsyncGeneratorResolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        rt::local!(assembler, AsyncGeneratorReturnClosedResolveClosureAssembler);
        AsyncGeneratorReturnClosedResolveClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorReturnClosedResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            816,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnClosedResolveClosure,
        );
        AsyncGeneratorReturnClosedResolveClosureAssembler::GenerateAsyncGeneratorReturnClosedResolveClosureImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnClosedRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl rt::Destroy for AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedRejectClosureAssembler) {
        AsyncGeneratorReturnClosedRejectClosureAssembler::dtor(this)
    }
}

impl AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::ctor(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncGeneratorReturnClosedRejectClosureImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7855f.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30a44.p() }),
        );
        let generator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncGeneratorObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        AsyncGeneratorBuiltinsAssembler::AsyncGeneratorReturnClosedReject(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TNode::<Object>::new_T::<JSAny>(value),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::dtor(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedRejectClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncGeneratorReturnClosedRejectClosureAssembler);
        AsyncGeneratorReturnClosedRejectClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncGeneratorReturnClosedRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            834,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnClosedRejectClosure,
        );
        AsyncGeneratorReturnClosedRejectClosureAssembler::GenerateAsyncGeneratorReturnClosedRejectClosureImpl(
            assembler,
        );
    }
}
