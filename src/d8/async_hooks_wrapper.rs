// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/async-hooks-wrapper.cc, src/d8/async-hooks-wrapper.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, Local_Data, Local_Function, Local_FunctionTemplate, Local_Integer, Local_Object,
    Local_ObjectTemplate, Local_Promise, Local_Signature, Local_String_, Local_Value, MaybeLocal_Object,
    MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_object::{None_, Object, Private, side_effect_type};
use crate::include::v8_persistent_handle::{
    PersistentBase_Function, PersistentBase_FunctionTemplate, PersistentBase_ObjectTemplate, PersistentBase_Private,
    Persistent_ObjectTemplate,
};
use crate::include::v8_primitive::{Integer, String_, Undefined, new_string_type};
use crate::include::v8_promise::{PromiseHookType, promise_hook_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::common::globals::allocation_type;
use crate::src::d8::copies::include::v8_persistent_handle::{
    Persistent_Function, Persistent_FunctionTemplate, Persistent_Private,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::{
    make_shared_AsyncHooksWrap_Isolate_ptr_ref_0, shared_ptr_AsyncHooksWrap,
};
use crate::src::d8::copies::lib::__vector::vector::vector_shared_ptr_AsyncHooksWrap;
use crate::src::d8::copies::lib::stack::stack_AsyncContext;
use crate::src::d8::copies::src::objects::casting::Cast_ee3b;
use crate::src::d8::copies::src::objects::managed::{CppGCManaged_AsyncHooksWrap, CppGCManaged_AsyncHooksWrap_Ptr};
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::handles::handles::{DirectHandle_Object, direct_handle_Object};

pub unsafe fn UnwrapHook(info: *const FunctionCallbackInfo_Value) -> CppGCManaged_AsyncHooksWrap_Ptr {
    let v8_isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let _scope = rt::scoped(HandleScope::new(v8_isolate));
    let hook = FunctionCallbackInfo_Value::This(info);
    let hooks = PerIsolateData::GetAsyncHooks(PerIsolateData::Get(v8_isolate));
    if !FunctionTemplate::HasInstance(
        Local_FunctionTemplate::op_arrow(&PersistentBase_FunctionTemplate::Get(
            &raw const (*hooks).async_hook_ctor.base,
            v8_isolate,
        )),
        Local_Value::new_Object(hook),
    ) {
        Isolate::ThrowError_53(
            v8_isolate,
            c"Invalid 'this' passed instead of AsyncHooks instance".as_ptr() as *const [i8; 53],
        );
        return CppGCManaged_AsyncHooksWrap_Ptr::new();
    }
    let handle = Utils::OpenDirectHandle_Data_ptr(
        Local_Data::op_deref(&Object::GetInternalField(Local_Object::op_arrow(&raw const hook), 0)),
        false,
    );
    CppGCManaged_AsyncHooksWrap::ptr(
        Cast_ee3b(handle, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
    )
}

pub unsafe fn EnableHook(info: *const FunctionCallbackInfo_Value) {
    let mut wrap = UnwrapHook(info);
    let _wrap = rt::guard(&raw mut wrap);
    if CppGCManaged_AsyncHooksWrap_Ptr::to_bool(&raw const wrap) {
        AsyncHooksWrap::Enable(CppGCManaged_AsyncHooksWrap_Ptr::op_arrow(&raw mut wrap));
    }
}

pub unsafe fn DisableHook(info: *const FunctionCallbackInfo_Value) {
    let mut wrap = UnwrapHook(info);
    let _wrap = rt::guard(&raw mut wrap);
    if CppGCManaged_AsyncHooksWrap_Ptr::to_bool(&raw const wrap) {
        AsyncHooksWrap::Disable(CppGCManaged_AsyncHooksWrap_Ptr::op_arrow(&raw mut wrap));
    }
}

impl AsyncHooks {
    pub unsafe fn ctor(this: *mut Self, v8_isolate: *mut Isolate) {
        (*this).async_hook_ctor = Persistent_FunctionTemplate::new();
        (*this).async_wraps_ = vector_shared_ptr_AsyncHooksWrap::new();
        (*this).v8_isolate_ = v8_isolate;
        (*this).async_hooks_templ = Persistent_ObjectTemplate::new();
        (*this).async_id_symbol = Persistent_Private::new();
        (*this).trigger_id_symbol = Persistent_Private::new();
        (*this).asyncContexts = stack_AsyncContext::new();
        (*this).skip_after_termination_ = false;
        let mut ctx = rt::room!(AsyncContext);
        ctx.execution_async_id = 1.0;
        ctx.trigger_async_id = 0.0;
        stack_AsyncContext::push(&raw mut (*this).asyncContexts, &raw const ctx);
        (*this).current_async_id = 1.0;
        let _handle_scope = rt::scoped(HandleScope::new((*this).v8_isolate_));
        PersistentBase_FunctionTemplate::Reset_FunctionTemplate(
            &raw mut (*this).async_hook_ctor.base,
            (*this).v8_isolate_,
            &FunctionTemplate::New(
                (*this).v8_isolate_,
                None,
                Local_Data::new(),
                Local_Signature::new(),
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
            Local_FunctionTemplate::op_arrow(&PersistentBase_FunctionTemplate::Get(
                &raw const (*this).async_hook_ctor.base,
                (*this).v8_isolate_,
            )),
            String_::NewFromUtf8Literal_10(
                (*this).v8_isolate_,
                c"AsyncHook".as_ptr() as *const [i8; 10],
                new_string_type::kNormal,
            ),
        );
        PersistentBase_ObjectTemplate::Reset_ObjectTemplate(
            &raw mut (*this).async_hooks_templ.base,
            (*this).v8_isolate_,
            &FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &PersistentBase_FunctionTemplate::Get(&raw const (*this).async_hook_ctor.base, (*this).v8_isolate_),
            )),
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&PersistentBase_ObjectTemplate::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )),
            1,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&PersistentBase_ObjectTemplate::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )) as *mut Template,
            (*this).v8_isolate_,
            c"enable".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                (*this).v8_isolate_,
                Some(EnableHook),
                Local_Data::new(),
                Local_Signature::new(),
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
            Local_ObjectTemplate::op_arrow(&PersistentBase_ObjectTemplate::Get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate_,
            )) as *mut Template,
            (*this).v8_isolate_,
            c"disable".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                (*this).v8_isolate_,
                Some(DisableHook),
                Local_Data::new(),
                Local_Signature::new(),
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
        PersistentBase_Private::Reset_Private(
            &raw mut (*this).async_id_symbol.base,
            (*this).v8_isolate_,
            &Private::New((*this).v8_isolate_, Local_String_::new()),
        );
        PersistentBase_Private::Reset_Private(
            &raw mut (*this).trigger_id_symbol.base,
            (*this).v8_isolate_,
            &Private::New((*this).v8_isolate_, Local_String_::new()),
        );
        Isolate::SetPromiseHook((*this).v8_isolate_, Some(Self::ShellPromiseHook_plain));
    }

    pub unsafe fn dtor(this: *mut Self) {
        Isolate::SetPromiseHook((*this).v8_isolate_, None);
        vector_shared_ptr_AsyncHooksWrap::clear(&raw mut (*this).async_wraps_);
        stack_AsyncContext::dtor(&raw mut (*this).asyncContexts);
        Persistent_Private::dtor(&raw mut (*this).trigger_id_symbol);
        Persistent_Private::dtor(&raw mut (*this).async_id_symbol);
        Persistent_ObjectTemplate::dtor(&raw mut (*this).async_hooks_templ);
        vector_shared_ptr_AsyncHooksWrap::dtor(&raw mut (*this).async_wraps_);
        Persistent_FunctionTemplate::dtor(&raw mut (*this).async_hook_ctor);
    }
}

impl AsyncHooksWrap {
    pub unsafe fn Enable(this: *mut Self) { (*this).enabled_ = true; }

    pub unsafe fn Disable(this: *mut Self) { (*this).enabled_ = false; }

    #[inline]
    pub unsafe fn init_function(this: *const Self) -> Local_Function {
        PersistentBase_Function::Get(&raw const (*this).init_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_init_function(this: *mut Self, value: Local_Function) {
        PersistentBase_Function::Reset_Function(
            &raw mut (*this).init_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn before_function(this: *const Self) -> Local_Function {
        PersistentBase_Function::Get(&raw const (*this).before_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_before_function(this: *mut Self, value: Local_Function) {
        PersistentBase_Function::Reset_Function(
            &raw mut (*this).before_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn after_function(this: *const Self) -> Local_Function {
        PersistentBase_Function::Get(&raw const (*this).after_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_after_function(this: *mut Self, value: Local_Function) {
        PersistentBase_Function::Reset_Function(
            &raw mut (*this).after_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn promiseResolve_function(this: *const Self) -> Local_Function {
        PersistentBase_Function::Get(&raw const (*this).promiseResolve_function_.base, (*this).isolate_)
    }

    #[inline]
    pub unsafe fn set_promiseResolve_function(this: *mut Self, value: Local_Function) {
        PersistentBase_Function::Reset_Function(
            &raw mut (*this).promiseResolve_function_.base,
            (*this).isolate_,
            &raw const value,
        );
    }
}

impl AsyncHooks {
    pub unsafe fn GetExecutionAsyncId(this: *const Self) -> f64 {
        (*stack_AsyncContext::top(&raw const (*this).asyncContexts)).execution_async_id
    }

    pub unsafe fn GetTriggerAsyncId(this: *const Self) -> f64 {
        (*stack_AsyncContext::top(&raw const (*this).asyncContexts)).trigger_async_id
    }

    pub unsafe fn CreateHook(this: *mut Self, info: *const FunctionCallbackInfo_Value) -> Local_Object {
        let mut v8_isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, v8_isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        if Isolate::IsExecutionTerminating(v8_isolate) {
            return Local_Object::new();
        }
        let currentContext = Isolate::GetCurrentContext(v8_isolate);
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_39(v8_isolate, c"Invalid arguments passed to createHook".as_ptr() as *const [i8; 39]);
            return Local_Object::new();
        }
        let mut wrap = make_shared_AsyncHooksWrap_Isolate_ptr_ref_0(&raw mut v8_isolate);
        let _wrap = rt::guard(&raw mut wrap);
        let fn_obj: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, v8_isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let init_maybe_func = Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const fn_obj),
            currentContext,
            Local_Value::new_String_(String_::NewFromUtf8Literal_5(
                v8_isolate,
                c"init".as_ptr() as *const [i8; 5],
                new_string_type::kNormal,
            )),
        );
        let mut init_func = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(&raw const init_maybe_func, &raw mut init_func)
            && Value::IsFunction(Local_Value::op_arrow(&raw const init_func))
        {
            AsyncHooksWrap::set_init_function(wrap.op_arrow(), init_func.As_Function());
        } else {
            TryCatch::ReThrow(&raw mut try_catch);
        }
        let before_maybe_func = Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const fn_obj),
            currentContext,
            Local_Value::new_String_(String_::NewFromUtf8Literal_7(
                v8_isolate,
                c"before".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
        );
        let mut before_func = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(&raw const before_maybe_func, &raw mut before_func)
            && Value::IsFunction(Local_Value::op_arrow(&raw const before_func))
        {
            AsyncHooksWrap::set_before_function(wrap.op_arrow(), before_func.As_Function());
        } else {
            TryCatch::ReThrow(&raw mut try_catch);
        }
        let after_maybe_func = Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const fn_obj),
            currentContext,
            Local_Value::new_String_(String_::NewFromUtf8Literal_6(
                v8_isolate,
                c"after".as_ptr() as *const [i8; 6],
                new_string_type::kNormal,
            )),
        );
        let mut after_func = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(&raw const after_maybe_func, &raw mut after_func)
            && Value::IsFunction(Local_Value::op_arrow(&raw const after_func))
        {
            AsyncHooksWrap::set_after_function(wrap.op_arrow(), after_func.As_Function());
        } else {
            TryCatch::ReThrow(&raw mut try_catch);
        }
        let promiseResolve_maybe_func = Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const fn_obj),
            currentContext,
            Local_Value::new_String_(String_::NewFromUtf8Literal_15(
                v8_isolate,
                c"promiseResolve".as_ptr() as *const [i8; 15],
                new_string_type::kNormal,
            )),
        );
        let mut promiseResolve_func = Local_Value::new();
        if MaybeLocal_Value::ToLocal_Value(&raw const promiseResolve_maybe_func, &raw mut promiseResolve_func)
            && Value::IsFunction(Local_Value::op_arrow(&raw const promiseResolve_func))
        {
            AsyncHooksWrap::set_promiseResolve_function(wrap.op_arrow(), promiseResolve_func.As_Function());
        } else {
            TryCatch::ReThrow(&raw mut try_catch);
        }
        let obj = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&PersistentBase_ObjectTemplate::Get(
                &raw const (*this).async_hooks_templ.base,
                v8_isolate,
            )),
            currentContext,
        ));
        let managed = DirectHandle_Object::new_CppGCManaged_AsyncHooksWrap(CppGCManaged_AsyncHooksWrap::Create(
            v8_isolate as *mut crate::src::execution::isolate::Isolate,
            size_of::<AsyncHooksWrap>(),
            shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_1a02a(wrap),
            allocation_type::kYoung,
        ));
        Object::SetInternalField(
            Local_Object::op_arrow(&raw const obj),
            0,
            Local_Data::new_Value(Utils::ToLocal_DirectHandle_Object(managed)),
        );
        vector_shared_ptr_AsyncHooksWrap::push_back(&raw mut (*this).async_wraps_, &raw mut wrap);
        EscapableHandleScope::Escape_Object(&raw mut handle_scope, obj)
    }

    pub unsafe fn ShellPromiseHook(type_: PromiseHookType, promise: Local_Promise, parent: Local_Value) {
        let v8_isolate = Isolate::GetCurrent();
        let hooks = PerIsolateData::GetAsyncHooks(PerIsolateData::Get(v8_isolate));
        if Isolate::IsExecutionTerminating(v8_isolate) || (*hooks).skip_after_termination_ {
            (*hooks).skip_after_termination_ = true;
            return;
        }
        let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let mut exception = DirectHandle_Object::new();
        // Keep track of any previously thrown exception.
        if crate::src::execution::isolate::Isolate::has_exception(i_isolate) {
            exception = direct_handle_Object(crate::src::execution::isolate::Isolate::exception(i_isolate), i_isolate);
        }
        {
            let mut try_catch = rt::room!(TryCatch);
            TryCatch::ctor(&raw mut try_catch, v8_isolate);
            let _try_catch = rt::guard(&raw mut try_catch);
            TryCatch::SetVerbose(&raw mut try_catch, true);
            let currentContext = Isolate::GetCurrentContext(v8_isolate);
            if type_ == promise_hook_type::kInit {
                (*hooks).current_async_id = (*hooks).current_async_id + 1.0;
                let async_id = Integer::New(v8_isolate, rt::f64_to_i32((*hooks).current_async_id));
                rt::check!(
                    !Maybe_bool::ToChecked(&Object::HasPrivate(
                        Local_Promise::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate)
                    )),
                    V8_Fatal,
                    c"!promise ->HasPrivate(currentContext, hooks->async_id_symbol.Get(v8_isolate)) .ToChecked()"
                );
                Object::SetPrivate(
                    Local_Promise::op_arrow(&raw const promise) as *mut Object,
                    currentContext,
                    PersistentBase_Private::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    Local_Value::new_Integer(async_id),
                );
                if Value::IsPromise(Local_Value::op_arrow(&raw const parent)) {
                    let parent_promise: Local_Promise = parent.As_Promise();
                    let parent_async_id = MaybeLocal_Value::ToLocalChecked(&mut Object::GetPrivate(
                        Local_Promise::op_arrow(&raw const parent_promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ));
                    Object::SetPrivate(
                        Local_Promise::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        parent_async_id,
                    );
                } else {
                    rt::check!(
                        Value::IsUndefined(Local_Value::op_arrow(&raw const parent)),
                        V8_Fatal,
                        c"parent->IsUndefined()"
                    );
                    Object::SetPrivate(
                        Local_Promise::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        Local_Value::new_Integer(Integer::New(v8_isolate, 0)),
                    );
                }
            } else if type_ == promise_hook_type::kBefore {
                let mut ctx = rt::room!(AsyncContext);
                ctx.execution_async_id = Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::GetPrivate(
                        Local_Promise::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ))
                    .As_Integer(),
                )) as f64;
                ctx.trigger_async_id = Integer::Value(Local_Integer::op_arrow(
                    &MaybeLocal_Value::ToLocalChecked(&mut Object::GetPrivate(
                        Local_Promise::op_arrow(&raw const promise) as *mut Object,
                        currentContext,
                        PersistentBase_Private::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                    ))
                    .As_Integer(),
                )) as f64;
                stack_AsyncContext::push(&raw mut (*hooks).asyncContexts, &raw const ctx);
            } else if type_ == promise_hook_type::kAfter {
                stack_AsyncContext::pop(&raw mut (*hooks).asyncContexts);
            }
            if !StackLimitCheck::new(i_isolate).HasOverflowed() {
                let mut i: usize = 0;
                while i < vector_shared_ptr_AsyncHooksWrap::size(&raw const (*hooks).async_wraps_) {
                    {
                        let mut wrap = shared_ptr_AsyncHooksWrap::__Cr_new_shared_ptr_AsyncHooksWrap_ref_1a02a(
                            *vector_shared_ptr_AsyncHooksWrap::op_index(&raw mut (*hooks).async_wraps_, i),
                        );
                        let _wrap = rt::guard(&raw mut wrap);
                        Self::PromiseHookDispatch(type_, promise, parent, wrap.op_deref(), hooks);
                        if TryCatch::HasCaught(&raw const try_catch) {
                            break;
                        }
                    }
                    i = i.wrapping_add(1);
                }
                if TryCatch::HasCaught(&raw const try_catch) {
                    Shell::ReportException(v8_isolate, &raw const try_catch);
                }
            }
        }
        if !exception.is_null() {
            crate::src::execution::isolate::Isolate::set_exception(i_isolate, exception.op_deref());
        }
    }

    pub unsafe fn PromiseHookDispatch(
        type_: PromiseHookType,
        promise: Local_Promise,
        parent: Local_Value,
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
        let rcv = Local_Value::new_Primitive(Undefined(v8_isolate));
        let context = Isolate::GetCurrentContext(v8_isolate);
        let async_id = MaybeLocal_Value::ToLocalChecked(&mut Object::GetPrivate(
            Local_Promise::op_arrow(&raw const promise) as *mut Object,
            context,
            PersistentBase_Private::Get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
        ));
        let mut args: [Local_Value; 1] = [async_id];
        match type_ {
            promise_hook_type::kInit => {
                if !AsyncHooksWrap::init_function(wrap).base.base.IsEmpty() {
                    let mut initArgs: [Local_Value; 4] = [
                        async_id,
                        Local_Value::new_String_(String_::NewFromUtf8Literal_8(
                            v8_isolate,
                            c"PROMISE".as_ptr() as *const [i8; 8],
                            new_string_type::kNormal,
                        )),
                        MaybeLocal_Value::ToLocalChecked(&mut Object::GetPrivate(
                            Local_Promise::op_arrow(&raw const promise) as *mut Object,
                            context,
                            PersistentBase_Private::Get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        )),
                        Local_Value::new_Promise(promise),
                    ];
                    let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
                        Local_Function::op_arrow(&AsyncHooksWrap::init_function(wrap)),
                        context,
                        rcv,
                        4,
                        &raw mut initArgs as *mut Local_Value,
                    ))];
                }
            }
            promise_hook_type::kBefore => {
                if !AsyncHooksWrap::before_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
                        Local_Function::op_arrow(&AsyncHooksWrap::before_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local_Value,
                    ))];
                }
            }
            promise_hook_type::kAfter => {
                if !AsyncHooksWrap::after_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
                        Local_Function::op_arrow(&AsyncHooksWrap::after_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local_Value,
                    ))];
                }
            }
            promise_hook_type::kResolve => {
                if !AsyncHooksWrap::promiseResolve_function(wrap).base.base.IsEmpty() {
                    let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Value(&mut Function::Call(
                        Local_Function::op_arrow(&AsyncHooksWrap::promiseResolve_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local_Value,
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
    pub init_function_: Persistent_Function,
    pub before_function_: Persistent_Function,
    pub after_function_: Persistent_Function,
    pub promiseResolve_function_: Persistent_Function,
    pub enabled_: bool,
}

impl AsyncHooksWrap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Persistent_Function::dtor(&raw mut (*this).promiseResolve_function_);
        Persistent_Function::dtor(&raw mut (*this).after_function_);
        Persistent_Function::dtor(&raw mut (*this).before_function_);
        Persistent_Function::dtor(&raw mut (*this).init_function_);
    }

    pub const kTypeID: ManagedTypeId = managed_type_id::kD8AsyncHooksWrap;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate_: isolate,
            init_function_: Persistent_Function::new(),
            before_function_: Persistent_Function::new(),
            after_function_: Persistent_Function::new(),
            promiseResolve_function_: Persistent_Function::new(),
            enabled_: false,
        }
    }

    #[inline]
    pub unsafe fn IsEnabled(this: *const Self) -> bool { (*this).enabled_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooks {
    pub async_hook_ctor: Persistent_FunctionTemplate,
    pub async_wraps_: vector_shared_ptr_AsyncHooksWrap,
    pub v8_isolate_: *mut Isolate,
    pub async_hooks_templ: Persistent_ObjectTemplate,
    pub async_id_symbol: Persistent_Private,
    pub trigger_id_symbol: Persistent_Private,
    pub asyncContexts: stack_AsyncContext,
    pub current_async_id: f64,
    // We might end up in an invalid state after skipping steps due to
    // terminations.
    pub skip_after_termination_: bool,
}

impl AsyncHooks {
    pub unsafe fn ShellPromiseHook_plain(p0: PromiseHookType, p1: usize, p2: usize) {
        Self::ShellPromiseHook(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }
}
