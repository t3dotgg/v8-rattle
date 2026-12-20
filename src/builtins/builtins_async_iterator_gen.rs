// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-iterator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_cb280, __Cr_function_fn_ce11e};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_TNode_Object_TNode_Boolean};
use crate::lib::source_location::source_location;
use crate::lib::tuple::tuple_TNode_Object_ref_d666;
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
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_16bcc, __Cr_source_location___impl_value_7021a,
    __Cr_source_location___impl_value_73f19, __Cr_source_location___impl_value_af545,
    __Cr_source_location___impl_value_b61e0, __Cr_source_location___impl_value_d61db,
    __Cr_source_location___impl_value_db9ef, __Cr_source_location___impl_value_f2dc2,
};
use crate::src::builtins::copies::lib::tuple::tie_TNode_Object_TNode_Boolean;
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_Object, TNode,
    Word32T, WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabel_Type, CodeAssemblerState, CodeAssembler_CheckedNode,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAsyncFromSyncIterator, JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, True, Undefined};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Object_aab6};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }

    /// The 'next' and 'return' take an optional value parameter, and the 'throw'
    /// method take an optional reason parameter.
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
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        name: Handle<String_>,
        if_method_undefined: *const __Cr_function_fn_cb280,
        operation_name: *const i8,
        close_on_rejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabel_Type,
        initial_exception_value: __Cr_optional_15d95<TNode<Object>>,
    ) {
        let get_method = AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50 {
            this_: this,
            context,
            name,
        };
        {
            rt::temp!(t_1, __Cr_function_fn_ce11e);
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
    pub context: TNode<Context>,
    pub name: Handle<String_>,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_50 {
    #[inline]
    pub unsafe fn call(this: *const Self, sync_iterator: TNode<JSReceiver>) -> TNode<JSAny> {
        CodeStubAssembler::GetProperty(
            &raw mut (*(*this).this_).base.base.base,
            (*this).context,
            TNode::<JSAny>::new_T::<JSReceiver>(sync_iterator),
            Handle::<Name>::new_T_172::<String_>((*this).name),
        )
    }
}

/// Synthetic Context for the AsyncFromSyncIterator rejection closure that
/// closes the underlying sync iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub _empty: u8,
}

pub type AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields = u32;
impl AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub const kSyncIterator: AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields =
        Context::MIN_CONTEXT_SLOTS;
    pub const kLength: AsyncFromSyncBuiltinsAssembler_AsyncFromSyncIteratorCloseSyncAndRethrowContext_Fields =
        Self::kSyncIterator + 1;
}

impl AsyncFromSyncBuiltinsAssembler {
    /// This implements common steps found in various AsyncFromSyncIterator prototype
    /// methods followed by
    /// https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation. The
    /// differences between the various prototype methods are handled by the
    /// get_method and if_method_undefined callbacks.
    pub unsafe fn Generate_AsyncFromSyncIteratorMethod_function_fn_ref(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        get_method: *const __Cr_function_fn_ce11e,
        if_method_undefined: *const __Cr_function_fn_cb280,
        operation_name: *const i8,
        close_on_rejection: AsyncFromSyncBuiltinsAssembler_CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabel_Type,
        mut initial_exception_value: __Cr_optional_15d95<TNode<Object>>,
    ) {
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base.base, context);
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
        );
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            if initial_exception_value.__Cr_to_bool_const_b2e93() {
                *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut initial_exception_value)
            } else {
                TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    &raw mut (*this).base.base.base,
                ))
            },
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(maybe_close_sync_then_reject_promise, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_close_sync_then_reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            reject_label_type,
        );
        let _maybe_close_sync_then_reject_promise = rt::guard(maybe_close_sync_then_reject_promise);
        rt::local!(maybe_close_sync_if_not_done_then_reject_promise, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_close_sync_if_not_done_then_reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            reject_label_type,
        );
        let _maybe_close_sync_if_not_done_then_reject_promise =
            rt::guard(maybe_close_sync_if_not_done_then_reject_promise);
        // At this time %AsyncFromSyncIterator% does not escape to user code, and so
        // cannot be called with an incompatible receiver.
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base.base,
            CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    iterator,
                    rt::EMPTY.as_ptr(),
                )),
                instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
            ),
        );
        let async_iterator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncFromSyncIterator_JSAsyncFromSyncIterator(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    iterator,
                    rt::EMPTY.as_ptr(),
                ),
            );
        let sync_iterator = CodeStubAssembler::LoadObjectField_JSReceiver(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFromSyncIterator>(async_iterator),
            offset_of!(JSAsyncFromSyncIterator, sync_iterator_) as i32,
        );
        let method = __Cr_function_fn_ce11e::__Cr_call_T_const_bc355(get_method, sync_iterator);
        if __Cr_function_fn_cb280::to_bool(if_method_undefined) {
            rt::local!(if_isnotundefined, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_isnotundefined,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_isnotundefined = rt::guard(if_isnotundefined);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNullOrUndefined(
                    &raw mut (*this).base.base.base,
                    method,
                )),
                if_isnotundefined,
                goto_hint::kNone,
            );
            __Cr_function_fn_cb280::call_TNode_NativeContext(
                if_method_undefined,
                native_context,
                promise,
                sync_iterator,
                maybe_close_sync_then_reject_promise,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_isnotundefined);
        }
        rt::local!(iter_result, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor::<{ PhiMachineRepresentationOf_JSAny }>(
            iter_result,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _iter_result = rt::guard(iter_result);
        {
            rt::local!(has_sent_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                has_sent_value,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _has_sent_value = rt::guard(has_sent_value);
            rt::local!(no_sent_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                no_sent_value,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _no_sent_value = rt::guard(no_sent_value);
            rt::local!(merge, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                merge,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _merge = rt::guard(merge);
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_close_sync_then_reject_promise,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeStubArguments::GetLengthWithoutReceiver(args)),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        Self::kValueOrReasonArg as isize,
                    )),
                )),
                has_sent_value,
                no_sent_value,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, has_sent_value);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                iter_result,
                CodeStubAssembler::Call_Object_TNode_Object(
                    &raw mut (*this).base.base.base,
                    context,
                    method,
                    sync_iterator,
                    sent_value,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, merge);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, no_sent_value);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                iter_result,
                CodeStubAssembler::Call_Object_TNode_JSReceiver(
                    &raw mut (*this).base.base.base,
                    context,
                    method,
                    sync_iterator,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, merge);
            CodeStubAssembler::Bind(&raw mut (*this).base.base.base, merge);
        }
        let mut value = TNode::<Object>::new();
        let mut done = TNode::<Boolean>::new();
        let mut t_2 = Self::LoadIteratorResult(
            this,
            context,
            native_context,
            TypedCodeAssemblerVariable::<JSAny>::value(iter_result),
            maybe_close_sync_then_reject_promise,
            var_exception,
        );
        tuple_TNode_Object_ref_d666::op_assign_TNode_Object_TNode_Boolean_0(
            &mut tie_TNode_Object_TNode_Boolean(&raw mut value, &raw mut done),
            &raw mut t_2,
        );
        let promise_fun =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 6. Let valueWrapper be PromiseResolve(%Promise%, « value »).
        //    IfAbruptRejectPromise(valueWrapper, promiseCapability).
        let value_wrapper: TNode<Object> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_close_sync_if_not_done_then_reject_promise,
                var_exception,
            );
            let _handler_2 = rt::guard(handler);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSFunction, Object, Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::PromiseResolve,
                TNode::<Object>::new_T::<NativeContext>(native_context),
                promise_fun,
                value,
            )
        };
        // 10. Let onFulfilled be CreateBuiltinFunction(unwrap, 1, "", « »).
        let on_fulfilled =
            AsyncBuiltinsAssembler::CreateUnwrapClosure(this as *mut AsyncBuiltinsAssembler, native_context, done);
        // 12. If done is true, or if closeOnRejection is false, then
        //   a. Let onRejected be undefined.
        // 13. Else,
        //   [...]
        //   b. Let onRejected be CreateBuiltinFunction(closeIterator, 1, "", « »).
        let on_rejected: TNode<Object> = if close_on_rejection == Self::kCloseOnRejection {
            {
                rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
                rt::temp!(t_4, __Cr_function_7c2b3<TNode<Object>>);
                CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                    &raw mut (*this).base.base.base,
                    CodeStubAssembler::IsTrue(
                        &raw mut (*this).base.base.base,
                        TNode::<Object>::new_T::<Boolean>(done),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_b61e0.p(),
                        }),
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_72bac(
                            t_3.p(),
                            AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
                                this_: this,
                            },
                        );
                        t_3.live()
                    },
                    {
                        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_38514(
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
                )
            }
        } else {
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            ))
        };
        // 14. Perform ! PerformPromiseThen(valueWrapper,
        //     onFulfilled, onRejected, promiseCapability).
        CodeStubArguments::PopAndReturn(
            args,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<Object, JSFunction, Object, JSPromise, JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::PerformPromiseThen,
                TNode::<Object>::new_T::<Context>(context),
                value_wrapper,
                on_fulfilled,
                on_rejected,
                promise,
            ),
        );
        rt::local!(reject_promise, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            reject_promise,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _reject_promise = rt::guard(reject_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, maybe_close_sync_if_not_done_then_reject_promise);
        if close_on_rejection == Self::kCloseOnRejection {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFalse(
                    &raw mut (*this).base.base.base,
                    TNode::<Object>::new_T::<Boolean>(done),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16bcc.p() }),
                )),
                maybe_close_sync_then_reject_promise,
                goto_hint::kNone,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, reject_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, maybe_close_sync_then_reject_promise);
        if close_on_rejection == Self::kCloseOnRejection {
            // 7. If valueWrapper is an abrupt completion, done is false, and
            //    closeOnRejection is true, then
            //   a. Set valueWrapper to Completion(IteratorClose(syncIteratorRecord,
            //      valueWrapper)).
            let sync_iterator_record =
                TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<JSAny>::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                sync_iterator_record.object,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, reject_promise);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, reject_promise);
        let exception = TypedCodeAssemblerVariable::<Object>::value(var_exception);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSPromise, Object, ReadOnly<True>, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            exception,
            CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base),
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSPromise>(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_181 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        CodeStubAssembler::UndefinedConstant(&raw mut (*(*this).this_).base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
    pub native_context: TNode<NativeContext>,
    pub sync_iterator: TNode<JSReceiver>,
}

impl AsyncFromSyncBuiltinsAssembler_Generate_AsyncFromSyncIteratorMethod_Lambda_182 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSFunction> {
        AsyncFromSyncBuiltinsAssembler::CreateAsyncFromSyncIteratorCloseSyncAndRethrowClosure(
            (*this).this_,
            (*this).native_context,
            (*this).sync_iterator,
        )
    }
}

impl AsyncFromSyncBuiltinsAssembler {
    /// Load "value" and "done" from an iterator result object. If an exception
    /// is thrown at any point, jumps to the `if_exception` label with exception
    /// stored in `var_exception`.
    ///
    /// Returns a Pair of Nodes, whose first element is the value of the "value"
    /// property, and whose second element is the value of the "done" property,
    /// converted to a Boolean if needed.
    pub unsafe fn LoadIteratorResult(
        this: *mut Self,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        iter_result: TNode<JSAny>,
        if_exception: *mut CodeAssemblerLabel,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) -> pair_TNode_Object_TNode_Boolean {
        rt::local!(if_fastpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fastpath,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fastpath = rt::guard(if_fastpath);
        rt::local!(if_slowpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_slowpath,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_slowpath = rt::guard(if_slowpath);
        rt::local!(merge, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            merge,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _merge = rt::guard(merge);
        rt::local!(to_boolean, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            to_boolean,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _to_boolean = rt::guard(to_boolean);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        rt::local!(if_notanobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notanobject,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notanobject = rt::guard(if_notanobject);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(iter_result),
            )),
            if_notanobject,
            goto_hint::kNone,
        );
        let iter_result_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                iter_result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsNotPrimitiveMap(
                &raw mut (*this).base.base.base,
                iter_result_map,
            )),
            if_notanobject,
            goto_hint::kNone,
        );
        let fast_iter_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::ITERATOR_RESULT_MAP_INDEX as i32,
        );
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_done, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_done = rt::guard(var_done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(iter_result_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(fast_iter_result_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d61db.p() }),
            )),
            if_fastpath,
            if_slowpath,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_fastpath);
        let fast_iter_result =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                iter_result,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_done,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<JSObject>(fast_iter_result),
                JSIteratorResult::kDoneOffset as i32,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_value,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<JSObject>(fast_iter_result),
                JSIteratorResult::kValueOffset as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, merge);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_slowpath);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            // Let nextDone be IteratorComplete(nextResult).
            // IfAbruptRejectPromise(nextDone, promiseCapability).
            let iter_result_done = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_done_string_15b91(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base_CodeAssembler)
                        as *mut FactoryBase<Factory>,
                )),
            ));
            // Let nextValue be IteratorValue(nextResult).
            // IfAbruptRejectPromise(nextValue, promiseCapability).
            let iter_result_value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base_CodeAssembler)
                        as *mut FactoryBase<Factory>,
                )),
            ));
            TypedCodeAssemblerVariable::<Object>::op_assign(var_value, iter_result_value);
            TypedCodeAssemblerVariable::<Object>::op_assign(var_done, iter_result_done);
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, merge);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_notanobject);
        // Sync iterator result is not an object --- Produce a TypeError and jump
        // to the `if_exception` path.
        let error = TNode::<Object>::new_T::<HeapObject>(CodeStubAssembler::MakeTypeError_TNode_JSAny(
            &raw mut (*this).base.base.base,
            message_template::kIteratorResultNotAnObject,
            context,
            iter_result,
        ));
        TypedCodeAssemblerVariable::<Object>::op_assign(var_exception, error);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, if_exception);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, merge);
        // Ensure `iterResult.done` is a Boolean.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<Object>(TypedCodeAssemblerVariable::<Object>::value(var_done)),
            )),
            to_boolean,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBoolean(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_done),
                    rt::EMPTY.as_ptr(),
                )),
            )),
            done,
            to_boolean,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, to_boolean);
        let result = CodeAssembler::CallBuiltin::<Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::ToBoolean,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_done),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(var_done, result);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done);
        pair_TNode_Object_TNode_Boolean::new_TNode_Object_af3d(&mut __Cr_make_pair_T_T_525_9be21::<
            TNode<Object>,
            CodeAssembler_CheckedNode<Object, true>,
        >(
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_done),
                rt::EMPTY.as_ptr(),
            ),
        ))
    }

    pub unsafe fn CreateAsyncFromSyncIteratorCloseSyncAndRethrowClosure(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<JSFunction> {
        let closure_context =
            Self::AllocateAsyncFromSyncIteratorCloseSyncAndRethrowContext(this, native_context, sync_iterator);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            &raw mut (*this).base.base.base,
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
            closure_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        )
    }

    pub unsafe fn AllocateAsyncFromSyncIteratorCloseSyncAndRethrowContext(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<Context> {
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
            TNode::<Object>::new_T::<JSReceiver>(sync_iterator),
        );
        context
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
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
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeNextImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let iterator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(
            args,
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
            rt::temp!(t_1, __Cr_function_fn_ce11e);
            rt::temp!(t_2, __Cr_function_fn_cb280);
            __Cr_function_fn_ce11e::__Cr_ctor_Lambda_void_Lambda_647_0309f(t_1.p(), get_method);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod_function_fn_ref(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                value,
                t_1.live(),
                {
                    *t_2.p() = __Cr_function_fn_cb280::__Cr_new_142be();
                    t_2.live()
                },
                c"[Async-from-Sync Iterator].prototype.next".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kCloseOnRejection,
                CodeAssemblerLabel::kDeferred,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        rt::local!(assembler, AsyncFromSyncIteratorPrototypeNextAssembler);
        AsyncFromSyncIteratorPrototypeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            325,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeNext,
        );
        AsyncFromSyncIteratorPrototypeNextAssembler::GenerateAsyncFromSyncIteratorPrototypeNextImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeNextAssembler,
    pub iterator: TNode<Object>,
}

impl AsyncFromSyncIteratorPrototypeNextAssembler_GenerateAsyncFromSyncIteratorPrototypeNextImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, unused: TNode<JSReceiver>) -> TNode<Object> {
        CodeStubAssembler::LoadObjectField(
            &raw mut (*(*this).this_).base.base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
                (*this).iterator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSAsyncFromSyncIterator, next_) as i32,
        )
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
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
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeReturnImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let iterator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(
            args,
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
                args,
                context,
                value,
            };
        {
            rt::temp!(t_1, __Cr_function_fn_cb280);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                value,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_return_string_2a925(CodeAssembler::factory(
                        &raw const (*this).base.base.base.base.base_CodeAssembler,
                    )
                        as *mut FactoryBase<Factory>),
                ),
                {
                    __Cr_function_fn_cb280::__Cr_ctor_Lambda_void_Lambda_647_b07d3(t_1.p(), if_return_undefined);
                    t_1.live()
                },
                c"[Async-from-Sync Iterator].prototype.return".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kDoNotCloseOnRejection,
                CodeAssemblerLabel::kDeferred,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        rt::local!(assembler, AsyncFromSyncIteratorPrototypeReturnAssembler);
        AsyncFromSyncIteratorPrototypeReturnAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            345,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeReturn,
        );
        AsyncFromSyncIteratorPrototypeReturnAssembler::GenerateAsyncFromSyncIteratorPrototypeReturnImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeReturnAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode<Context>,
    pub value: TNode<Object>,
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler_GenerateAsyncFromSyncIteratorPrototypeReturnImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        // If return is undefined, then
        // Let iterResult be ! CreateIterResultObject(value, true)
        let iter_result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, ReadOnly<True>, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::CreateIterResultObject,
            TNode::<Object>::new_T::<Context>((*this).context),
            (*this).value,
            CodeStubAssembler::TrueConstant(&raw mut (*(*this).this_).base.base.base.base),
        );
        // Perform ! Call(promiseCapability.[[Resolve]], undefined, « iterResult »).
        // IfAbruptRejectPromise(nextDone, promiseCapability).
        // Return promiseCapability.[[Promise]].
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSPromise, Object, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::ResolvePromise,
            TNode::<Object>::new_T::<Context>((*this).context),
            promise,
            iter_result,
        );
        CodeStubArguments::PopAndReturn((*this).args, TNode::<JSAny>::new_T::<JSPromise>(promise));
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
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
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
    }

    pub unsafe fn GenerateAsyncFromSyncIteratorPrototypeThrowImpl(this: *mut Self) {
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base.base.base, argc);
        let iterator = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        let reason = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(
            args,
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
                args,
                context,
            };
        {
            rt::temp!(t_1, __Cr_function_fn_cb280);
            AsyncFromSyncBuiltinsAssembler::Generate_AsyncFromSyncIteratorMethod(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                reason,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_throw_string_820bb(CodeAssembler::factory(
                        &raw const (*this).base.base.base.base.base_CodeAssembler,
                    )
                        as *mut FactoryBase<Factory>),
                ),
                {
                    __Cr_function_fn_cb280::__Cr_ctor_Lambda_void_Lambda_647_99a42(t_1.p(), if_throw_undefined);
                    t_1.live()
                },
                c"[Async-from-Sync Iterator].prototype.throw".as_ptr(),
                AsyncFromSyncBuiltinsAssembler::kCloseOnRejection,
                CodeAssemblerLabel::kNonDeferred,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(reason),
            );
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        rt::local!(assembler, AsyncFromSyncIteratorPrototypeThrowAssembler);
        AsyncFromSyncIteratorPrototypeThrowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            379,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeThrow,
        );
        AsyncFromSyncIteratorPrototypeThrowAssembler::GenerateAsyncFromSyncIteratorPrototypeThrowImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda {
    pub this_: *mut AsyncFromSyncIteratorPrototypeThrowAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode<Context>,
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler_GenerateAsyncFromSyncIteratorPrototypeThrowImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        // a. NOTE: If syncIterator does not have a `throw` method, close it to
        //    give it a chance to clean up before we reject the capability.
        // b. Let closeCompletion be NormalCompletion(~empty~).
        // c. Let result be Completion(IteratorClose(syncIteratorRecord,
        //    closeCompletion)).
        rt::local!(var_reject_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_reject_value,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
        );
        let _var_reject_value = rt::guard(var_reject_value);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
                done,
                var_reject_value,
            );
            let _handler = rt::guard(handler);
            let sync_iterator_record =
                TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<JSAny>::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*(*this).this_).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                (*this).context,
                sync_iterator_record,
            );
            // d. IfAbruptRejectPromise(result, promiseCapability).
            // (Done below)
        }
        // e. NOTE: The next step throws a *TypeError* to indicate that there
        //    was a protocol violation: syncIterator does not have a `throw`
        //    method.
        // f. NOTE: If closing syncIterator does not throw then the result of
        //    that operation is ignored, even if it yields a rejected promise.
        // g. Perform ! Call(promiseCapability.[[Reject]], *undefined*, « a
        //    newly created *TypeError* object »).
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_reject_value,
            TNode::<Object>::new_T::<HeapObject>(CodeStubAssembler::MakeTypeError(
                &raw mut (*(*this).this_).base.base.base.base,
                message_template::kThrowMethodMissing,
                (*this).context,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base.base.base, done);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSPromise, Object, ReadOnly<True>, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode::<Object>::new_T::<Context>((*this).context),
            promise,
            TypedCodeAssemblerVariable::<Object>::value(var_reject_value),
            CodeStubAssembler::TrueConstant(&raw mut (*(*this).this_).base.base.base.base),
        );
        CodeStubArguments::PopAndReturn((*this).args, TNode::<JSAny>::new_T::<JSPromise>(promise));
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
        // https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation
        //
        // 13. [...]
        //   a. Let closeIterator be a new Abstract Closure with parameters (error)
        //      that captures syncIteratorRecord and performs the following steps
        //      when called:
        //        i. Return ? IteratorClose(syncIteratorRecord,
        //           ThrowCompletion(error)).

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
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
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
        let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<JSAny>::new() };
        TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
            &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            sync_iterator_record.object,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                Runtime::kReThrow,
                TNode::<Object>::new_T::<Context>(context),
                error,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::dtor(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorCloseSyncAndRethrow(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFromSyncIteratorCloseSyncAndRethrowAssembler);
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFromSyncIteratorCloseSyncAndRethrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
        );
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::GenerateAsyncFromSyncIteratorCloseSyncAndRethrowImpl(
            assembler,
        );
    }
}
