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
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe, NewWithZone};
use crate::include::v8_object::{NONE, Object, Private, SideEffectType};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Integer, NewStringType, String, undefined};
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::deque::deque;
use crate::lib::memory::{make_shared, shared_ptr};
use crate::lib::stack::stack;
use crate::lib::vector::VectorAsyncHooksWrap;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::common::globals::AllocationType;
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::execution::isolate;
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::tagged::TaggedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncContext {
    pub execution_async_id: f64,
    pub trigger_async_id: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooksWrap {
    pub isolate: *mut Isolate,
    pub init_function: Persistent<Function>,
    pub before_function: Persistent<Function>,
    pub after_function: Persistent<Function>,
    pub promise_resolve_function: Persistent<Function>,
    pub enabled: bool,
}

impl AsyncHooksWrap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Persistent::<Function>::destroy(&raw mut (*this).promise_resolve_function);
        Persistent::<Function>::destroy(&raw mut (*this).after_function);
        Persistent::<Function>::destroy(&raw mut (*this).before_function);
        Persistent::<Function>::destroy(&raw mut (*this).init_function);
    }
}

rt::forward!(AsyncHooksWrap as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl AsyncHooksWrap {
    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8AsyncHooksWrap;

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate,
            init_function: Persistent::<Function>::new(),
            before_function: Persistent::<Function>::new(),
            after_function: Persistent::<Function>::new(),
            promise_resolve_function: Persistent::<Function>::new(),
            enabled: false,
        }
    }

    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { (*this).enabled }
}

rt::forward!(AsyncHooksWrap as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooks {
    pub async_hook_ctor: Persistent<FunctionTemplate>,
    pub async_wraps: VectorAsyncHooksWrap,
    pub v8_isolate: *mut Isolate,
    pub async_hooks_templ: Persistent<ObjectTemplate>,
    pub async_id_symbol: Persistent<Private>,
    pub trigger_id_symbol: Persistent<Private>,
    pub async_contexts: stack<AsyncContext, deque<AsyncContext>>,
    pub current_async_id: f64,
    /// We might end up in an invalid state after skipping steps due to
    /// terminations.
    pub skip_after_termination: bool,
}

impl AsyncHooks {
    pub unsafe fn shell_promise_hook_plain(p0: i32, p1: usize, p2: usize) {
        Self::shell_promise_hook(PromiseHookType::from_raw(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }
}

pub unsafe fn unwrap_hook(info: *const FunctionCallbackInfo<Value>) -> CppGCManagedPtr<AsyncHooksWrap> {
    let v8_isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _scope = rt::scoped(HandleScope::new(v8_isolate));
    let hook = FunctionCallbackInfo::<Value>::this_(info);
    let hooks = PerIsolateData::get_async_hooks(PerIsolateData::get(v8_isolate));
    if !FunctionTemplate::has_instance(
        Local::<FunctionTemplate>::arrow(&PersistentBase::<FunctionTemplate>::get(
            &raw const (*hooks).async_hook_ctor.base,
            v8_isolate,
        )),
        Local::<Value>::from_local_object(hook),
    ) {
        Isolate::throw_error::<53, 53>(
            v8_isolate,
            rt::literal(b"Invalid 'this' passed instead of AsyncHooks instance\0"),
        );
        return CppGCManagedPtr::new();
    }
    let handle = Utils::open_direct_handle_data(Local::<Data>::deref(&Object::get_internal_field(
        Local::<Object>::arrow(&raw const hook),
        0,
    )));
    CppGCManaged::<AsyncHooksWrap>::ptr::<{ TypeIdForManaged::<AsyncHooksWrap>::VALUE as u32 }>(
        cast::<
            DirectHandle<objects::Object>,
            DirectHandle<CppGCManaged<AsyncHooksWrap>>,
            CppGCManaged<AsyncHooksWrap>,
            objects::Object,
        >(handle)
        .arrow()
        .arrow()
        .arrow(),
    )
}

pub unsafe fn enable_hook(info: *const FunctionCallbackInfo<Value>) {
    rt::scoped!(CppGCManagedPtr<AsyncHooksWrap>, wrap = unwrap_hook(info));
    if CppGCManagedPtr::<AsyncHooksWrap>::to_bool(&raw const wrap) {
        AsyncHooksWrap::enable(CppGCManagedPtr::<AsyncHooksWrap>::arrow_mut(&raw mut wrap));
    }
}

pub unsafe fn disable_hook(info: *const FunctionCallbackInfo<Value>) {
    rt::scoped!(CppGCManagedPtr<AsyncHooksWrap>, wrap = unwrap_hook(info));
    if CppGCManagedPtr::<AsyncHooksWrap>::to_bool(&raw const wrap) {
        AsyncHooksWrap::disable(CppGCManagedPtr::<AsyncHooksWrap>::arrow_mut(&raw mut wrap));
    }
}

impl AsyncHooks {
    pub unsafe fn construct(this: *mut Self, v8_isolate: *mut Isolate) {
        (*this).async_hook_ctor = Persistent::<FunctionTemplate>::new();
        (*this).async_wraps = VectorAsyncHooksWrap::new();
        (*this).v8_isolate = v8_isolate;
        (*this).async_hooks_templ = Persistent::<ObjectTemplate>::new();
        (*this).async_id_symbol = Persistent::<Private>::new();
        (*this).trigger_id_symbol = Persistent::<Private>::new();
        (*this).async_contexts = stack::<AsyncContext, deque<AsyncContext>>::new();
        (*this).skip_after_termination = false;
        let mut ctx = rt::room!(AsyncContext);
        ctx.execution_async_id = 1.0;
        ctx.trigger_async_id = 0.0;
        stack::<AsyncContext, deque<AsyncContext>>::push_copy::<32>(&raw mut (*this).async_contexts, &raw const ctx);
        (*this).current_async_id = 1.0;
        let _handle_scope = rt::scoped(HandleScope::new((*this).v8_isolate));
        PersistentBase::<FunctionTemplate>::reset_with_isolate(
            &raw mut (*this).async_hook_ctor.base,
            (*this).v8_isolate,
            &FunctionTemplate::make(
                (*this).v8_isolate,
                None,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&PersistentBase::<FunctionTemplate>::get(
                &raw const (*this).async_hook_ctor.base,
                (*this).v8_isolate,
            )),
            String::new_from_utf8_literal_with_type::<10, 10>(
                (*this).v8_isolate,
                rt::literal(b"AsyncHook\0"),
                NewStringType::Normal,
            ),
        );
        PersistentBase::<ObjectTemplate>::reset_with_isolate(
            &raw mut (*this).async_hooks_templ.base,
            (*this).v8_isolate,
            &FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &PersistentBase::<FunctionTemplate>::get(&raw const (*this).async_hook_ctor.base, (*this).v8_isolate),
            )),
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&PersistentBase::<ObjectTemplate>::get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate,
            )),
            1,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&PersistentBase::<ObjectTemplate>::get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate,
            )) as *mut Template,
            (*this).v8_isolate,
            c"enable".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                (*this).v8_isolate,
                Some(enable_hook),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&PersistentBase::<ObjectTemplate>::get(
                &raw const (*this).async_hooks_templ.base,
                (*this).v8_isolate,
            )) as *mut Template,
            (*this).v8_isolate,
            c"disable".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                (*this).v8_isolate,
                Some(disable_hook),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        PersistentBase::<Private>::reset_with_isolate(
            &raw mut (*this).async_id_symbol.base,
            (*this).v8_isolate,
            &Private::make((*this).v8_isolate, Local::<String>::new()),
        );
        PersistentBase::<Private>::reset_with_isolate(
            &raw mut (*this).trigger_id_symbol.base,
            (*this).v8_isolate,
            &Private::make((*this).v8_isolate, Local::<String>::new()),
        );
        Isolate::set_promise_hook((*this).v8_isolate, Some(Self::shell_promise_hook_plain));
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_promise_hook((*this).v8_isolate, None);
        VectorAsyncHooksWrap::clear_2(&raw mut (*this).async_wraps);
        stack::<AsyncContext, deque<AsyncContext>>::destroy::<32, 32>(&raw mut (*this).async_contexts);
        Persistent::<Private>::destroy(&raw mut (*this).trigger_id_symbol);
        Persistent::<Private>::destroy(&raw mut (*this).async_id_symbol);
        Persistent::<ObjectTemplate>::destroy(&raw mut (*this).async_hooks_templ);
        VectorAsyncHooksWrap::destroy_2(&raw mut (*this).async_wraps);
        Persistent::<FunctionTemplate>::destroy(&raw mut (*this).async_hook_ctor);
    }
}

impl AsyncHooksWrap {
    pub unsafe fn enable(this: *mut Self) { (*this).enabled = true; }

    pub unsafe fn disable(this: *mut Self) { (*this).enabled = false; }

    #[inline]
    pub unsafe fn init_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::get(&raw const (*this).init_function.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn set_init_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::reset_with_isolate(
            &raw mut (*this).init_function.base,
            (*this).isolate,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn before_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::get(&raw const (*this).before_function.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn set_before_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::reset_with_isolate(
            &raw mut (*this).before_function.base,
            (*this).isolate,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn after_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::get(&raw const (*this).after_function.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn set_after_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::reset_with_isolate(
            &raw mut (*this).after_function.base,
            (*this).isolate,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn promise_resolve_function(this: *const Self) -> Local<Function> {
        PersistentBase::<Function>::get(&raw const (*this).promise_resolve_function.base, (*this).isolate)
    }

    #[inline]
    pub unsafe fn set_promise_resolve_function(this: *mut Self, value: Local<Function>) {
        PersistentBase::<Function>::reset_with_isolate(
            &raw mut (*this).promise_resolve_function.base,
            (*this).isolate,
            &raw const value,
        );
    }
}

impl AsyncHooks {
    pub unsafe fn get_execution_async_id(this: *const Self) -> f64 {
        (*stack::<AsyncContext, deque<AsyncContext>>::top(&raw const (*this).async_contexts)).execution_async_id
    }

    pub unsafe fn get_trigger_async_id(this: *const Self) -> f64 {
        (*stack::<AsyncContext, deque<AsyncContext>>::top(&raw const (*this).async_contexts)).trigger_async_id
    }

    pub unsafe fn create_hook(this: *mut Self, info: *const FunctionCallbackInfo<Value>) -> Local<Object> {
        let v8_isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        rt::object!(handle_scope = EscapableHandleScope::construct(v8_isolate));
        if Isolate::is_execution_terminating(v8_isolate) {
            return Local::new();
        }
        let current_context = Isolate::get_current_context(v8_isolate);
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<39, 39>(v8_isolate, rt::literal(b"Invalid arguments passed to createHook\0"));
            return Local::new();
        }
        rt::scoped!(
            shared_ptr<AsyncHooksWrap>,
            wrap = make_shared::<*mut Isolate, AsyncHooksWrap, *mut *mut Isolate>(v8_isolate)
        );
        let fn_obj = FunctionCallbackInfo::<Value>::index(info, 0).as_();
        rt::object!(try_catch = TryCatch::construct(v8_isolate));
        let init_maybe_func = Object::get(
            Local::<Object>::arrow(&raw const fn_obj),
            current_context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                v8_isolate,
                rt::literal(b"init\0"),
                NewStringType::Normal,
            )),
        );
        let mut init_func = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(&raw const init_maybe_func, &raw mut init_func)
            && Value::is_function(Local::<Value>::arrow(&raw const init_func))
        {
            AsyncHooksWrap::set_init_function(wrap.arrow(), init_func.as_function());
        } else {
            TryCatch::re_throw(try_catch);
        }
        let before_maybe_func = Object::get(
            Local::<Object>::arrow(&raw const fn_obj),
            current_context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                v8_isolate,
                rt::literal(b"before\0"),
                NewStringType::Normal,
            )),
        );
        let mut before_func = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(&raw const before_maybe_func, &raw mut before_func)
            && Value::is_function(Local::<Value>::arrow(&raw const before_func))
        {
            AsyncHooksWrap::set_before_function(wrap.arrow(), before_func.as_function());
        } else {
            TryCatch::re_throw(try_catch);
        }
        let after_maybe_func = Object::get(
            Local::<Object>::arrow(&raw const fn_obj),
            current_context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                v8_isolate,
                rt::literal(b"after\0"),
                NewStringType::Normal,
            )),
        );
        let mut after_func = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(&raw const after_maybe_func, &raw mut after_func)
            && Value::is_function(Local::<Value>::arrow(&raw const after_func))
        {
            AsyncHooksWrap::set_after_function(wrap.arrow(), after_func.as_function());
        } else {
            TryCatch::re_throw(try_catch);
        }
        let promise_resolve_maybe_func = Object::get(
            Local::<Object>::arrow(&raw const fn_obj),
            current_context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<15, 15>(
                v8_isolate,
                rt::literal(b"promiseResolve\0"),
                NewStringType::Normal,
            )),
        );
        let mut promise_resolve_func = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(&raw const promise_resolve_maybe_func, &raw mut promise_resolve_func)
            && Value::is_function(Local::<Value>::arrow(&raw const promise_resolve_func))
        {
            AsyncHooksWrap::set_promise_resolve_function(wrap.arrow(), promise_resolve_func.as_function());
        } else {
            TryCatch::re_throw(try_catch);
        }
        let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&PersistentBase::<ObjectTemplate>::get(
                &raw const (*this).async_hooks_templ.base,
                v8_isolate,
            )),
            current_context,
        ));
        let managed =
            DirectHandle::<objects::Object>::from_handle_async_hooks_wrap(CppGCManaged::<AsyncHooksWrap>::create(
                v8_isolate as *mut isolate::Isolate,
                size_of::<AsyncHooksWrap>(),
                <shared_ptr<AsyncHooksWrap>>::new_copy(wrap),
                AllocationType::Young,
            ));
        Object::set_internal_field(
            Local::<Object>::arrow(&raw const obj),
            0,
            Local::<Data>::from_local_value(Utils::to_local_object(managed)),
        );
        VectorAsyncHooksWrap::push_back(&raw mut (*this).async_wraps, &raw mut wrap);
        EscapableHandleScope::escape::<Object>(handle_scope, obj)
    }

    pub unsafe fn shell_promise_hook(type_: PromiseHookType, promise: Local<Promise>, parent: Local<Value>) {
        let v8_isolate = Isolate::get_current();
        let hooks = PerIsolateData::get_async_hooks(PerIsolateData::get(v8_isolate));
        if Isolate::is_execution_terminating(v8_isolate) || (*hooks).skip_after_termination {
            (*hooks).skip_after_termination = true;
            return;
        }
        let i_isolate = v8_isolate as *mut isolate::Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let mut exception = DirectHandle::<objects::Object>::new();
        // Keep track of any previously thrown exception.
        if isolate::Isolate::has_exception(i_isolate) {
            exception = direct_handle_tagged::<TaggedObject, objects::Object>(
                isolate::Isolate::exception(i_isolate),
                i_isolate,
            );
        }
        {
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            TryCatch::set_verbose(try_catch, true);
            let current_context = Isolate::get_current_context(v8_isolate);
            if matches!(type_, PromiseHookType::Init) {
                (*hooks).current_async_id += 1.0;
                let async_id = Integer::make(v8_isolate, rt::f64_to_i32((*hooks).current_async_id));
                check!(
                    !Maybe::<bool>::to_checked(&Object::has_private(
                        Local::<Promise>::arrow(&raw const promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).async_id_symbol.base, v8_isolate)
                    )),
                    c"!promise ->HasPrivate(currentContext, hooks->async_id_symbol.Get(v8_isolate)) .ToChecked()"
                );
                Object::set_private(
                    Local::<Promise>::arrow(&raw const promise) as *mut Object,
                    current_context,
                    PersistentBase::<Private>::get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    Local::<Value>::from_local_integer(async_id),
                );
                if Value::is_promise(Local::<Value>::arrow(&raw const parent)) {
                    let parent_promise = parent.as_promise();
                    let parent_async_id = MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
                        Local::<Promise>::arrow(&raw const parent_promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ));
                    Object::set_private(
                        Local::<Promise>::arrow(&raw const promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        parent_async_id,
                    );
                } else {
                    check!(Value::is_undefined(Local::<Value>::arrow(&raw const parent)), c"parent->IsUndefined()");
                    Object::set_private(
                        Local::<Promise>::arrow(&raw const promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 0)),
                    );
                }
            } else if matches!(type_, PromiseHookType::Before) {
                let mut ctx = rt::room!(AsyncContext);
                ctx.execution_async_id = Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
                        Local::<Promise>::arrow(&raw const promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
                    ))
                    .as_integer(),
                )) as f64;
                ctx.trigger_async_id = Integer::value(Local::<Integer>::arrow(
                    &MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
                        Local::<Promise>::arrow(&raw const promise) as *mut Object,
                        current_context,
                        PersistentBase::<Private>::get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                    ))
                    .as_integer(),
                )) as f64;
                stack::<AsyncContext, deque<AsyncContext>>::push_copy::<32>(
                    &raw mut (*hooks).async_contexts,
                    &raw const ctx,
                );
            } else if matches!(type_, PromiseHookType::After) {
                stack::<AsyncContext, deque<AsyncContext>>::pop::<32>(&raw mut (*hooks).async_contexts);
            }
            if !StackLimitCheck::new(i_isolate).has_overflowed() {
                let mut i: usize = 0;
                while i < VectorAsyncHooksWrap::size(&raw const (*hooks).async_wraps) {
                    {
                        rt::scoped!(
                            shared_ptr<AsyncHooksWrap>,
                            wrap = <shared_ptr<AsyncHooksWrap>>::new_copy(*VectorAsyncHooksWrap::index_mut(
                                &raw mut (*hooks).async_wraps,
                                i
                            ))
                        );
                        Self::promise_hook_dispatch(type_, promise, parent, wrap.deref(), hooks);
                        if TryCatch::has_caught(try_catch) {
                            break;
                        }
                    }
                    i += 1;
                }
                if TryCatch::has_caught(try_catch) {
                    Shell::report_exception(v8_isolate, try_catch);
                }
            }
        }
        if !exception.is_null() {
            isolate::Isolate::set_exception(i_isolate, exception.deref_object());
        }
    }

    pub unsafe fn promise_hook_dispatch(
        type_: PromiseHookType,
        promise: Local<Promise>,
        parent: Local<Value>,
        wrap: *const AsyncHooksWrap,
        hooks: *mut Self,
    ) {
        if !AsyncHooksWrap::is_enabled(wrap) {
            return;
        }
        let v8_isolate = (*hooks).v8_isolate;
        if Isolate::is_execution_terminating(v8_isolate) {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let rcv = Local::<Value>::from_local_primitive(undefined(v8_isolate));
        let context = Isolate::get_current_context(v8_isolate);
        let async_id = MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
            Local::<Promise>::arrow(&raw const promise) as *mut Object,
            context,
            PersistentBase::<Private>::get(&raw const (*hooks).async_id_symbol.base, v8_isolate),
        ));
        let mut args: [Local<Value>; 1] = [async_id];
        match type_ {
            PromiseHookType::Init => {
                if !AsyncHooksWrap::init_function(wrap).base.base.is_empty() {
                    let mut init_args: [Local<Value>; 4] = [
                        async_id,
                        Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                            v8_isolate,
                            rt::literal(b"PROMISE\0"),
                            NewStringType::Normal,
                        )),
                        MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
                            Local::<Promise>::arrow(&raw const promise) as *mut Object,
                            context,
                            PersistentBase::<Private>::get(&raw const (*hooks).trigger_id_symbol.base, v8_isolate),
                        )),
                        Local::<Value>::from_local_promise(promise),
                    ];
                    use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
                        Local::<Function>::arrow(&AsyncHooksWrap::init_function(wrap)),
                        context,
                        rcv,
                        4,
                        &raw mut init_args as *mut Local<Value>
                    )));
                }
            }
            PromiseHookType::Before => {
                if !AsyncHooksWrap::before_function(wrap).base.base.is_empty() {
                    use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
                        Local::<Function>::arrow(&AsyncHooksWrap::before_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local<Value>
                    )));
                }
            }
            PromiseHookType::After => {
                if !AsyncHooksWrap::after_function(wrap).base.base.is_empty() {
                    use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
                        Local::<Function>::arrow(&AsyncHooksWrap::after_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local<Value>
                    )));
                }
            }
            PromiseHookType::Resolve => {
                if !AsyncHooksWrap::promise_resolve_function(wrap).base.base.is_empty() {
                    use_2!(Use::new::<MaybeLocal<Value>>(&mut Function::call(
                        Local::<Function>::arrow(&AsyncHooksWrap::promise_resolve_function(wrap)),
                        context,
                        rcv,
                        1,
                        &raw mut args as *mut Local<Value>
                    )));
                }
            }
        }
    }
}
