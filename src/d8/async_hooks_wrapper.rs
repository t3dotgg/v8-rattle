// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/async-hooks-wrapper.cc, src/d8/async-hooks-wrapper.h

use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, Object, Private, side_effect_type};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, Primitive, String_, Undefined, new_string_type};
use crate::include::v8_promise::{Promise, PromiseHookType, promise_hook_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__vector::vector::vector_shared_ptr_AsyncHooksWrap;
use crate::lib::stack::stack_AsyncContext;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::common::globals::allocation_type;
use crate::src::d8::copies::lib::__memory::shared_ptr::make_shared_AsyncHooksWrap_Isolate_ptr_ref_0;
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::handles::handles::{DirectHandle, direct_handle_Object};
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::managed::{CppGCManaged, CppGCManaged_Ptr, TypeIdForManaged};

pub unsafe fn UnwrapHook(info: *const FunctionCallbackInfo<Value>) -> CppGCManaged_Ptr<AsyncHooksWrap> {
    let v8_isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _scope = rt::scoped(HandleScope::new(v8_isolate));
    let hook = FunctionCallbackInfo::<Value>::This::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
    >(info);
    let hooks = PerIsolateData::GetAsyncHooks(PerIsolateData::Get(v8_isolate));
    if !FunctionTemplate::HasInstance(
        Local::<FunctionTemplate>::op_arrow(&PersistentBase::<FunctionTemplate>::Get(
            &raw const (*hooks).async_hook_ctor.base,
            v8_isolate,
        )),
        Local::<Value>::new_T_373::<Object>(hook),
    ) {
        Isolate::ThrowError_i8_array_ref::<53, 53>(
            v8_isolate,
            c"Invalid 'this' passed instead of AsyncHooks instance".as_ptr() as *const [i8; 53],
        );
        return CppGCManaged_Ptr::<AsyncHooksWrap>::new();
    }
    let handle = Utils::OpenDirectHandle_Data_ptr(
        Local::<Data>::op_deref(&Object::GetInternalField(Local::<Object>::op_arrow(&raw const hook), 0)),
        false,
    );
    CppGCManaged::<AsyncHooksWrap>::ptr::<{ TypeIdForManaged::<AsyncHooksWrap>::internal_value_4023e }>(
        internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, CppGCManaged<AsyncHooksWrap>>(
            handle,
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow()
        .internal_op_arrow_const_e867b()
        .op_arrow(),
    )
}

pub unsafe fn EnableHook(info: *const FunctionCallbackInfo<Value>) {
    let mut wrap = UnwrapHook(info);
    let _wrap = rt::guard(&raw mut wrap);
    if CppGCManaged_Ptr::<AsyncHooksWrap>::to_bool(&raw const wrap) {
        AsyncHooksWrap::Enable(CppGCManaged_Ptr::<AsyncHooksWrap>::op_arrow(&raw mut wrap));
    }
}

pub unsafe fn DisableHook(info: *const FunctionCallbackInfo<Value>) {
    let mut wrap = UnwrapHook(info);
    let _wrap = rt::guard(&raw mut wrap);
    if CppGCManaged_Ptr::<AsyncHooksWrap>::to_bool(&raw const wrap) {
        AsyncHooksWrap::Disable(CppGCManaged_Ptr::<AsyncHooksWrap>::op_arrow(&raw mut wrap));
    }
}

impl AsyncHooks {
    pub unsafe fn ctor(this: *mut Self, v8_isolate: *mut Isolate) {
        (*this).async_hook_ctor = Persistent::<FunctionTemplate>::new();
        (*this).async_wraps_ = vector_shared_ptr_AsyncHooksWrap::new();
        (*this).v8_isolate_ = v8_isolate;
        (*this).async_hooks_templ = Persistent::<ObjectTemplate>::new();
        (*this).async_id_symbol = Persistent::<Private>::new();
        (*this).trigger_id_symbol = Persistent::<Private>::new();
        (*this).asyncContexts = stack_AsyncContext::new();
        (*this).skip_after_termination_ = false;
        let mut ctx = rt::room!(AsyncContext);
        ctx.execution_async_id = 1.0;
        ctx.trigger_async_id = 0.0;
        stack_AsyncContext::__Cr_push_T_a53f5::<32>(&raw mut (*this).asyncContexts, &raw const ctx);
        (*this).current_async_id = 1.0;
        let _handle_scope = rt::scoped(HandleScope::new((*this).v8_isolate_));
        PersistentBase::<FunctionTemplate>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).async_hook_ctor.base,
            (*this).v8_isolate_,
            &FunctionTemplate::New(
                (*this).v8_isolate_,
                None,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&PersistentBase::<FunctionTemplate>::Get(
                &raw const (*this).async_hook_ctor.base,
                (*this).v8_isolate_,
            )),
            String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                (*this).v8_isolate_,
                c"AsyncHook".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            ),
        );
        PersistentBase::<ObjectTemplate>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).async_hooks_templ.base,
            (*this).v8_isolate_,
            &FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(
                &PersistentBase::<FunctionTemplate>::Get(&raw const (*this).async_hook_ctor.base, (*this).v8_isolate_),
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&PersistentBase::<ObjectTemplate>::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )),
            1,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&PersistentBase::<ObjectTemplate>::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )) as *mut Template,
            (*this).v8_isolate_,
            c"enable".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                (*this).v8_isolate_,
                Some(EnableHook),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&PersistentBase::<ObjectTemplate>::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )) as *mut Template,
            (*this).v8_isolate_,
            c"disable".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                (*this).v8_isolate_,
                Some(DisableHook),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        PersistentBase::<Private>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).async_id_symbol.base,
            (*this).v8_isolate_,
            &Private::New((*this).v8_isolate_, Local::<String_>::new()),
        );
        PersistentBase::<Private>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).trigger_id_symbol.base,
            (*this).v8_isolate_,
            &Private::New((*this).v8_isolate_, Local::<String_>::new()),
        );
        Isolate::SetPromiseHook((*this).v8_isolate_, Some(Self::ShellPromiseHook_plain));
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetPromiseHook((*this).v8_isolate_, None);
        vector_shared_ptr_AsyncHooksWrap::__Cr_clear_ba729(&raw mut (*this).async_wraps_);
        stack_AsyncContext::__Cr_dtor_1f129::<32, 32>(&raw mut (*this).asyncContexts);
        Persistent::<Private>::dtor(&raw mut (*this).trigger_id_symbol);
        Persistent::<Private>::dtor(&raw mut (*this).async_id_symbol);
        Persistent::<ObjectTemplate>::dtor(&raw mut (*this).async_hooks_templ);
        vector_shared_ptr_AsyncHooksWrap::__Cr_dtor_9a447(&raw mut (*this).async_wraps_);
        Persistent::<FunctionTemplate>::dtor(&raw mut (*this).async_hook_ctor);
    }
}

impl AsyncHooksWrap {
    pub unsafe fn Enable(this: *mut Self) { (*this).enabled_ = true; }

    pub unsafe fn Disable(this: *mut Self) { (*this).enabled_ = false; }

    #[inline]
    pub unsafe fn init_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::Get(&raw const (*this).init_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_init_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).init_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn before_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::Get(&raw const (*this).before_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_before_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).before_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn after_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::Get(&raw const (*this).after_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_after_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).after_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn promiseResolve_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::Get(&raw const (*this).promiseResolve_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_promiseResolve_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).promiseResolve_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }
}

impl AsyncHooks {
    pub unsafe fn GetExecutionAsyncId(this: *const Self) -> f64 {
        (*stack_AsyncContext::top_const(&raw const (*this).asyncContexts)).execution_async_id
    }

    pub unsafe fn GetTriggerAsyncId(this: *const Self) -> f64 {
        (*stack_AsyncContext::top_const(&raw const (*this).asyncContexts)).trigger_async_id
    }

    pub unsafe fn CreateHook(this: *mut Self, info: *const FunctionCallbackInfo<Value>) -> Local<Object> {
        let v8_isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, v8_isolate);
        let _handle_scope = rt::guard(handle_scope);
        if Isolate::IsExecutionTerminating(v8_isolate) {
            return Local::<Object>::new();
        }
        let currentContext = Isolate::GetCurrentContext(v8_isolate);
        if FunctionCallbackInfo::<Value>::Length(info) != 1
            || !Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<39, 39>(
                v8_isolate,
                c"Invalid arguments passed to createHook".as_ptr() as *const [i8; 39],
            );
            return Local::<Object>::new();
        }
        let mut wrap = make_shared_AsyncHooksWrap_Isolate_ptr_ref_0(v8_isolate);
        let _wrap = rt::guard(&raw mut wrap);
        let fn_obj = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<Object>();
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, v8_isolate);
        let _try_catch = rt::guard(try_catch);
        let init_maybe_func = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const fn_obj),
            currentContext,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                v8_isolate,
                c"init".as_ptr() as *const [i8; 5],
                new_string_type::kNormal,
            )),
        );
        let mut init_func = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const init_maybe_func, &raw mut init_func)
            && Value::IsFunction(Local::<Value>::op_arrow(&raw const init_func))
        {
            AsyncHooksWrap::set_init_function(wrap.op_arrow(), init_func.v8_As_const_432_fa655::<Function>());
        } else {
            TryCatch::ReThrow(try_catch);
        }
        let before_maybe_func = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const fn_obj),
            currentContext,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
                v8_isolate,
                c"before".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
        );
        let mut before_func = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const before_maybe_func, &raw mut before_func)
            && Value::IsFunction(Local::<Value>::op_arrow(&raw const before_func))
        {
            AsyncHooksWrap::set_before_function(wrap.op_arrow(), before_func.v8_As_const_432_fa655::<Function>());
        } else {
            TryCatch::ReThrow(try_catch);
        }
        let after_maybe_func = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const fn_obj),
            currentContext,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<6, 6>(
                v8_isolate,
                c"after".as_ptr() as *const [i8; 6],
                new_string_type::kNormal,
            )),
        );
        let mut after_func = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const after_maybe_func, &raw mut after_func)
            && Value::IsFunction(Local::<Value>::op_arrow(&raw const after_func))
        {
            AsyncHooksWrap::set_after_function(wrap.op_arrow(), after_func.v8_As_const_432_fa655::<Function>());
        } else {
            TryCatch::ReThrow(try_catch);
        }
        let promiseResolve_maybe_func = Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const fn_obj),
            currentContext,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<15, 15>(
                v8_isolate,
                c"promiseResolve".as_ptr() as *const [i8; 15],
                new_string_type::kNormal,
            )),
        );
        let mut promiseResolve_func = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &raw const promiseResolve_maybe_func,
            &raw mut promiseResolve_func,
        ) && Value::IsFunction(Local::<Value>::op_arrow(&raw const promiseResolve_func))
        {
            AsyncHooksWrap::set_promiseResolve_function(
                wrap.op_arrow(),
                promiseResolve_func.v8_As_const_432_fa655::<Function>(),
            );
        } else {
            TryCatch::ReThrow(try_catch);
        }
        let obj = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&PersistentBase::<ObjectTemplate>::Get(
                &raw const (*this).async_hooks_templ.base,
                v8_isolate,
            )),
            currentContext,
        ));
        let managed = DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_84c5b::<
            CppGCManaged<AsyncHooksWrap>,
        >(CppGCManaged::<AsyncHooksWrap>::Create_shared_ptr_AsyncHooksWrap(
            v8_isolate as *mut crate::src::execution::isolate::Isolate,
            size_of::<AsyncHooksWrap>(),
            shared_ptr::<AsyncHooksWrap, *mut AsyncHooksWrap>::__Cr_new_T_d58d3(wrap),
            allocation_type::kYoung,
        ));
        Object::SetInternalField(
            Local::<Object>::op_arrow(&raw const obj),
            0,
            Local::<Data>::new_T_373::<Value>(Utils::ToLocal_DirectHandle_Object(managed)),
        );
        vector_shared_ptr_AsyncHooksWrap::__Cr_push_back_T_8df2d(&raw mut (*this).async_wraps_, &raw mut wrap);
        EscapableHandleScope::Escape::<Object>(handle_scope, obj)
    }

    pub unsafe fn ShellPromiseHook(type_: PromiseHookType, promise: Local<Promise>, parent: Local<Value>) {
        let v8_isolate = Isolate::GetCurrent();
        let hooks = PerIsolateData::GetAsyncHooks(PerIsolateData::Get(v8_isolate));
        if Isolate::IsExecutionTerminating(v8_isolate) || (*hooks).skip_after_termination_ {
            (*hooks).skip_after_termination_ = true;
            return;
        }
        let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let mut exception = DirectHandle::<crate::src::objects::objects::Object>::new();
        // Keep track of any previously thrown exception.
        if crate::src::execution::isolate::Isolate::has_exception(i_isolate) {
            exception = direct_handle_Object(crate::src::execution::isolate::Isolate::exception(i_isolate), i_isolate);
        }
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, v8_isolate);
            let _try_catch = rt::guard(try_catch);
            TryCatch::SetVerbose(try_catch, true);
            let currentContext = Isolate::GetCurrentContext(v8_isolate);
            if type_ == promise_hook_type::kInit {
                (*hooks).current_async_id = (*hooks).current_async_id + 1.0;
                let async_id = Integer::New(v8_isolate, rt::f64_to_i32((*hooks).current_async_id));
                rt::check!(
                    !Maybe::<bool>::v8_ToChecked_const_dd023(&Object::HasPrivate(
                        Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate)
                    )),
                    V8_Fatal,
                    c"!promise ->HasPrivate(currentContext, hooks->async_id_symbol.Get(v8_isolate)) .ToChecked()"
                );
                Object::SetPrivate(
                    Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                    currentContext,
                    PersistentBase::<Private>::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    Local::<Value>::new_T_373::<Integer>(async_id),
                );
                if Value::IsPromise(Local::<Value>::op_arrow(&raw const parent)) {
                    let parent_promise = parent.v8_As_const_432_fa655::<Promise>();
                    let parent_async_id = MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
                        Local::<Promise>::op_arrow(&raw const parent_promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ));
                    Object::SetPrivate(
                        Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        parent_async_id,
                    );
                } else {
                    rt::check!(
                        Value::IsUndefined(Local::<Value>::op_arrow(&raw const parent)),
                        V8_Fatal,
                        c"parent->IsUndefined()"
                    );
                    Object::SetPrivate(
                        Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 0)),
                    );
                }
            } else if type_ == promise_hook_type::kBefore {
                let mut ctx = rt::room!(AsyncContext);
                ctx.execution_async_id = Integer::Value(Local::<Integer>::op_arrow(
                    &MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
                        Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ))
                    .v8_As_const_432_fa655::<Integer>(),
                )) as f64;
                ctx.trigger_async_id = Integer::Value(Local::<Integer>::op_arrow(
                    &MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
                        Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase::<Private>::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                    ))
                    .v8_As_const_432_fa655::<Integer>(),
                )) as f64;
                stack_AsyncContext::__Cr_push_T_a53f5::<32>(&raw mut (*hooks).asyncContexts, &raw const ctx);
            } else if type_ == promise_hook_type::kAfter {
                stack_AsyncContext::__Cr_pop_60571::<32>(&raw mut (*hooks).asyncContexts);
            }
            if !StackLimitCheck::new(i_isolate).HasOverflowed() {
                let mut i: usize = 0;
                while i < vector_shared_ptr_AsyncHooksWrap::size(&raw const (*hooks).async_wraps_) {
                    {
                        let mut wrap = shared_ptr::<AsyncHooksWrap, *mut AsyncHooksWrap>::__Cr_new_T_d58d3(
                            *vector_shared_ptr_AsyncHooksWrap::op_index(&raw mut (*hooks).async_wraps_, i),
                        );
                        let _wrap = rt::guard(&raw mut wrap);
                        Self::PromiseHookDispatch(type_, promise, parent, wrap.op_deref(), hooks);
                        if TryCatch::HasCaught(try_catch) {
                            break;
                        }
                    }
                    i = i.wrapping_add(1);
                }
                if TryCatch::HasCaught(try_catch) {
                    Shell::ReportException(v8_isolate, try_catch);
                }
            }
        }
        if !exception.is_null() {
            crate::src::execution::isolate::Isolate::set_exception(
                i_isolate,
                exception.internal_op_deref_const_1a7e3(),
            );
        }
    }

    pub unsafe fn PromiseHookDispatch(
        type_: PromiseHookType,
        promise: Local<Promise>,
        parent: Local<Value>,
        wrap: *const AsyncHooksWrap,
        hooks: *mut Self,
    ) {
        if !AsyncHooksWrap::IsEnabled(wrap) {
            return;
        }
        let v8_isolate = (*hooks).v8_isolate_;
        if Isolate::IsExecutionTerminating(v8_isolate) {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let rcv = Local::<Value>::new_T_373::<Primitive>(Undefined(v8_isolate));
        let context = Isolate::GetCurrentContext(v8_isolate);
        let async_id = MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
            Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
            context,
            PersistentBase::<Private>::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
        ));
        let mut args: [Local<Value>; 1] = [async_id];
        match type_ {
            promise_hook_type::kInit => {
                if !AsyncHooksWrap::init_function(wrap).base.base.IsEmpty() {
                    let mut initArgs: [Local<Value>; 4] = [
                        async_id,
                        Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                            v8_isolate,
                            c"PROMISE".as_ptr() as *const [i8; 8],
                            new_string_type::kNormal,
                        )),
                        MaybeLocal::<Value>::ToLocalChecked(&mut Object::GetPrivate(
                            Local::<Promise>::op_arrow(&raw const promise) as *mut Object,
                            context,
                            PersistentBase::<Private>::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        )),
                        Local::<Value>::new_T_373::<Promise>(promise),
                    ];
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new::<MaybeLocal<Value>>(&mut Function::Call(
                            Local::<Function>::op_arrow(&AsyncHooksWrap::init_function(wrap)),
                            context,
                            rcv,
                            4,
                            &raw mut initArgs as *mut Local<Value>,
                        ))];
                }
            }
            promise_hook_type::kBefore => {
                if !AsyncHooksWrap::before_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new::<MaybeLocal<Value>>(&mut Function::Call(
                            Local::<Function>::op_arrow(&AsyncHooksWrap::before_function(wrap)),
                            context,
                            rcv,
                            1,
                            &raw mut args as *mut Local<Value>,
                        ))];
                }
            }
            promise_hook_type::kAfter => {
                if !AsyncHooksWrap::after_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new::<MaybeLocal<Value>>(&mut Function::Call(
                            Local::<Function>::op_arrow(&AsyncHooksWrap::after_function(wrap)),
                            context,
                            rcv,
                            1,
                            &raw mut args as *mut Local<Value>,
                        ))];
                }
            }
            promise_hook_type::kResolve => {
                if !AsyncHooksWrap::promiseResolve_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new::<MaybeLocal<Value>>(&mut Function::Call(
                            Local::<Function>::op_arrow(&AsyncHooksWrap::promiseResolve_function(wrap)),
                            context,
                            rcv,
                            1,
                            &raw mut args as *mut Local<Value>,
                        ))];
                }
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncContext {
    pub execution_async_id: f64,
    pub trigger_async_id: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooksWrap {
    pub isolate_: *mut Isolate,
    pub init_function_: Persistent<Function>,
    pub before_function_: Persistent<Function>,
    pub after_function_: Persistent<Function>,
    pub promiseResolve_function_: Persistent<Function>,
    pub enabled_: bool,
}

impl AsyncHooksWrap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Persistent::<Function>::dtor(&raw mut (*this).promiseResolve_function_);
        Persistent::<Function>::dtor(&raw mut (*this).after_function_);
        Persistent::<Function>::dtor(&raw mut (*this).before_function_);
        Persistent::<Function>::dtor(&raw mut (*this).init_function_);
    }

    pub const kTypeID: ManagedTypeId = managed_type_id::kD8AsyncHooksWrap;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate_: isolate,
            init_function_: Persistent::<Function>::new(),
            before_function_: Persistent::<Function>::new(),
            after_function_: Persistent::<Function>::new(),
            promiseResolve_function_: Persistent::<Function>::new(),
            enabled_: false,
        }
    }

    #[inline]
    pub unsafe fn IsEnabled(this: *const Self) -> bool { (*this).enabled_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooks {
    pub async_hook_ctor: Persistent<FunctionTemplate>,
    pub async_wraps_: vector_shared_ptr_AsyncHooksWrap,
    pub v8_isolate_: *mut Isolate,
    pub async_hooks_templ: Persistent<ObjectTemplate>,
    pub async_id_symbol: Persistent<Private>,
    pub trigger_id_symbol: Persistent<Private>,
    pub asyncContexts: stack_AsyncContext,
    pub current_async_id: f64,
    /// We might end up in an invalid state after skipping steps due to
    /// terminations.
    pub skip_after_termination_: bool,
}

impl AsyncHooks {
    pub unsafe fn ShellPromiseHook_plain(p0: PromiseHookType, p1: usize, p2: usize) {
        Self::ShellPromiseHook(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }
}
