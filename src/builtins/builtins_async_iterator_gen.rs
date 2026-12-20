// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-iterator-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor,
    Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor,
    Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor,
    Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor,
    Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::{__Cr_function_fn_cb280, __Cr_function_fn_ce11e};
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_NativeContext;
use crate::src::builtins::copies::lib::__utility::pair::{make_pair_TNode_Object_af4d, pair_TNode_Object_TNode_Boolean};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_16bcc, __Cr_source_location___impl_value_7021a,
    __Cr_source_location___impl_value_73f19, __Cr_source_location___impl_value_af545,
    __Cr_source_location___impl_value_b61e0, __Cr_source_location___impl_value_d61db,
    __Cr_source_location___impl_value_db9ef, __Cr_source_location___impl_value_f2dc2,
};
use crate::src::builtins::copies::lib::tuple::{tie_TNode_Object_TNode_Boolean, tuple_TNode_Object_ref_d666};
use crate::src::builtins::copies::src::codegen::tnode::{TNode_JSReceiver, TNode_NativeContext, TNode_ReadOnly_Undefined};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_JSAny,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Boolean, TNode_Context, TNode_HeapObject, TNode_Int32T, TNode_IntegralT, TNode_JSAny,
    TNode_JSFunction, TNode_JSPromise, TNode_MaybeObject, TNode_Object, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabel_Type, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_64ad2;
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::handles::handles::{Handle_Name, Handle_String_};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::instance_type::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE;
use crate::src::objects::js_objects::{JSAsyncFromSyncIterator, JSIteratorResult};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }

    // The 'next' and 'return' take an optional value parameter, and the 'throw'
    // method take an optional reason parameter.
    pub const kValueOrReasonArg: i32 = 0;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::ctor(this as *mut AsyncBuiltinsAssembler, state);
    }
}

pub type AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption = u32;
impl AsyncFromSyncBuiltinsAssembler {
    pub const kDoNotCloseOnRejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption = 0;
    pub const kCloseOnRejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption = 1;

    #[inline]
    pub unsafe fn Generate_AsyncFromSyncIteratorMethod(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode_Context,
        iterator: TNode_Object,
        sent_value: TNode_Object,
        name: Handle_String_,
        if_method_undefined: *const __Cr_function_fn_cb280,
        operation_name: *const i8,
        close_on_rejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabel_Type,
        initial_exception_value: optional_TNode_Object,
    ) {
        let get_method = AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50 {
            this_: this,
            context,
            name,
        };
        {
            rt::large_temp!(t_1, __Cr_function_fn_ce11e);
            __Cr_function_fn_ce11e::__Cr_ctor_Lambda_void_Lambda_647_b9c8a(t_1.p(), get_method);
            Self::Generate_AsyncFromSyncIteratorMethod_function_fn_ref(
                this,
                args,
                context,
                iterator,
                sent_value,
                t_1.live(),
                if_method_undefined,
                operation_name,
                close_on_rejection,
                reject_label_type,
                initial_exception_value,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
    pub context: TNode_Context,
    pub name: Handle_String_,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50 {
    #[inline]
    pub unsafe fn call(this: *const Self, sync_iterator: TNode_JSReceiver) -> TNode_JSAny {
        CodeStubAssembler::GetProperty(
            &raw mut (*(*this).this_).base.base.base,
            (*this).context,
            TNode_JSAny::new_JSReceiver(sync_iterator),
            Handle_Name::new_String_((*this).name),
        )
    }
}

// Synthetic Context for the AsyncFromSyncIterator rejection closure that
// closes the underlying sync iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub _empty: u8,
}

pub type AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields = u32;
impl AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub const kSyncIterator: AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields =
        Context::MIN_CONTEXT_SLOTS;
    pub const kLength: AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields = 3;
}

impl AsyncFromSyncBuiltinsAssembler {
    // This implements common steps found in various AsyncFromSyncIterator prototype
    // methods followed by
    // https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation. The
    // differences between the various prototype methods are handled by the
    // get_method and if_method_undefined callbacks.
    pub unsafe fn Generate_AsyncFromSyncIteratorMethod_function_fn_ref(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode_Context,
        iterator: TNode_Object,
        sent_value: TNode_Object,
        get_method: *const __Cr_function_fn_ce11e,
        if_method_undefined: *const __Cr_function_fn_cb280,
        operation_name: *const i8,
        close_on_rejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabel_Type,
        mut initial_exception_value: optional_TNode_Object,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base.base, context);
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut var_exception,
            if initial_exception_value.to_bool() {
                *optional_TNode_Object::op_deref(&raw mut initial_exception_value)
            } else {
                TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    &raw mut (*this).base.base.base,
                ))
            },
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut maybe_close_sync_then_reject_promise = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_close_sync_then_reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            reject_label_type,
        );
        let _maybe_close_sync_then_reject_promise = rt::guard(&raw mut maybe_close_sync_then_reject_promise);
        let mut maybe_close_sync_if_not_done_then_reject_promise = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_close_sync_if_not_done_then_reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            reject_label_type,
        );
        let _maybe_close_sync_if_not_done_then_reject_promise =
            rt::guard(&raw mut maybe_close_sync_if_not_done_then_reject_promise);
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base.base,
            CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    iterator,
                    rt::EMPTY.as_ptr(),
                )),
                JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
            ),
        );
        let async_iterator =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAsyncFromSyncIterator_JSAsyncFromSyncIterator(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    iterator,
                    rt::EMPTY.as_ptr(),
                ),
            );
        let sync_iterator = CodeStubAssembler::LoadObjectField_JSReceiver(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSAsyncFromSyncIterator(async_iterator),
            offset_of!(JSAsyncFromSyncIterator, sync_iterator_) as i32,
        );
        let method = __Cr_function_fn_ce11e::call(get_method, sync_iterator);
        if __Cr_function_fn_cb280::to_bool(if_method_undefined) {
            let mut if_isnotundefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_isnotundefined,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_isnotundefined = rt::guard(&raw mut if_isnotundefined);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(
                    &raw mut (*this).base.base.base,
                    method,
                )),
                &raw mut if_isnotundefined,
                goto_hint::kNone,
            );
            __Cr_function_fn_cb280::call(
                if_method_undefined,
                native_context,
                promise,
                sync_iterator,
                &raw mut maybe_close_sync_then_reject_promise,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_isnotundefined);
        }
        let mut iter_result = rt::room!(TypedCodeAssemblerVariable_JSAny);
        TypedCodeAssemblerVariable_JSAny::ctor(
            &raw mut iter_result,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _iter_result = rt::guard(&raw mut iter_result);
        {
            let mut has_sent_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut has_sent_value,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _has_sent_value = rt::guard(&raw mut has_sent_value);
            let mut no_sent_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut no_sent_value,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _no_sent_value = rt::guard(&raw mut no_sent_value);
            let mut merge = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut merge,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _merge = rt::guard(&raw mut merge);
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                &raw mut maybe_close_sync_then_reject_promise,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThan(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubArguments::GetLengthWithoutReceiver(args)),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        Self::kValueOrReasonArg as isize,
                    )),
                )),
                &raw mut has_sent_value,
                &raw mut no_sent_value,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut has_sent_value);
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut iter_result,
                CodeStubAssembler::Call_Object_TNode_Object_TNode_JSReceiver(
                    &raw mut (*this).base.base.base,
                    context,
                    method,
                    sync_iterator,
                    sent_value,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut merge);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut no_sent_value);
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut iter_result,
                CodeStubAssembler::Call_Object_TNode_JSReceiver(
                    &raw mut (*this).base.base.base,
                    context,
                    method,
                    sync_iterator,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut merge);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut merge);
        }
        let mut value = TNode_Object::new();
        let mut done = TNode_Boolean::new();
        let mut t_2: pair_TNode_Object_TNode_Boolean = Self::LoadIteratorResult(
            this,
            context,
            native_context,
            TypedCodeAssemblerVariable_JSAny::value(&raw const iter_result),
            &raw mut maybe_close_sync_then_reject_promise,
            &raw mut var_exception,
        );
        tuple_TNode_Object_ref_d666::op_assign_TNode_Object_TNode_Boolean_0(
            &mut tie_TNode_Object_TNode_Boolean(&raw mut value, &raw mut done),
            &raw mut t_2,
        );
        let promise_fun =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 6. Let valueWrapper be PromiseResolve(%Promise%, « value »).
        //    IfAbruptRejectPromise(valueWrapper, promiseCapability).
        let mut value_wrapper = TNode_Object::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                &raw mut maybe_close_sync_if_not_done_then_reject_promise,
                &raw mut var_exception,
            );
            let _handler_2 = rt::guard(&raw mut handler);
            value_wrapper = CodeAssembler::CallBuiltin_Object_c77c(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::PromiseResolve,
                TNode_Object::new_NativeContext(native_context),
                promise_fun,
                value,
            );
        }
        // 10. Let onFulfilled be CreateBuiltinFunction(unwrap, 1, "", « »).
        let on_fulfilled =
            AsyncBuiltinsAssembler::CreateUnwrapClosure(this as *mut AsyncBuiltinsAssembler, native_context, done);
        // 12. If done is true, or if closeOnRejection is false, then
        //   a. Let onRejected be undefined.
        // 13. Else,
        //   [...]
        //   b. Let onRejected be CreateBuiltinFunction(closeIterator, 1, "", « »).
        let mut on_rejected = TNode_Object::new();
        if close_on_rejection as i32 == Self::kCloseOnRejection as i32 {
            {
                rt::large_temp!(t_3, __Cr_function_fn_64ad2);
                rt::large_temp!(t_4, __Cr_function_fn_64ad2);
                on_rejected = CodeStubAssembler::Select_Object(
                    &raw mut (*this).base.base.base,
                    CodeStubAssembler::IsTrue(
                        &raw mut (*this).base.base.base,
                        TNode_Object::new_Boolean(done),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_b61e0.p(),
                        }),
                    ),
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_72bac(
                            t_3.p(),
                            AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
                                this_: this,
                            },
                        );
                        t_3.live()
                    },
                    {
                        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_38514(
                            t_4.p(),
                            AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182 {
                                this_: this,
                                native_context,
                                sync_iterator,
                            },
                        );
                        t_4.live()
                    },
                    branch_hint::kNone,
                );
            }
        } else {
            on_rejected = TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            ));
        }
        // 14. Perform ! PerformPromiseThen(valueWrapper,
        //     onFulfilled, onRejected, promiseCapability).
        CodeStubArguments::PopAndReturn(
            args,
            CodeAssembler::CallBuiltin_JSAny_43e3(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::PerformPromiseThen,
                TNode_Object::new_Context(context),
                value_wrapper,
                on_fulfilled,
                on_rejected,
                promise,
            ),
        );
        let mut reject_promise = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _reject_promise = rt::guard(&raw mut reject_promise);
        CodeStubAssembler::Bind(
            &raw mut (*this).base.base.base,
            &raw mut maybe_close_sync_if_not_done_then_reject_promise,
        );
        if close_on_rejection as i32 == Self::kCloseOnRejection as i32 {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFalse(
                    &raw mut (*this).base.base.base,
                    TNode_Object::new_Boolean(done),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16bcc.p() }),
                )),
                &raw mut maybe_close_sync_then_reject_promise,
                goto_hint::kNone,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut reject_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut maybe_close_sync_then_reject_promise);
        if close_on_rejection as i32 == Self::kCloseOnRejection as i32 {
            // 7. If valueWrapper is an abrupt completion, done is false, and
            //    closeOnRejection is true, then
            //   a. Set valueWrapper to Completion(IteratorClose(syncIteratorRecord,
            //      valueWrapper)).
            let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode_JSAny::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                sync_iterator_record.object,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut reject_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut reject_promise);
        let exception = TypedCodeAssemblerVariable_Object::value(&raw const var_exception);
        CodeAssembler::CallBuiltin_Object_803d(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode_Object::new_Context(context),
            promise,
            exception,
            CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base),
        );
        CodeStubArguments::PopAndReturn(args, TNode_JSAny::new_JSPromise(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_ReadOnly_Undefined {
        CodeStubAssembler::UndefinedConstant(&raw mut (*(*this).this_).base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
    pub native_context: TNode_NativeContext,
    pub sync_iterator: TNode_JSReceiver,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSFunction {
        AsyncFromSyncBuiltinsAssembler::CreateAsyncFromSyncIteratorCloseSyncAndRethrowClosure(
            (*this).this_,
            (*this).native_context,
            (*this).sync_iterator,
        )
    }
}

impl AsyncFromSyncBuiltinsAssembler {
    pub unsafe fn LoadIteratorResult(
        this: *mut Self,
        context: TNode_Context,
        native_context: TNode_NativeContext,
        iter_result: TNode_JSAny,
        if_exception: *mut CodeAssemblerLabel,
        var_exception: *mut TypedCodeAssemblerVariable_Object,
    ) -> pair_TNode_Object_TNode_Boolean {
        let mut if_fastpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fastpath,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fastpath = rt::guard(&raw mut if_fastpath);
        let mut if_slowpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_slowpath,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_slowpath = rt::guard(&raw mut if_slowpath);
        let mut merge = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut merge,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _merge = rt::guard(&raw mut merge);
        let mut to_boolean = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut to_boolean,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _to_boolean = rt::guard(&raw mut to_boolean);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut if_notanobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notanobject,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notanobject = rt::guard(&raw mut if_notanobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode_MaybeObject::new_JSAny(iter_result),
            )),
            &raw mut if_notanobject,
            goto_hint::kNone,
        );
        let iter_result_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base.base,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                iter_result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitiveMap(
                &raw mut (*this).base.base.base,
                iter_result_map,
            )),
            &raw mut if_notanobject,
            goto_hint::kNone,
        );
        let fast_iter_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::ITERATOR_RESULT_MAP_INDEX as i32,
        );
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*this).base.base.base.base_CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        let mut var_done = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_done, &raw mut (*this).base.base.base.base_CodeAssembler);
        let _var_done = rt::guard(&raw mut var_done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode_0ae0::new_Map(iter_result_map),
                TNode_0ae0::new_Object(fast_iter_result_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d61db.p() }),
            )),
            &raw mut if_fastpath,
            &raw mut if_slowpath,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_fastpath);
        let fast_iter_result =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                iter_result,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_done,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode_HeapObject::new_JSObject(fast_iter_result),
                JSIteratorResult::kDoneOffset as i32,
            ),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_value,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode_HeapObject::new_JSObject(fast_iter_result),
                JSIteratorResult::kValueOffset as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut merge);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_slowpath);
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            // Let nextDone be IteratorComplete(nextResult).
            // IfAbruptRejectPromise(nextDone, promiseCapability).
            let iter_result_done = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::done_string(CodeAssembler::factory(
                    &raw const (*this).base.base.base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
            ));
            // Let nextValue be IteratorValue(nextResult).
            // IfAbruptRejectPromise(nextValue, promiseCapability).
            let iter_result_value = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(CodeAssembler::factory(
                    &raw const (*this).base.base.base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
            ));
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_value, iter_result_value);
            TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_done, iter_result_done);
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut merge);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_notanobject);
        // Sync iterator result is not an object --- Produce a TypeError and jump
        // to the `if_exception` path.
        let error = TNode_Object::new_HeapObject(CodeStubAssembler::MakeTypeError_TNode_JSAny(
            &raw mut (*this).base.base.base,
            message_template::kIteratorResultNotAnObject,
            context,
            iter_result,
        ));
        TypedCodeAssemblerVariable_Object::op_assign(var_exception, error);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, if_exception);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut merge);
        // Ensure `iterResult.done` is a Boolean.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(&raw const var_done)),
            )),
            &raw mut to_boolean,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBoolean(
                &raw mut (*this).base.base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_done),
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut done,
            &raw mut to_boolean,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut to_boolean);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::ToBoolean,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_done),
        );
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut var_done, result);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut done);
        pair_TNode_Object_TNode_Boolean::new_TNode_Object_af3d(&mut make_pair_TNode_Object_af4d(
            TypedCodeAssemblerVariable_Object::value(&raw const var_value),
            CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_done),
                rt::EMPTY.as_ptr(),
            ),
        ))
    }

    pub unsafe fn CreateAsyncFromSyncIteratorCloseSyncAndRethrowClosure(
        this: *mut Self,
        native_context: TNode_NativeContext,
        sync_iterator: TNode_JSReceiver,
    ) -> TNode_JSFunction {
        let closure_context =
            Self::AllocateAsyncFromSyncIteratorCloseSyncAndRethrowContext(this, native_context, sync_iterator);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*this).base.base.base,
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
            closure_context,
            optional_TNode_NativeContext::__Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
                native_context,
            ),
        )
    }

    pub unsafe fn AllocateAsyncFromSyncIteratorCloseSyncAndRethrowContext(
        this: *mut Self,
        native_context: TNode_NativeContext,
        sync_iterator: TNode_JSReceiver,
    ) -> TNode_Context {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            native_context,
            int31_t::new(
                AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext::kLength as i32,
            ),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            &raw mut (*this).base.base.base,
            context,
            AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext::kSyncIterator as i32,
            TNode_Object::new_JSReceiver(sync_iterator),
        );
        context
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeNextAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeNextAssembler) {
        AsyncFromSyncIteratorPrototypeNextAssembler::dtor(this)
    }
}

impl AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::ctor(this as *mut AsyncFromSyncBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeNextImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            &raw mut (*this).base.base.base.base,
            argc,
        );
        let iterator = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let value = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(
            &raw mut args,
            AsyncFromSyncBuiltinsAssembler::kValueOrReasonArg,
        ));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73f19.p() }),
        );
        let get_method =
            AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda {
                this_: this,
                iterator,
            };
        {
            rt::large_temp!(t_1, __Cr_function_fn_ce11e);
            rt::temp!(t_2, __Cr_function_fn_cb280);
            __Cr_function_fn_ce11e::__Cr_ctor_Lambda_void_Lambda_647_0309f(t_1.p(), get_method);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod_function_fn_ref(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                &raw mut args,
                context,
                iterator,
                value,
                t_1.live(),
                {
                    *t_2.p() = __Cr_function_fn_cb280::new();
                    t_2.live()
                },
                c"[Async-from-Sync Iterator].prototype.next".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kCloseOnRejection,
                CodeAssemblerLabel::kDeferred,
                optional_TNode_Object::new_nullopt_t(nullopt),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFromSyncIteratorPrototypeNextAssembler);
        AsyncFromSyncIteratorPrototypeNextAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            325,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeNext,
        );
        AsyncFromSyncIteratorPrototypeNextAssembler::GenerateAsyncFromSyncIteratorPrototypeNextImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeNextAssembler,
    pub iterator: TNode_Object,
}

impl AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, unused: TNode_JSReceiver) -> TNode_Object {
        CodeStubAssembler::LoadObjectField(
            &raw mut (*(*this).this_).base.base.base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
                (*this).iterator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSAsyncFromSyncIterator, next_) as i32,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeReturnAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeReturnAssembler) {
        AsyncFromSyncIteratorPrototypeReturnAssembler::dtor(this)
    }
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::ctor(this as *mut AsyncFromSyncBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeReturnImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            &raw mut (*this).base.base.base.base,
            argc,
        );
        let iterator = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let value = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(
            &raw mut args,
            AsyncFromSyncBuiltinsAssembler::kValueOrReasonArg,
        ));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db9ef.p() }),
        );
        let if_return_undefined =
            AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda {
                this_: this,
                args: &raw mut args,
                context,
                value,
            };
        {
            rt::large_temp!(t_1, __Cr_function_fn_cb280);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                &raw mut args,
                context,
                iterator,
                value,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::return_string(CodeAssembler::factory(
                    &raw const (*this).base.base.base.base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
                {
                    __Cr_function_fn_cb280::__Cr_ctor_Lambda_void_Lambda_647_b07d3(t_1.p(), if_return_undefined);
                    t_1.live()
                },
                c"[Async-from-Sync Iterator].prototype.return".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kDoNotCloseOnRejection,
                CodeAssemblerLabel::kDeferred,
                optional_TNode_Object::new_nullopt_t(nullopt),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeReturn(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFromSyncIteratorPrototypeReturnAssembler);
        AsyncFromSyncIteratorPrototypeReturnAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            345,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeReturn,
        );
        AsyncFromSyncIteratorPrototypeReturnAssembler::GenerateAsyncFromSyncIteratorPrototypeReturnImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeReturnAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode_Context,
    pub value: TNode_Object,
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode_NativeContext,
        promise: TNode_JSPromise,
        sync_iterator: TNode_JSReceiver,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        // If return is undefined, then
        // Let iterResult be ! CreateIterResultObject(value, true)
        let iter_result = CodeAssembler::CallBuiltin_Object_0730(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::CreateIterResultObject,
            TNode_Object::new_Context((*this).context),
            (*this).value,
            CodeStubAssembler::TrueConstant(&raw mut (*(*this).this_).base.base.base.base),
        );
        // Perform ! Call(promiseCapability.[[Resolve]], undefined, « iterResult »).
        // IfAbruptRejectPromise(nextDone, promiseCapability).
        // Return promiseCapability.[[Promise]].
        CodeAssembler::CallBuiltin_Object_866d(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::ResolvePromise,
            TNode_Object::new_Context((*this).context),
            promise,
            iter_result,
        );
        CodeStubArguments::PopAndReturn((*this).args, TNode_JSAny::new_JSPromise(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeThrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeThrowAssembler) {
        AsyncFromSyncIteratorPrototypeThrowAssembler::dtor(this)
    }
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::ctor(this as *mut AsyncFromSyncBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeThrowImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            &raw mut (*this).base.base.base.base,
            argc,
        );
        let iterator = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        let reason = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(
            &raw mut args,
            AsyncFromSyncBuiltinsAssembler::kValueOrReasonArg,
        ));
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f2dc2.p() }),
        );
        // 8. If throw is undefined, then
        let if_throw_undefined =
            AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda {
                this_: this,
                args: &raw mut args,
                context,
            };
        {
            rt::large_temp!(t_1, __Cr_function_fn_cb280);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                &raw mut args,
                context,
                iterator,
                reason,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::throw_string(CodeAssembler::factory(
                    &raw const (*this).base.base.base.base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
                {
                    __Cr_function_fn_cb280::__Cr_ctor_Lambda_void_Lambda_647_99a42(t_1.p(), if_throw_undefined);
                    t_1.live()
                },
                c"[Async-from-Sync Iterator].prototype.throw".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kCloseOnRejection,
                CodeAssemblerLabel::kNonDeferred,
                optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_3c7eb(reason),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeThrow(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFromSyncIteratorPrototypeThrowAssembler);
        AsyncFromSyncIteratorPrototypeThrowAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            379,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeThrow,
        );
        AsyncFromSyncIteratorPrototypeThrowAssembler::GenerateAsyncFromSyncIteratorPrototypeThrowImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeThrowAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode_Context,
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode_NativeContext,
        promise: TNode_JSPromise,
        sync_iterator: TNode_JSReceiver,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        let mut var_reject_value = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut var_reject_value,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
        );
        let _var_reject_value = rt::guard(&raw mut var_reject_value);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
                &raw mut done,
                &raw mut var_reject_value,
            );
            let _handler = rt::guard(&raw mut handler);
            let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode_JSAny::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*(*this).this_).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                (*this).context,
                sync_iterator_record,
            );
        }
        // e. NOTE: The next step throws a *TypeError* to indicate that there
        //    was a protocol violation: syncIterator does not have a `throw`
        //    method.
        // f. NOTE: If closing syncIterator does not throw then the result of
        //    that operation is ignored, even if it yields a rejected promise.
        // g. Perform ! Call(promiseCapability.[[Reject]], *undefined*, « a
        //    newly created *TypeError* object »).
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_reject_value,
            TNode_Object::new_HeapObject(CodeStubAssembler::MakeTypeError(
                &raw mut (*(*this).this_).base.base.base.base,
                message_template::kThrowMethodMissing,
                (*this).context,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base.base.base, &raw mut done);
        CodeAssembler::CallBuiltin_Object_803d(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode_Object::new_Context((*this).context),
            promise,
            TypedCodeAssemblerVariable_Object::value(&raw const var_reject_value),
            CodeStubAssembler::TrueConstant(&raw mut (*(*this).this_).base.base.base.base),
        );
        CodeStubArguments::PopAndReturn((*this).args, TNode_JSAny::new_JSPromise(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl rt::Destroy for AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorCloseSyncAndRethrowAssembler) {
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::dtor(this)
    }
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::ctor(this as *mut AsyncFromSyncBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorCloseSyncAndRethrowImpl(this: *mut Self) {
        let error = Self::Parameter_Object(
            this,
            Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor::kError,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7021a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_af545.p() }),
        );
        let sync_iterator =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext::kSyncIterator
                        as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // iterator.next field is not used by IteratorCloseOnException.
        let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode_JSAny::new() };
        TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
            &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            sync_iterator_record.object,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                Runtime::kReThrow,
                TNode_Object::new_Context(context),
                error,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorCloseSyncAndRethrow(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFromSyncIteratorCloseSyncAndRethrowAssembler);
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorCloseSyncAndRethrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
        );
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::GenerateAsyncFromSyncIteratorCloseSyncAndRethrowImpl(
            &raw mut assembler,
        );
    }
}
