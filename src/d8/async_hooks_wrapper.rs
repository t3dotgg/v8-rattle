// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/async-hooks-wrapper.cc, src/d8/async-hooks-wrapper.h

use crate::include::v8_object;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::{NONE, Private, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Integer, NewStringType, String, undefined};
use crate::include::v8_promise::{Promise, PromiseHookType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::deque::deque;
use crate::lib::memory::{make_shared_with_arg, shared_ptr};
use crate::lib::stack::stack;
use crate::lib::vector::VectorAsyncHooksWrap;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::common::globals::AllocationType;
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::execution::isolate;
use crate::src::execution::isolate::StackLimitCheck;
use crate::src::handles::handles::{DirectHandle, DirectHandleAsyncHooksWrap, Handle, direct_handle_tagged};
use crate::src::objects::casting::cast;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncContext {
    pub execution_async_id: f64,
    pub trigger_async_id: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooksWrap {
    pub isolate: Ptr<Isolate>,
    pub init_function: Persistent<Function>,
    pub before_function: Persistent<Function>,
    pub after_function: Persistent<Function>,
    pub promise_resolve_function: Persistent<Function>,
    pub enabled: bool,
}

impl AsyncHooksWrap {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.promise_resolve_function.destroy();
        self.after_function.destroy();
        self.before_function.destroy();
        self.init_function.destroy();
    }

    pub const TYPE_ID: ManagedTypeId = ManagedTypeId::D8AsyncHooksWrap;

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        Self {
            isolate,
            init_function: Persistent::new(),
            before_function: Persistent::new(),
            after_function: Persistent::new(),
            promise_resolve_function: Persistent::new(),
            enabled: false,
        }
    }

    #[inline]
    pub unsafe fn is_enabled(&self) -> bool { self.enabled }
}

rt::forward!(AsyncHooksWrap as NewWithZone<Ptr<Isolate>, false, (), (), (), false>: new(isolate: Ptr<Isolate>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncHooks {
    pub async_hook_ctor: Persistent<FunctionTemplate>,
    pub async_wraps: VectorAsyncHooksWrap,
    pub v8_isolate: Ptr<Isolate>,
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

pub unsafe fn unwrap_hook(info: Ptr<FunctionCallbackInfo<Value>>) -> CppGCManagedPtr<AsyncHooksWrap> {
    rt::dcheck!(validate_callback_info_value(info));
    let v8_isolate = info.get_isolate();
    let _scope = rt::scoped(HandleScope::new(v8_isolate));
    let hook = info.this_();
    let hooks = PerIsolateData::get(v8_isolate).get_async_hooks();
    if !hooks.async_hook_ctor.get(v8_isolate).has_instance(Local::from_local_object(hook)) {
        v8_isolate
            .throw_error::<53, 53>(Ptr::new(rt::literal(b"Invalid 'this' passed instead of AsyncHooks instance\0")));
        return CppGCManagedPtr::new();
    }
    let handle = Utils::open_direct_handle_data(hook.get_internal_field(0).deref());
    cast::<CppGCManaged<AsyncHooksWrap>, Object, _, DirectHandleAsyncHooksWrap>(handle)
        .arrow()
        .arrow()
        .arrow()
        .ptr::<{ TypeIdForManaged::<AsyncHooksWrap>::VALUE as u32 }>()
}

pub unsafe fn enable_hook(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    rt::scoped!(CppGCManagedPtr<AsyncHooksWrap>, wrap = unwrap_hook(info));
    if wrap.to_bool() {
        wrap.arrow_mut().enable();
    }
}

pub unsafe fn enable_hook_plain(p0: *const FunctionCallbackInfo<Value>) { enable_hook(Ptr::new(p0)) }

pub unsafe fn disable_hook(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    rt::scoped!(CppGCManagedPtr<AsyncHooksWrap>, wrap = unwrap_hook(info));
    if wrap.to_bool() {
        wrap.arrow_mut().disable();
    }
}

pub unsafe fn disable_hook_plain(p0: *const FunctionCallbackInfo<Value>) { disable_hook(Ptr::new(p0)) }

impl AsyncHooks {
    pub unsafe fn construct(&self, v8_isolate: Ptr<Isolate>) {
        self.m().async_hook_ctor = Persistent::<FunctionTemplate>::new();
        self.m().async_wraps = VectorAsyncHooksWrap::new();
        self.m().v8_isolate = v8_isolate;
        self.m().async_hooks_templ = Persistent::<ObjectTemplate>::new();
        self.m().async_id_symbol = Persistent::<Private>::new();
        self.m().trigger_id_symbol = Persistent::<Private>::new();
        self.m().async_contexts = stack::<AsyncContext, deque<AsyncContext>>::new();
        self.m().skip_after_termination = false;
        let mut ctx = rt::room!(AsyncContext);
        ctx.execution_async_id = 1.0;
        ctx.trigger_async_id = 0.0;
        self.async_contexts.push_copy::<32>(ctx.p());
        self.m().current_async_id = 1.0;
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate));
        self.async_hook_ctor.reset_with_isolate(
            self.v8_isolate,
            Ptr::to(&mut FunctionTemplate::make(
                self.v8_isolate,
                None,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
        );
        self.async_hook_ctor.get(self.v8_isolate).set_class_name(String::new_from_utf8_literal_with_type::<10, 10>(
            self.v8_isolate,
            Ptr::new(rt::literal(b"AsyncHook\0")),
            NewStringType::Normal,
        ));
        self.async_hooks_templ.reset_with_isolate(
            self.v8_isolate,
            Ptr::to(&mut self.async_hook_ctor.get(self.v8_isolate).instance_template()),
        );
        self.async_hooks_templ.get(self.v8_isolate).set_internal_field_count(1);
        self.async_hooks_templ.get(self.v8_isolate).set_isolate(
            self.v8_isolate,
            c"enable".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.v8_isolate,
                Some(enable_hook_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        self.async_hooks_templ.get(self.v8_isolate).set_isolate(
            self.v8_isolate,
            c"disable".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.v8_isolate,
                Some(disable_hook_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        self.async_id_symbol
            .reset_with_isolate(self.v8_isolate, Ptr::to(&mut Private::make(self.v8_isolate, Local::new())));
        self.trigger_id_symbol
            .reset_with_isolate(self.v8_isolate, Ptr::to(&mut Private::make(self.v8_isolate, Local::new())));
        self.v8_isolate.set_promise_hook(Some(Self::shell_promise_hook_plain));
    }

    pub unsafe fn destroy(&self) {
        self.v8_isolate.set_promise_hook(None);
        self.async_wraps.clear_2();
        self.async_contexts.destroy::<32, 32>();
        self.trigger_id_symbol.destroy();
        self.async_id_symbol.destroy();
        self.async_hooks_templ.destroy();
        self.async_wraps.destroy_2();
        self.async_hook_ctor.destroy();
    }
}

impl AsyncHooksWrap {
    pub unsafe fn enable(&self) { self.m().enabled = true; }

    pub unsafe fn disable(&self) { self.m().enabled = false; }

    #[inline]
    pub unsafe fn init_function(&self) -> Local<Function> { self.init_function.get(self.isolate) }

    #[inline]
    pub unsafe fn set_init_function(&self, value: Local<Function>) {
        self.init_function.reset_with_isolate(self.isolate, value.p());
    }

    #[inline]
    pub unsafe fn before_function(&self) -> Local<Function> { self.before_function.get(self.isolate) }

    #[inline]
    pub unsafe fn set_before_function(&self, value: Local<Function>) {
        self.before_function.reset_with_isolate(self.isolate, value.p());
    }

    #[inline]
    pub unsafe fn after_function(&self) -> Local<Function> { self.after_function.get(self.isolate) }

    #[inline]
    pub unsafe fn set_after_function(&self, value: Local<Function>) {
        self.after_function.reset_with_isolate(self.isolate, value.p());
    }

    #[inline]
    pub unsafe fn promise_resolve_function(&self) -> Local<Function> { self.promise_resolve_function.get(self.isolate) }

    #[inline]
    pub unsafe fn set_promise_resolve_function(&self, value: Local<Function>) {
        self.promise_resolve_function.reset_with_isolate(self.isolate, value.p());
    }
}

impl AsyncHooks {
    pub unsafe fn get_execution_async_id(&self) -> f64 { self.async_contexts.top().execution_async_id }

    pub unsafe fn get_trigger_async_id(&self) -> f64 { self.async_contexts.top().trigger_async_id }

    pub unsafe fn create_hook(&self, info: Ptr<FunctionCallbackInfo<Value>>) -> Local<v8_object::Object> {
        rt::dcheck!(validate_callback_info_value(info));
        let v8_isolate = info.get_isolate();
        rt::object!(handle_scope = EscapableHandleScope::construct(v8_isolate));
        if v8_isolate.is_execution_terminating() {
            return Local::new();
        }
        let current_context = v8_isolate.get_current_context();
        if info.length() != 1 || !info.index(0).is_object() {
            v8_isolate.throw_error::<39, 39>(Ptr::new(rt::literal(b"Invalid arguments passed to createHook\0")));
            return Local::new();
        }
        rt::scoped!(shared_ptr<AsyncHooksWrap>, wrap = make_shared_with_arg::<AsyncHooksWrap, _, _>(v8_isolate));
        let fn_obj = info.index(0).as_();
        rt::object!(try_catch = TryCatch::construct(v8_isolate));
        let init_maybe_func = fn_obj.get(
            current_context,
            Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                v8_isolate,
                Ptr::new(rt::literal(b"init\0")),
                NewStringType::Normal,
            )),
        );
        let mut init_func = Local::<Value>::new();
        if init_maybe_func.to_local(init_func.p()) && init_func.is_function() {
            wrap.set_init_function(init_func.as_function());
        } else {
            try_catch.re_throw();
        }
        let before_maybe_func = fn_obj.get(
            current_context,
            Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                v8_isolate,
                Ptr::new(rt::literal(b"before\0")),
                NewStringType::Normal,
            )),
        );
        let mut before_func = Local::<Value>::new();
        if before_maybe_func.to_local(before_func.p()) && before_func.is_function() {
            wrap.set_before_function(before_func.as_function());
        } else {
            try_catch.re_throw();
        }
        let after_maybe_func = fn_obj.get(
            current_context,
            Local::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                v8_isolate,
                Ptr::new(rt::literal(b"after\0")),
                NewStringType::Normal,
            )),
        );
        let mut after_func = Local::<Value>::new();
        if after_maybe_func.to_local(after_func.p()) && after_func.is_function() {
            wrap.set_after_function(after_func.as_function());
        } else {
            try_catch.re_throw();
        }
        let promise_resolve_maybe_func = fn_obj.get(
            current_context,
            Local::from_local(String::new_from_utf8_literal_with_type::<15, 15>(
                v8_isolate,
                Ptr::new(rt::literal(b"promiseResolve\0")),
                NewStringType::Normal,
            )),
        );
        let mut promise_resolve_func = Local::<Value>::new();
        if promise_resolve_maybe_func.to_local(promise_resolve_func.p()) && promise_resolve_func.is_function() {
            wrap.set_promise_resolve_function(promise_resolve_func.as_function());
        } else {
            try_catch.re_throw();
        }
        let obj = Ptr::to(&mut self.async_hooks_templ.get(v8_isolate).new_instance(current_context)).to_local_checked();
        let managed = DirectHandle::<Object, Handle<Object>>::from_handle_async_hooks_wrap(CppGCManaged::<
            AsyncHooksWrap,
        >::create(
            v8_isolate.cast(),
            size_of::<AsyncHooksWrap>(),
            shared_ptr::new_copy(wrap),
            AllocationType::Young,
        ));
        obj.set_internal_field(0, Local::<Data>::from_local_value(Utils::to_local_object(managed)));
        self.async_wraps.push_back(wrap.p());
        handle_scope.escape(obj)
    }

    pub unsafe fn shell_promise_hook(type_: PromiseHookType, promise: Local<Promise>, parent: Local<Value>) {
        let v8_isolate = Isolate::get_current();
        let hooks = PerIsolateData::get(v8_isolate).get_async_hooks();
        if v8_isolate.is_execution_terminating() || hooks.skip_after_termination {
            hooks.m().skip_after_termination = true;
            return;
        }
        let i_isolate = v8_isolate.cast::<isolate::Isolate>();
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let mut exception = DirectHandle::<Object, Handle<Object>>::new();
        // Keep track of any previously thrown exception.
        if i_isolate.has_exception() {
            exception = direct_handle_tagged::<Object, _, Handle<Object>>(i_isolate.exception(), i_isolate);
        }
        {
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            try_catch.set_verbose(true);
            let current_context = v8_isolate.get_current_context();
            rt::dcheck!(!current_context.base.base.is_empty());
            if matches!(type_, PromiseHookType::Init) {
                hooks.m().current_async_id += 1.0;
                let async_id = Integer::make(v8_isolate, rt::f64_to_i32(hooks.current_async_id));
                check!(
                    !promise.has_private(current_context, hooks.async_id_symbol.get(v8_isolate)).to_checked(),
                    c"!promise ->HasPrivate(currentContext, hooks->async_id_symbol.Get(v8_isolate)) .ToChecked()"
                );
                promise.set_private(
                    current_context,
                    hooks.async_id_symbol.get(v8_isolate),
                    Local::from_local_integer(async_id),
                );
                if parent.is_promise() {
                    let parent_promise = parent.as_promise();
                    let parent_async_id = Ptr::to(
                        &mut parent_promise.get_private(current_context, hooks.async_id_symbol.get(v8_isolate)),
                    )
                    .to_local_checked();
                    promise.set_private(current_context, hooks.trigger_id_symbol.get(v8_isolate), parent_async_id);
                } else {
                    check!(parent.is_undefined(), c"parent->IsUndefined()");
                    promise.set_private(
                        current_context,
                        hooks.trigger_id_symbol.get(v8_isolate),
                        Local::from_local_integer(Integer::make(v8_isolate, 0)),
                    );
                }
            } else if matches!(type_, PromiseHookType::Before) {
                let mut ctx = rt::room!(AsyncContext);
                ctx.execution_async_id =
                    Ptr::to(&mut promise.get_private(current_context, hooks.async_id_symbol.get(v8_isolate)))
                        .to_local_checked()
                        .as_integer()
                        .value() as f64;
                ctx.trigger_async_id =
                    Ptr::to(&mut promise.get_private(current_context, hooks.trigger_id_symbol.get(v8_isolate)))
                        .to_local_checked()
                        .as_integer()
                        .value() as f64;
                hooks.async_contexts.push_copy::<32>(ctx.p());
            } else if matches!(type_, PromiseHookType::After) {
                hooks.async_contexts.pop::<32>();
            }
            if !StackLimitCheck::new(i_isolate).has_overflowed() {
                let mut i: usize = 0;
                while i < hooks.async_wraps.size() {
                    {
                        rt::scoped!(
                            shared_ptr<AsyncHooksWrap>,
                            wrap = shared_ptr::new_copy(*hooks.async_wraps.index_mut(i))
                        );
                        Self::promise_hook_dispatch(type_, promise, parent, wrap.deref(), hooks);
                        if try_catch.has_caught() {
                            break;
                        }
                    }
                    i += 1;
                }
                if try_catch.has_caught() {
                    Shell::report_exception(v8_isolate, try_catch);
                }
            }
        }
        if !exception.is_null() {
            i_isolate.set_exception(exception.deref_object());
        }
    }

    pub unsafe fn promise_hook_dispatch(
        type_: PromiseHookType,
        promise: Local<Promise>,
        parent: Local<Value>,
        wrap: Ptr<AsyncHooksWrap>,
        hooks: Ptr<Self>,
    ) {
        if !wrap.is_enabled() {
            return;
        }
        let v8_isolate = hooks.v8_isolate;
        if v8_isolate.is_execution_terminating() {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let rcv = Local::<Value>::from_local_primitive(undefined(v8_isolate));
        let context = v8_isolate.get_current_context();
        let async_id =
            Ptr::to(&mut promise.get_private(context, hooks.async_id_symbol.get(v8_isolate))).to_local_checked();
        let mut args: [Local<Value>; 1] = [async_id];
        match type_ {
            PromiseHookType::Init => {
                if !wrap.init_function().base.is_empty() {
                    let mut init_args: [Local<Value>; 4] = [
                        async_id,
                        Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                            v8_isolate,
                            Ptr::new(rt::literal(b"PROMISE\0")),
                            NewStringType::Normal,
                        )),
                        Ptr::to(&mut promise.get_private(context, hooks.trigger_id_symbol.get(v8_isolate)))
                            .to_local_checked(),
                        Local::<Value>::from_local_promise(promise),
                    ];
                    use_!(Use::new(Ptr::to(&mut wrap.init_function().call(context, rcv, 4, init_args.p().cast()))));
                }
            }
            PromiseHookType::Before => {
                if !wrap.before_function().base.is_empty() {
                    use_!(Use::new(Ptr::to(&mut wrap.before_function().call(context, rcv, 1, args.p().cast()))));
                }
            }
            PromiseHookType::After => {
                if !wrap.after_function().base.is_empty() {
                    use_!(Use::new(Ptr::to(&mut wrap.after_function().call(context, rcv, 1, args.p().cast()))));
                }
            }
            PromiseHookType::Resolve => {
                if !wrap.promise_resolve_function().base.is_empty() {
                    use_!(Use::new(Ptr::to(&mut wrap.promise_resolve_function().call(
                        context,
                        rcv,
                        1,
                        args.p().cast()
                    ))));
                }
            }
        }
    }
}
