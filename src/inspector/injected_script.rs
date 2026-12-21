//
// Copyright (C) 2012 Google Inc. All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From src/inspector/injected-script.cc, src/inspector/injected-script.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, CustomPreview, DeepSerializedValue, ExceptionDetails, ExceptionDetailsBuilder,
    InternalPropertyDescriptor, ObjectPreview, PrivatePropertyDescriptor, PropertyDescriptor, PropertyPreview,
    REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::ClientTrustLevel;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, Number, String, undefined};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::unordered_map;
use crate::lib::hash_table::eq_hash_const_iterator;
use crate::lib::map::{MapProtocolPromiseHandler, eq_tree_const_iterator, ne};
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::OptionalSideEffectCheckScope;
use crate::lib::string::string;
use crate::lib::tree::__tree_node;
use crate::lib::unordered_map::{
    UnorderedMapI32VectorString16, UnorderedMapPropertyPreview, UnorderedMapString16, UnorderedMapValueGlobal, eq,
};
use crate::lib::unordered_set::{UnorderedSetEvaluateCallback, UnorderedSetString16};
use crate::lib::utility::PairIsizeConst;
use crate::lib::vector::{
    VectorInternalPropertyDescriptor, VectorPrivatePropertyDescriptor, VectorPropertyDescriptor, VectorPropertyPreview,
    vector,
};
use crate::opaque::ValueTypeProtocolPromiseHandler;
use crate::src::base::logging::{check, check_eq, cmp_ne_impl, v8_fatal};
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{
    DisableBreakScope, ExceptionBreakState, SideEffectCheckScope, get_inspector, get_message_from_promise,
};
use crate::src::inspector::custom_preview::{CustomPreviewBudget, MAX_CUSTOM_PREVIEW_DEPTH, generate_custom_preview};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteCallFrameId, RemoteObjectId};
use crate::src::inspector::string_16::{String16, add};
use crate::src::inspector::string_util::{to_protocol_string, to_v8_string};
use crate::src::inspector::v8_console::CommandLineAPIScope;
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::{KeepSessionAliveScope, V8InspectorSessionImpl};
use crate::src::inspector::v8_serialization_duplicate_tracker::V8SerializationDuplicateTracker;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::{
    InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror, ValueMirror, ValueMirrorBase,
    ValueMirrorPropertyAccumulator,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::convert_cbor_to_json;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallback {
    pub vptr: Ptr<rt::Table>,
}

impl EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(EVALUATE_CALLBACK_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn send_success(
        &self,
        result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        ((*self.p().cast::<Ptr<EvaluateCallbackVtable>>()).send_success)(
            self.p().raw(),
            rt::same_bytes(result),
            rt::same_bytes(exception_details),
        )
    }

    #[inline(always)]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        ((*self.p().cast::<Ptr<EvaluateCallbackVtable>>()).send_failure)(self.p().raw(), response.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackVtable {
    pub destroy: unsafe fn(*mut EvaluateCallback),
    pub delete: unsafe fn(*mut EvaluateCallback),
    pub send_success: unsafe fn(*mut EvaluateCallback, usize, usize),
    pub send_failure: unsafe fn(*mut EvaluateCallback, *const DispatchResponse),
}

pub static EVALUATE_CALLBACK_VTABLE: rt::Const<(rt::VTable<EvaluateCallbackVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvaluateCallbackVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_success: |p0, p1, p2| rt::pure_virtual(),
        send_failure: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript {
    pub m_context: Ptr<InspectedContext>,
    pub m_session_id: i32,
    pub m_last_evaluation_result: Global<Value>,
    pub m_command_line_api: Global<Object>,
    pub m_last_bound_object_id: i32,
    pub m_id_to_wrapped_object: UnorderedMapValueGlobal,
    pub m_id_to_object_group_name: UnorderedMapString16,
    pub m_name_to_object_group: UnorderedMapI32VectorString16,
    pub m_evaluate_callbacks: UnorderedSetEvaluateCallback,
    pub m_custom_preview_enabled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScriptScope {
    pub vptr: Ptr<rt::Table>,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_injected_script: shared_ptr<InjectedScript>,
    pub m_inspected_context: shared_ptr<InspectedContext>,
    pub m_handle_scope: HandleScope,
    pub m_try_catch: TryCatch,
    pub m_context: Local<Context>,
    pub m_command_line_api_scope: unique_ptr<CommandLineAPIScope, default_delete<CommandLineAPIScope>>,
    pub m_ignore_exceptions_and_mute_console: bool,
    pub m_previous_pause_on_exceptions_state: ExceptionBreakState,
    pub m_user_gesture: bool,
    pub m_allow_eval: bool,
    pub m_context_group_id: i32,
    pub m_session_id: i32,
}

impl InjectedScriptScope {
    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.m_context }

    #[inline]
    pub unsafe fn injected_script(&self) -> Ptr<InjectedScript> { self.m_injected_script.get() }

    #[inline]
    pub unsafe fn try_catch(&self) -> Ptr<TryCatch> { self.m_try_catch.p() }

    #[inline]
    pub unsafe fn inspector(&self) -> Ptr<V8InspectorImpl> { self.m_inspector }

    #[inline(always)]
    pub unsafe fn find_injected_script(&self, ret: Ptr<DispatchResponse>, p1: Ptr<V8InspectorSessionImpl>) {
        ((*self.p().cast::<Ptr<InjectedScriptScopeVtable>>()).find_injected_script)(ret.raw(), self.p().raw(), p1.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScriptScopeVtable {
    pub destroy: unsafe fn(*mut InjectedScriptScope),
    pub delete: unsafe fn(*mut InjectedScriptScope),
    pub find_injected_script: unsafe fn(*mut DispatchResponse, *mut InjectedScriptScope, *mut V8InspectorSessionImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScriptContextScope {
    pub vptr: Ptr<rt::Table>,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_injected_script: shared_ptr<InjectedScript>,
    pub m_inspected_context: shared_ptr<InspectedContext>,
    pub m_handle_scope: HandleScope,
    pub m_try_catch: TryCatch,
    pub m_context: Local<Context>,
    pub m_command_line_api_scope: unique_ptr<CommandLineAPIScope, default_delete<CommandLineAPIScope>>,
    pub m_ignore_exceptions_and_mute_console: bool,
    pub m_previous_pause_on_exceptions_state: ExceptionBreakState,
    pub m_user_gesture: bool,
    pub m_allow_eval: bool,
    pub m_context_group_id: i32,
    pub m_session_id: i32,
    pub m_execution_context_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScriptContextScopeVtable {
    pub destroy: unsafe fn(*mut InjectedScriptContextScope),
    pub delete: unsafe fn(*mut InjectedScriptContextScope),
    pub find_injected_script:
        unsafe fn(*mut DispatchResponse, *mut InjectedScriptContextScope, *mut V8InspectorSessionImpl),
}

impl rt::Destroy for InjectedScriptContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut InjectedScriptContextScope) { InjectedScriptContextScope::destroy(&*this) }
}

rt::derives!(InjectedScriptContextScope as InjectedScriptScope);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectScope {
    pub base: InjectedScriptScope,
    pub m_remote_object_id: String16,
    pub m_object_group_name: String16,
    pub m_object: Local<Value>,
}

rt::derives!(ObjectScope, base: InjectedScriptScope);

impl ObjectScope {
    #[inline]
    pub unsafe fn object_group_name(&self) -> Ptr<String16> { self.m_object_group_name.p() }

    #[inline]
    pub unsafe fn object(&self) -> Local<Value> { self.m_object }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectScopeVtable {
    pub destroy: unsafe fn(*mut ObjectScope),
    pub delete: unsafe fn(*mut ObjectScope),
    pub find_injected_script: unsafe fn(*mut DispatchResponse, *mut ObjectScope, *mut V8InspectorSessionImpl),
}

impl rt::Destroy for ObjectScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectScope) { ObjectScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameScope {
    pub base: InjectedScriptScope,
    pub m_remote_call_frame_id: String16,
    pub m_frame_ordinal: usize,
}

rt::derives!(CallFrameScope, base: InjectedScriptScope);

impl CallFrameScope {
    #[inline]
    pub unsafe fn frame_ordinal(&self) -> usize { self.m_frame_ordinal }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameScopeVtable {
    pub destroy: unsafe fn(*mut CallFrameScope),
    pub delete: unsafe fn(*mut CallFrameScope),
    pub find_injected_script: unsafe fn(*mut DispatchResponse, *mut CallFrameScope, *mut V8InspectorSessionImpl),
}

impl rt::Destroy for CallFrameScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrameScope) { CallFrameScope::destroy(&*this) }
}

impl InjectedScript {
    #[inline]
    pub unsafe fn context(&self) -> Ptr<InspectedContext> { self.m_context }

    #[inline]
    pub unsafe fn session_id(&self) -> i32 { self.m_session_id }
}

pub static INJECTED_SCRIPT_SCOPE_VTABLE: rt::Const<(rt::VTable<InjectedScriptScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InjectedScriptScopeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            find_injected_script: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE: rt::Const<(rt::VTable<InjectedScriptContextScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InjectedScriptContextScopeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            find_injected_script: |p0, p1, p2| unsafe { (*p1).find_injected_script(Ptr::new(p0), Ptr::new(p2)) },
        },
    },));

pub static OBJECT_SCOPE_VTABLE: rt::Const<(rt::VTable<ObjectScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectScopeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        find_injected_script: |p0, p1, p2| unsafe { (*p1).find_injected_script(Ptr::new(p0), Ptr::new(p2)) },
    },
},));

pub static CALL_FRAME_SCOPE_VTABLE: rt::Const<(rt::VTable<CallFrameScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallFrameScopeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        find_injected_script: |p0, p1, p2| unsafe { (*p1).find_injected_script(Ptr::new(p0), Ptr::new(p2)) },
    },
},));

/// Owns and tracks the life-time of {ProtocolPromiseHandler} instances.
/// Each Runtime#evaluate, Runtime#awaitPromise or Runtime#callFunctionOn
/// can create a {ProtocolPromiseHandler} to send the CDP response once it's
/// ready.
///
/// A {ProtocolPromiseHandler} can be destroyed by various events:
///
///   1) The evaluation promise fulfills (and we send the CDP response).
///   2) The evaluation promise gets GC'ed
///   3) The {PromiseHandlerTracker} owning the {ProtocolPromiseHandler} dies.
///
/// We keep the logic of {PromiseHandlerTracker} separate so it's
/// easier to move it. E.g. we could keep it on the inspector, session or
/// inspected context level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseHandlerTracker {
    pub m_promise_handlers: MapProtocolPromiseHandler,
    pub m_last_used_id: isize,
}

/// Any reason other then Fulfilled will send a CDP error response as to
/// not keep the request pending forever. Depending on when the
/// {PromiseHandlerTracker} is destructed, the {EvaluateCallback} might
/// already be dead and we can't send the error response (but that's fine).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiscardReason {
    Fulfilled,
    PromiseCollected,
    TearDown,
}

pub static GLOBAL_HANDLE_LABEL: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"DevTools console"));

pub unsafe fn is_resolvable_number_like(query: Ptr<String16>) -> bool {
    rt::object!(t = String16::construct_from_str(c"Infinity".p()));
    rt::temp!(t_2, String16);
    (*query).eq(t)
        || (*query).eq({
            t_2.p().construct_from_str(c"-Infinity".p());
            t_2.live()
        })
        || {
            rt::object!(t_3 = String16::construct_from_str(c"NaN".p()));
            (*query).eq(t_3)
        }
}

impl EvaluateCallback {
    pub unsafe fn send_success_evaluate_callback(
        mut callback: weak_ptr<Self>,
        injected_script: Ptr<InjectedScript>,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _callback = rt::guard(callback.p());
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        rt::scoped!(shared_ptr<Self>, cb = callback.lock());
        if !cb.to_bool() {
            return;
        }
        injected_script.delete_evaluate_callback(shared_ptr::new_copy(cb));
        check_eq!(cb.use_count(), 1, c"cb.use_count() == 1");
        cb.send_success(unique_ptr::new_move(result.p()), unique_ptr::new_move(exception_details.p()));
    }

    pub unsafe fn send_failure_evaluate_callback(
        mut callback: weak_ptr<Self>,
        injected_script: Ptr<InjectedScript>,
        response: Ptr<DispatchResponse>,
    ) {
        let _callback = rt::guard(callback.p());
        rt::scoped!(shared_ptr<Self>, cb = callback.lock());
        if !cb.to_bool() {
            return;
        }
        injected_script.delete_evaluate_callback(shared_ptr::new_copy(cb));
        check_eq!(cb.use_count(), 1, c"cb.use_count() == 1");
        cb.send_failure(response);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolPromiseHandler {
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_session_id: i32,
    pub m_context_group_id: i32,
    pub m_execution_context_id: i32,
    pub m_object_group: String16,
    pub m_wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
    pub m_repl_mode: bool,
    pub m_is_active: bool,
    pub m_callback: weak_ptr<EvaluateCallback>,
    pub m_evaluation_result: Global<Promise>,
}

impl ProtocolPromiseHandler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_evaluation_result.destroy();
        self.m_callback.destroy();
        self.m_wrap_options.destroy::<(), (), (), ()>();
        self.m_object_group.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        mut session: Ptr<V8InspectorSessionImpl>,
        context: Local<Context>,
        value: Local<Value>,
        mut execution_context_id: i32,
        object_group: Ptr<String16>,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        mut repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(wrap_options.p());
        let _callback = rt::guard(callback.p());
        rt::object!(scope = InjectedScriptContextScope::construct(session, execution_context_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            return;
        }
        let mut resolver = Local::<PromiseResolver>::new();
        let mut promise: Local<Promise> = if value.is_promise() {
            // If value is a promise, we can chain the handlers directly onto `value`.
            value.as_promise()
        } else {
            // Otherwise we do `Promise.resolve(value)`.
            check!(!repl_mode, c"!replMode");
            if !PromiseResolver::make(context).to_local(resolver.p()) {
                {
                    let a = weak_ptr::new_copy(callback);
                    let a_2 = scope.injected_script();
                    rt::object!(t = DispatchResponse::internal_error());
                    EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
                }
                return;
            }
            if !resolver.resolve(context, value).from_maybe(Ptr::to(&mut false)) {
                {
                    let a = weak_ptr::new_copy(callback);
                    let a_2 = scope.injected_script();
                    rt::object!(t = DispatchResponse::internal_error());
                    EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
                }
                return;
            }
            resolver.get_promise()
        };
        let inspector = session.inspector();
        let handler_id = inspector.promise_handler_tracker().create(
            session.p(),
            execution_context_id.p(),
            object_group,
            wrap_options.p(),
            repl_mode.p(),
            callback.p(),
            promise.p(),
        );
        let data = Number::make_f64(inspector.isolate(), handler_id as f64);
        let then_callback_function = Ptr::to(&mut Function::make(
            context,
            Some(Self::then_callback_plain),
            Local::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        let catch_callback_function = Ptr::to(&mut Function::make(
            context,
            Some(Self::catch_callback_plain),
            Local::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        if promise.then_with_on_rejected(context, then_callback_function, catch_callback_function).is_empty() {
            // Re-initialize after returning from JS.
            rt::object!(DispatchResponse, new_response = scope.initialize());
            if !new_response.is_success() {
                return;
            }
            let a = weak_ptr::new_copy(callback);
            let a_2 = scope.injected_script();
            rt::object!(t = DispatchResponse::internal_error());
            EvaluateCallback::send_failure_evaluate_callback(a, a_2, t);
        }
    }

    #[inline]
    pub unsafe fn get_dot_repl_result_string(isolate: Ptr<Isolate>) -> Local<String> {
        // TODO(szuend): Cache the string in a v8::Persistent handle.
        Ptr::to(&mut String::new_from_one_byte(isolate, c".repl_result".p().cast(), NewStringType::Normal, -1))
            .to_local_checked()
    }

    #[inline]
    pub unsafe fn then_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let handler_id: isize = rt::f64_to_isize(info.data_v2().as_value().as_number().value());
        let handler_tracker = get_inspector(info.get_isolate()).cast::<V8InspectorImpl>().promise_handler_tracker();
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = handler_tracker.get(handler_id);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> =
            if info.length() > 0 { info.index(0) } else { undefined(info.get_isolate()).as_value() };
        handler.then_callback_local(value);
        handler_tracker.discard(handler_id, DiscardReason::Fulfilled);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn then_callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::then_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn catch_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let handler_id: isize = rt::f64_to_isize(info.data_v2().as_value().as_number().value());
        let handler_tracker = get_inspector(info.get_isolate()).cast::<V8InspectorImpl>().promise_handler_tracker();
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = handler_tracker.get(handler_id);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> =
            if info.length() > 0 { info.index(0) } else { undefined(info.get_isolate()).as_value() };
        handler.catch_callback_local(value);
        handler_tracker.discard(handler_id, DiscardReason::Fulfilled);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn catch_callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::catch_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn new(
        session: Ptr<V8InspectorSessionImpl>,
        execution_context_id: i32,
        object_group: Ptr<String16>,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
        evaluation_result: Local<Promise>,
    ) -> Self {
        let _wrap_options = rt::guard(wrap_options.p());
        let _callback = rt::guard(callback.p());
        let mut this = Self {
            m_inspector: session.inspector(),
            m_session_id: session.session_id(),
            m_context_group_id: session.context_group_id(),
            m_execution_context_id: execution_context_id,
            m_object_group: String16::new_copy(object_group),
            m_wrap_options: unique_ptr::new_move(wrap_options.p()),
            m_repl_mode: repl_mode,
            m_is_active: false,
            m_callback: weak_ptr::new_move(callback.p()),
            m_evaluation_result: rt::room!(Global<Promise>),
        };
        this.m_evaluation_result = Global::with_isolate(this.m_inspector.isolate(), evaluation_result);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn make_weak(&self, id: isize) {
        if self.m_is_active || self.m_evaluation_result.is_empty() || self.m_evaluation_result.is_weak() {
            return;
        }
        self.m_evaluation_result.set_weak_with_parameter::<isize>(
            Ptr::new(id as usize as *mut isize),
            Some(Self::cleanup_plain),
            WeakCallbackType::Parameter,
        );
    }

    #[inline]
    pub unsafe fn cleanup(data: Ptr<WeakCallbackInfo<isize>>) {
        let id = data.get_parameter().raw() as usize as isize;
        let handler_tracker = get_inspector(data.get_isolate()).cast::<V8InspectorImpl>().promise_handler_tracker();
        // {discard} deletes the {ProtocolPromiseHandler} which resets the handle.
        handler_tracker.discard(id, DiscardReason::PromiseCollected);
    }

    pub unsafe fn cleanup_plain(p0: *const WeakCallbackInfo<isize>) { Self::cleanup(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn then_callback_local(&self, value: Local<Value>) {
        self.m().m_is_active = true;
        // We don't need the m_evaluationResult in the `thenCallback`, but we also
        // don't want `cleanup` running in case we re-enter JS.
        self.m_evaluation_result.reset();
        let session = self.m_inspector.session_by_id(self.m_context_group_id, self.m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, self.m_execution_context_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            return;
        }
        // In REPL mode the result is additionally wrapped in an object.
        // The evaluation result can be found at ".repl_result".
        let mut result = value;
        if self.m_repl_mode {
            let mut object = Local::<Object>::new();
            if !result.to_object(scope.context()).to_local(object.p()) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::new_copy(self.m_callback),
                    scope.injected_script(),
                    response,
                );
                return;
            }
            let name = Self::get_dot_repl_result_string(self.m_inspector.isolate());
            if !object.get(scope.context(), Local::from_local(name)).to_local(result.p()) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::new_copy(self.m_callback),
                    scope.injected_script(),
                    response,
                );
                return;
            }
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        // throwOnSideEffect
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().wrap_evaluate_result(
                    MaybeLocal::from_local(result),
                    scope.try_catch(),
                    self.m_object_group.p(),
                    self.m_wrap_options.deref(),
                    false,
                    wrapped_value.p(),
                    exception_details.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                response,
            );
            return;
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::new_copy(self.m_callback),
            scope.injected_script(),
            unique_ptr::new_move(wrapped_value.p()),
            unique_ptr::new_move(exception_details.p()),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn catch_callback_local(&self, result: Local<Value>) {
        self.m().m_is_active = true;
        // Hold strongly onto m_evaluationResult now to prevent `cleanup` from
        // running in case any code below triggers GC.
        if self.m_evaluation_result.is_weak() {
            self.m_evaluation_result.clear_weak();
        }
        let session = self.m_inspector.session_by_id(self.m_context_group_id, self.m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, self.m_execution_context_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().wrap_object(
                    result,
                    self.m_object_group.p(),
                    self.m_wrap_options.deref(),
                    wrapped_value.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                response,
            );
            return;
        }
        let isolate = session.inspector().isolate();
        let maybe_message: MaybeLocal<Message> = if self.m_evaluation_result.is_empty() {
            MaybeLocal::<Message>::new()
        } else {
            get_message_from_promise(self.m_evaluation_result.get(isolate))
        };
        let mut message = Local::<Message>::new();
        // In case a MessageObject was attached to the rejected promise, we
        // construct the exception details from the message object. Otherwise
        // we try to capture a fresh stack trace.
        if maybe_message.to_local(message.p()) {
            let exception = result;
            session.inspector().client().dyn_dispatch_error(scope.context(), message, exception);
            rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
            {
                rt::object!(
                    DispatchResponse,
                    t = scope.injected_script().create_exception_details_message(
                        message,
                        exception,
                        self.m_object_group.p(),
                        exception_details.p()
                    )
                );
                response.assign_move(t);
            }
            if !response.is_success() {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::new_copy(self.m_callback),
                    scope.injected_script(),
                    response,
                );
                return;
            }
            EvaluateCallback::send_success_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                unique_ptr::new_move(wrapped_value.p()),
                unique_ptr::new_move(exception_details.p()),
            );
            return;
        }
        rt::scoped!(String16, message_string = String16::new());
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new());
        if result.is_native_error() {
            let mut detail = Local::<String>::new();
            if result.to_detail_string(isolate.get_current_context()).to_local(detail.p()) {
                rt::object!(String16, t = to_protocol_string(isolate, detail));
                rt::object!(String16, t_2 = add(c" ".p(), t));
                message_string.assign_move(t_2);
            }
            let stack_trace = Exception::get_stack_trace(result);
            if !stack_trace.base.is_empty() {
                stack.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(self.m_inspector.debugger().create_stack_trace(stack_trace)).0,
                ));
            }
        }
        if !stack.to_bool() {
            stack.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(self.m_inspector.debugger().capture_stack_trace(true)).0,
            ));
        }
        // REPL mode implicitly handles the script like an async function.
        // Do not prepend the '(in promise)' prefix for these exceptions since that
        // would be confusing for the user. The stringified error is part of the
        // exception and does not need to be added in REPL mode, otherwise it would
        // be printed twice.
        let mut exception_details_text = rt::room!(String16);
        if self.m_repl_mode {
            exception_details_text.construct_from_str(c"Uncaught".p());
        } else {
            add(exception_details_text.p(), c"Uncaught (in promise)".p(), message_string.p());
        }
        let _exception_details_text = rt::guard(exception_details_text.p());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = Ptr::to(&mut rt::scoped(ExceptionDetails::create()).0).set_exception_id(self.m_inspector.next_exception_id() as i32).set_text(exception_details_text.p()).set_line_number(if stack.to_bool() && !stack.is_empty() { stack.top_line_number() } else { 0 }).set_column_number(if stack.to_bool() && !stack.is_empty() { stack.top_column_number() } else { 0 }).build());
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().add_exception_to_details(
                    result,
                    exception_details.get(),
                    self.m_object_group.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::new_copy(self.m_callback),
                scope.injected_script(),
                response,
            );
            return;
        }
        if stack.to_bool() {
            exception_details.set_stack_trace(stack.build_inspector_object_impl(self.m_inspector.debugger()));
        }
        if stack.to_bool() && !stack.is_empty() {
            rt::temp!(t, String16);
            exception_details.set_script_id({
                String16::from_integer(t.p(), stack.top_script_id());
                t.live()
            });
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::new_copy(self.m_callback),
            scope.injected_script(),
            unique_ptr::new_move(wrapped_value.p()),
            unique_ptr::new_move(exception_details.p()),
        );
    }
}

impl InjectedScript {
    pub unsafe fn construct(&self, context: Ptr<InspectedContext>, session_id: i32) {
        self.m().m_context = context;
        self.m().m_session_id = session_id;
        self.m().m_last_evaluation_result = Global::<Value>::new();
        self.m().m_command_line_api = Global::<Object>::new();
        self.m().m_last_bound_object_id = 1;
        self.m().m_id_to_wrapped_object = UnorderedMapValueGlobal::new();
        self.m().m_id_to_object_group_name = UnorderedMapString16::new();
        self.m().m_name_to_object_group = UnorderedMapI32VectorString16::new();
        self.m().m_evaluate_callbacks = UnorderedSetEvaluateCallback::new();
        self.m().m_custom_preview_enabled = false;
    }

    pub unsafe fn destroy(&self) {
        self.discard_evaluate_callbacks();
        self.m_evaluate_callbacks.destroy_2();
        self.m_name_to_object_group.destroy();
        self.m_id_to_object_group_name.destroy();
        self.m_id_to_wrapped_object.destroy();
        self.m_command_line_api.destroy();
        self.m_last_evaluation_result.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulator {
    pub base: ValueMirrorPropertyAccumulator,
    pub m_mirrors: Ptr<vector<PropertyMirror, allocator<PropertyMirror>>>,
}

rt::derives!(PropertyAccumulator, base: ValueMirrorPropertyAccumulator);

impl PropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(&self) { ValueMirrorPropertyAccumulator::destroy(self); }

    #[inline]
    pub unsafe fn new(mirrors: Ptr<vector<PropertyMirror, allocator<PropertyMirror>>>) -> Self {
        let mut this = Self { base: ValueMirrorPropertyAccumulator::new(), m_mirrors: mirrors };
        this.vptr = Ptr::new(rt::table!(PROPERTY_ACCUMULATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn add(&self, mirror: Ptr<PropertyMirror>) -> bool {
        self.m_mirrors.push_back_move_2(mirror);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulatorVtable {
    pub destroy: unsafe fn(*mut PropertyAccumulator),
    pub delete: unsafe fn(*mut PropertyAccumulator),
    pub add: unsafe fn(*mut PropertyAccumulator, *mut PropertyMirror) -> bool,
}

pub static PROPERTY_ACCUMULATOR_VTABLE: rt::Const<(rt::VTable<PropertyAccumulatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PropertyAccumulatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add: |p0, p1| unsafe { (*p0).add(Ptr::new(p1)) },
        },
    },));

impl InjectedScript {
    pub unsafe fn get_properties(
        &self,
        ret: Ptr<DispatchResponse>,
        object: Local<Object>,
        group_name: Ptr<String16>,
        own_properties: bool,
        accessor_properties_only: bool,
        non_indexed_properties_only: bool,
        wrap_options: Ptr<WrapOptions>,
        properties: Ptr<unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>>,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        let _handles = rt::scoped(HandleScope::new(self.m_context.isolate()));
        let context = self.m_context.context();
        let isolate = self.m_context.isolate();
        let session_id = self.m_session_id;
        rt::object!(try_catch = TryCatch::construct(isolate));
        properties.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
            >(VectorPropertyDescriptor::new()))
            .0,
        ));
        rt::scoped!(vector<PropertyMirror, allocator<PropertyMirror>>, mirrors = vector::<PropertyMirror, allocator<PropertyMirror>>::new());
        let mut accumulator = PropertyAccumulator::new(mirrors.p());
        if !ValueMirror::get_properties(
            context,
            object,
            own_properties,
            accessor_properties_only,
            non_indexed_properties_only,
            accumulator.p().cast(),
        ) {
            if isolate.is_execution_terminating() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Execution was terminated".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            self.create_exception_details(ret, try_catch, group_name, exception_details);
            return;
        }
        for mirror in rt::each(mirrors.begin_mut().__i, mirrors.end_mut().__i) {
            rt::scoped!(unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>, descriptor = Ptr::to(&mut rt::scoped(PropertyDescriptor::create()).0).set_name(mirror.name.p()).set_configurable(mirror.configurable).set_enumerable(mirror.enumerable).set_is_own(mirror.is_own).build());
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
            if mirror.value.to_bool() {
                rt::object!(
                    DispatchResponse,
                    response = self.wrap_object_mirror(
                        mirror.value.deref(),
                        group_name,
                        wrap_options,
                        MaybeLocal::<Value>::new(),
                        MAX_CUSTOM_PREVIEW_DEPTH,
                        Ptr::null(),
                        remote_object.p()
                    )
                );
                if !response.is_success() {
                    if isolate.is_execution_terminating() {
                        DispatchResponse::server_error(
                            ret,
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"Execution was terminated".p(),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                        );
                        return;
                    }
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_value(unique_ptr::new_move(remote_object.p()));
                descriptor.set_writable(mirror.writable);
            }
            if mirror.getter.to_bool() {
                rt::local!(response, DispatchResponse);
                mirror.getter.build_remote_object(response, context, wrap_options, remote_object.p());
                let _response = rt::guard(response);
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            mirror.getter.arrow().cast::<ValueMirrorBase>().v8_value(isolate),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_get(unique_ptr::new_move(remote_object.p()));
            }
            if mirror.setter.to_bool() {
                rt::local!(response, DispatchResponse);
                mirror.setter.build_remote_object(response, context, wrap_options, remote_object.p());
                let _response = rt::guard(response);
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            mirror.setter.arrow().cast::<ValueMirrorBase>().v8_value(isolate),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_set(unique_ptr::new_move(remote_object.p()));
            }
            if mirror.symbol.to_bool() {
                rt::local!(response, DispatchResponse);
                mirror.symbol.build_remote_object(response, context, wrap_options, remote_object.p());
                let _response = rt::guard(response);
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            mirror.symbol.arrow().cast::<ValueMirrorBase>().v8_value(isolate),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_symbol(unique_ptr::new_move(remote_object.p()));
            }
            if mirror.exception.to_bool() {
                rt::local!(response, DispatchResponse);
                mirror.exception.build_remote_object(response, context, wrap_options, remote_object.p());
                let _response = rt::guard(response);
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            mirror.exception.arrow().cast::<ValueMirrorBase>().v8_value(isolate),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if isolate.is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_value(unique_ptr::new_move(remote_object.p()));
                descriptor.set_was_thrown(true);
            }
            properties.emplace_back_with_arg::<unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>, _>(
                descriptor.p(),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_internal_and_private_properties(
        &self,
        ret: Ptr<DispatchResponse>,
        value: Local<Value>,
        group_name: Ptr<String16>,
        accessor_properties_only: bool,
        internal_properties: Ptr<
            unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
        >,
        private_properties: Ptr<
            unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
        >,
    ) {
        internal_properties.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
            >(VectorInternalPropertyDescriptor::new()))
            .0,
        ));
        private_properties.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<
                _,
                unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
            >(VectorPrivatePropertyDescriptor::new()))
            .0,
        ));
        if !value.is_object() {
            DispatchResponse::success(ret);
            return;
        }
        let value_obj = value.as_();
        let context = self.m_context.context();
        let session_id = self.m_session_id;
        if !accessor_properties_only {
            if self.m_context.isolate().is_execution_terminating() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Execution was terminated".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, internal_properties_wrappers = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
            ValueMirror::get_internal_properties(self.m_context.context(), value_obj, internal_properties_wrappers.p());
            if self.m_context.isolate().is_execution_terminating() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Execution was terminated".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            for internal_property in
                rt::each(internal_properties_wrappers.begin_mut().__i, internal_properties_wrappers.end_mut().__i)
            {
                rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
                rt::local!(response, DispatchResponse);
                {
                    let a = internal_property.value.arrow();
                    let a_2 = self.m_context.context();
                    rt::scoped!(
                        WrapOptions,
                        t = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new()
                            }
                        }
                    );
                    rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                    a.build_remote_object(response, a_2, t_2, remote_object.p());
                }
                let _response = rt::guard(response);
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            internal_property.value.arrow().cast::<ValueMirrorBase>().v8_value(Isolate::get_current()),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                internal_properties.emplace_back_with_arg::<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>, Ptr<unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>>>(Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(InternalPropertyDescriptor::create()).0).set_name(internal_property.name.p()).set_value(unique_ptr::new_move(remote_object.p())).build()).0));
            }
        }
        if self.m_context.isolate().is_execution_terminating() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        rt::object!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, private_property_wrappers = ValueMirror::get_private_properties(context, value_obj, accessor_properties_only));
        if self.m_context.isolate().is_execution_terminating() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        for private_property in
            rt::each(private_property_wrappers.begin_mut().__i, private_property_wrappers.end_mut().__i)
        {
            rt::scoped!(unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>, descriptor = Ptr::to(&mut rt::scoped(PrivatePropertyDescriptor::create()).0).set_name(private_property.name.p()).build());
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
            // DCHECK((privateProperty.getter || privateProperty.setter) ^ (!!privateProperty.value));
            if private_property.value.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    let a = private_property.value.arrow();
                    rt::scoped!(
                        WrapOptions,
                        t = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new()
                            }
                        }
                    );
                    rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                    a.build_remote_object(response, context, t_2, remote_object.p());
                }
                let _response = rt::guard(response);
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            private_property.value.arrow().cast::<ValueMirrorBase>().v8_value(Isolate::get_current()),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_value(unique_ptr::new_move(remote_object.p()));
            }
            if private_property.getter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    let a = private_property.getter.arrow();
                    rt::scoped!(
                        WrapOptions,
                        t = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new()
                            }
                        }
                    );
                    rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                    a.build_remote_object(response, context, t_2, remote_object.p());
                }
                let _response = rt::guard(response);
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            private_property.getter.arrow().cast::<ValueMirrorBase>().v8_value(Isolate::get_current()),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_get(unique_ptr::new_move(remote_object.p()));
            }
            if private_property.setter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    let a = private_property.setter.arrow();
                    rt::scoped!(
                        WrapOptions,
                        t = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new()
                            }
                        }
                    );
                    rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                    a.build_remote_object(response, context, t_2, remote_object.p());
                }
                let _response = rt::guard(response);
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::object!(
                        DispatchResponse,
                        t = Self::bind_remote_object_if_needed(
                            session_id,
                            context,
                            private_property.setter.arrow().cast::<ValueMirrorBase>().v8_value(Isolate::get_current()),
                            group_name,
                            remote_object.get()
                        )
                    );
                    response.assign_move(t);
                }
                if self.m_context.isolate().is_execution_terminating() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                descriptor.set_set(unique_ptr::new_move(remote_object.p()));
            }
            private_properties.emplace_back_with_arg::<unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>, _>(descriptor.p());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object(&self, object_id: Ptr<String16>) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(object_id, remote_id.p()));
        if response.is_success() {
            self.unbind_object(remote_id.id());
        }
    }

    pub unsafe fn wrap_object(
        &self,
        ret: Ptr<DispatchResponse>,
        value: Local<Value>,
        group_name: Ptr<String16>,
        wrap_options: Ptr<WrapOptions>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        self.wrap_object_value(
            ret,
            value,
            group_name,
            wrap_options,
            MaybeLocal::new(),
            MAX_CUSTOM_PREVIEW_DEPTH,
            Ptr::null(),
            result,
        );
    }

    pub unsafe fn wrap_object_value(
        &self,
        ret: Ptr<DispatchResponse>,
        value: Local<Value>,
        group_name: Ptr<String16>,
        wrap_options: Ptr<WrapOptions>,
        custom_preview_config: MaybeLocal<Value>,
        max_custom_preview_depth: i32,
        budget: Ptr<CustomPreviewBudget>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let context = self.m_context.context();
        rt::object!(context_scope = ContextScope::construct(context));
        let isolate = self.m_context.isolate();
        DispatchResponse::internal_error(ret);
        let _response = rt::guard(ret);
        let terminated: bool = {
            rt::object!(try_catch = TryCatch::construct(isolate));
            rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, mirror = ValueMirror::create(context, value));
            if mirror.to_bool() {
                rt::object!(
                    DispatchResponse,
                    t = self.wrap_object_mirror(
                        mirror.deref(),
                        group_name,
                        wrap_options,
                        custom_preview_config,
                        max_custom_preview_depth,
                        budget,
                        result
                    )
                );
                ret.assign_move(t);
            }
            try_catch.has_terminated()
        };
        if terminated && !isolate.is_execution_terminating() {
            self.m_context.inspector().debugger().report_termination();
        }
        core::mem::forget(_response);
    }

    pub unsafe fn wrap_object_mirror(
        &self,
        ret: Ptr<DispatchResponse>,
        mirror: Ptr<ValueMirror>,
        group_name: Ptr<String16>,
        wrap_options: Ptr<WrapOptions>,
        custom_preview_config: MaybeLocal<Value>,
        max_custom_preview_depth: i32,
        budget: Ptr<CustomPreviewBudget>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let custom_preview_enabled = self.m_custom_preview_enabled as i32;
        let session_id = self.m_session_id;
        let context = self.m_context.context();
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(response, DispatchResponse);
        mirror.build_remote_object(response, context, wrap_options, result);
        let _response = rt::guard(response);
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        // Building the remote object (i.e. the preview) can run JavaScript, which
        // might terminate execution. Don't call into V8 anymore in that case, since
        // the next V8 API call would clear the pending termination exception.
        if self.m_context.isolate().is_execution_terminating() {
            DispatchResponse::internal_error(ret);
            return;
        }
        let value = mirror.cast::<ValueMirrorBase>().v8_value(Isolate::get_current());
        {
            rt::object!(
                DispatchResponse,
                t = Self::bind_remote_object_if_needed(session_id, context, value, group_name, result.get())
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if !budget.is_null() {
            let wrapper_chars: usize = {
                rt::temp!(t, String16);
                rt::object!(
                    String16,
                    t_2 = result.get_class_name({
                        *t.p().m() = String16::new();
                        t.live()
                    })
                );
                let a = t_2.length();
                rt::temp!(t_5, String16);
                rt::object!(
                    String16,
                    t_3 = result.get_description({
                        *t_5.p().m() = String16::new();
                        t_5.live()
                    })
                );
                let a_2 = a.wrapping_add(t_3.length());
                rt::temp!(t_6, String16);
                rt::object!(
                    String16,
                    t_4 = result.get_unserializable_value({
                        *t_6.p().m() = String16::new();
                        t_6.live()
                    })
                );
                a_2.wrapping_add(t_4.length())
            };
            if !budget.take_characters(wrapper_chars) {
                DispatchResponse::internal_error(ret);
                return;
            }
        }
        // Only perform custom previews if either preview is requested or we're
        // already being recursively called from generateCustomPreview() (via
        // substituteObjectTags()).
        if custom_preview_enabled != 0
            && value.is_object()
            && (matches!(wrap_options.mode, WrapMode::Preview) || !custom_preview_config.is_empty())
        {
            rt::scoped!(unique_ptr<CustomPreview, default_delete<CustomPreview>>, custom_preview = unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new());
            generate_custom_preview(
                self.p(),
                group_name,
                value.as_(),
                custom_preview_config,
                max_custom_preview_depth,
                budget,
                custom_preview.p(),
            );
            // Custom formatters might terminate execution. Don't call into V8 anymore
            // in that case, since the next V8 API call would clear the pending
            // termination exception.
            if self.m_context.isolate().is_execution_terminating() || (!budget.is_null() && budget.exhausted) {
                DispatchResponse::internal_error(ret);
                return;
            }
            if custom_preview.to_bool() {
                result.set_custom_preview(unique_ptr::new_move(custom_preview.p()));
            }
        }
        if matches!(wrap_options.mode, WrapMode::Deep) {
            rt::object!(duplicate_tracker = V8SerializationDuplicateTracker::construct(context));
            rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, deep_serialized_value_dict = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
            {
                rt::temp!(t, DispatchResponse);
                response.assign_move({
                    mirror.build_deep_serialized_value(
                        t.p(),
                        context,
                        wrap_options.serialization_options.max_depth,
                        wrap_options.serialization_options.additional_parameters.get(self.m_context.isolate()),
                        duplicate_tracker,
                        deep_serialized_value_dict.p(),
                    );
                    t.live()
                });
            }
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
            rt::scoped!(String16, type_ = String16::new());
            {
                rt::temp!(t, String16);
                deep_serialized_value_dict.get_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    type_.p(),
                );
            }
            rt::scoped!(unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>, deep_serialized_value = Ptr::to(&mut rt::scoped(DeepSerializedValue::create()).0).set_type(type_.p()).build());
            let maybe_value: Ptr<Protocol::Value> = {
                rt::temp!(t, String16);
                deep_serialized_value_dict.arrow().get({
                    t.p().construct_from_str(c"value".p());
                    t.live()
                })
            };
            if !maybe_value.is_null() {
                deep_serialized_value.set_value((*maybe_value).dyn_clone());
            }
            let mut weak_local_object_reference: i32 = 0;
            if {
                rt::temp!(t, String16);
                deep_serialized_value_dict.get_integer(
                    {
                        t.p().construct_from_str(c"weakLocalObjectReference".p());
                        t.live()
                    },
                    weak_local_object_reference.p(),
                )
            } {
                deep_serialized_value.set_weak_local_object_reference(weak_local_object_reference);
            }
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
            result.set_deep_serialized_value(unique_ptr::new_move(deep_serialized_value.p()));
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_table(
        &self,
        table: Local<Object>,
        maybe_columns: MaybeLocal<Array>,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        let isolate = self.m_context.isolate();
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = self.m_context.context();
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            let a = Local::<Value>::from_local_object(table);
            rt::object!(t = String16::construct_from_str(c"console".p()));
            rt::scoped!(
                WrapOptions,
                t_3 = WrapOptions {
                    mode: WrapMode::IdOnly,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new()
                    }
                }
            );
            rt::object!(t_2 = WrapOptions::construct_move(t_3.p()));
            self.wrap_object(response, a, t, t_2, remote_object.p());
        }
        let _response = rt::guard(response);
        if !remote_object.to_bool() || !response.is_success() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, mirror = ValueMirror::create(context, Local::from_local_object(table)));
        if !mirror.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
        let mut limit: i32 = 1000;
        // generatePreviewForTable
        mirror.dyn_build_object_preview(context, true, limit.p(), limit.p(), preview.p());
        if !preview.to_bool() || isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(vector<String16, allocator<String16>>, selected_columns = vector::<String16, allocator<String16>>::new());
        rt::scoped!(UnorderedSetString16, column_set = UnorderedSetString16::new());
        let mut v8_columns = Local::<Array>::new();
        if maybe_columns.to_local(v8_columns.p()) {
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut i: u32 = 0;
            while i < v8_columns.length() {
                let mut column = Local::<Value>::new();
                if v8_columns.get_u32(context, i).to_local(column.p()) && column.is_string() {
                    rt::object!(String16, name = to_protocol_string(isolate, column.as_string()));
                    if eq_hash_const_iterator(column_set.find_mut(name), column_set.end_mut()) {
                        column_set.insert_copy_2(name);
                        selected_columns.push_back_copy_2(name);
                    }
                }
                if isolate.is_execution_terminating() {
                    return unique_ptr::from_ptrrtcvoid(Ptr::null());
                }
                i += 1;
            }
        }
        if !selected_columns.empty() {
            let range = preview.get_properties();
            for prop in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                let column_preview = prop.get_value_preview(Ptr::null());
                if column_preview.is_null() {
                    continue;
                }
                // Use raw pointer here since the lifetime of each PropertyPreview is
                // ensured by columnPreview. This saves an additional clone.
                rt::scoped!(UnorderedMapPropertyPreview, column_map = UnorderedMapPropertyPreview::new());
                let range_2 = column_preview.get_properties();
                for property in rt::each(range_2.begin_mut().__i, range_2.end_mut().__i) {
                    if {
                        rt::object!(String16, t = property.get_name());
                        eq_hash_const_iterator(column_set.find_mut(t), column_set.end_mut())
                    } {
                        continue;
                    }
                    let a = property.get();
                    rt::object!(String16, t = property.get_name());
                    *column_map.index_string16(t).m() = a;
                }
                rt::scoped!(unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>, filtered = make_unique::<_, unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>>(VectorPropertyPreview::new()));
                for column in rt::each(selected_columns.begin_mut().__i, selected_columns.end_mut().__i) {
                    if eq(column_map.find_mut(column), column_map.end_mut()) {
                        continue;
                    }
                    filtered.push_back(Ptr::to(
                        &mut rt::scoped(ProtocolObject::<PropertyPreview>::clone(&*(*column_map.index_copy(column)))).0,
                    ));
                }
                column_preview.set_properties(unique_ptr::new_move(filtered.p()));
            }
        }
        remote_object.set_preview(unique_ptr::new_move(preview.p()));
        unique_ptr::new_move(remote_object.p())
    }

    pub unsafe fn add_promise_callback(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        value: MaybeLocal<Value>,
        object_group: Ptr<String16>,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        repl_mode: bool,
        mut callback: shared_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(wrap_options.p());
        let _callback = rt::guard(callback.p());
        self.m_evaluate_callbacks.insert_copy_2(callback.p());
        // After stashing the shared_ptr in `m_evaluateCallback`, we reset `callback`.
        // `ProtocolPromiseHandler:add` can take longer than the life time of this
        // `InjectedScript` and we don't want `callback` to survive that.
        rt::scoped!(weak_ptr<EvaluateCallback>, weak_callback = weak_ptr::from_shared_ptr(callback));
        callback.reset();
        check_eq!(weak_callback.use_count(), 1, c"weak_callback.use_count() == 1");
        if value.is_empty() {
            {
                let a = weak_ptr::new_copy(weak_callback);
                rt::object!(t = DispatchResponse::internal_error());
                EvaluateCallback::send_failure_evaluate_callback(a, self.p(), t);
            }
            return;
        }
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(self.m_context.context(), MicrotasksScopeType::RunMicrotasks)
        );
        ProtocolPromiseHandler::add(
            session,
            self.m_context.context(),
            value.to_local_checked(),
            self.m_context.context_id(),
            object_group,
            unique_ptr::new_move(wrap_options.p()),
            repl_mode,
            weak_ptr::new_copy(weak_callback),
        );
        // Do not add any code here! `this` might be invalid.
        // `ProtocolPromiseHandler::add` calls into JS which could kill this
        // `InjectedScript`.
    }

    pub unsafe fn discard_evaluate_callbacks(&self) {
        while !self.m_evaluate_callbacks.empty() {
            let a = weak_ptr::from_shared_ptr(*self.m_evaluate_callbacks.begin_mut().deref());
            rt::scoped!(
                string,
                t = string::with_value(c"Execution context was destroyed.".p(), rt::zeroed!(allocator<i8>))
            );
            rt::object!(t_2 = DispatchResponse::server_error(t.p()));
            EvaluateCallback::send_failure_evaluate_callback(a, self.p(), t_2);
        }
        check!(self.m_evaluate_callbacks.empty(), c"m_evaluateCallbacks.empty()");
    }

    pub unsafe fn delete_evaluate_callback(&self, mut callback: shared_ptr<EvaluateCallback>) {
        let _callback = rt::guard(callback.p());
        let it = self.m_evaluate_callbacks.find_mut(callback.p());
        let _cmp = cmp_ne_impl(it, self.m_evaluate_callbacks.end_mut());
        rt::check!(_cmp, v8_fatal, c"it != m_evaluateCallbacks.end()");
        self.m_evaluate_callbacks.erase(it);
    }

    pub unsafe fn find_object(
        &self,
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<RemoteObjectId>,
        out_object: Ptr<Local<Value>>,
    ) {
        let it = self.m_id_to_wrapped_object.find_2(Ptr::to(&mut object_id.id()));
        if unordered_map::eq_hash_const_iterator(it, self.m_id_to_wrapped_object.end()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Could not find object with given id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        *out_object.m() = it.second.get(self.m_context.isolate());
        DispatchResponse::success(ret);
    }

    pub unsafe fn object_group_name(&self, ret: Ptr<String16>, object_id: Ptr<RemoteObjectId>) {
        if object_id.id() <= 0 {
            *ret.m() = String16::new();
            return;
        }
        let it = self.m_id_to_object_group_name.find_2(Ptr::to(&mut object_id.id()));
        *ret.m() = if !unordered_map::eq_hash_const_iterator(it, self.m_id_to_object_group_name.end()) {
            String16::new_copy(it.second.p())
        } else {
            String16::new()
        };
    }

    pub unsafe fn release_object_group(&self, object_group: Ptr<String16>) {
        if {
            rt::object!(t = String16::construct_from_str(c"console".p()));
            (*object_group).eq(t)
        } {
            self.m_last_evaluation_result.reset();
        }
        if object_group.is_empty() {
            return;
        }
        let it = self.m_name_to_object_group.find_mut(object_group);
        if eq(it, self.m_name_to_object_group.end_mut()) {
            return;
        }
        let range = it.second.p();
        for id in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            self.unbind_object(id);
        }
        self.m_name_to_object_group.erase(it);
    }

    pub unsafe fn set_custom_object_formatter_enabled(&self, enabled: bool) {
        self.m().m_custom_preview_enabled = enabled;
    }

    pub unsafe fn last_evaluation_result(&self) -> Local<Value> {
        if self.m_last_evaluation_result.is_empty() {
            return Local::from_local_primitive(undefined(self.m_context.isolate()));
        }
        self.m_last_evaluation_result.get(self.m_context.isolate())
    }

    pub unsafe fn resolve_call_argument(
        &self,
        ret: Ptr<DispatchResponse>,
        call_argument: Ptr<CallArgument>,
        result: Ptr<Local<Value>>,
    ) {
        if call_argument.has_object_id() {
            rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_object_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
            rt::local!(response, DispatchResponse);
            {
                rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
                rt::object!(String16, t_2 = call_argument.get_object_id(t));
                RemoteObjectId::parse(response, t_2, remote_object_id.p());
            }
            let _response = rt::guard(response);
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
            if remote_object_id.context_id() != self.m_context.context_id()
                || remote_object_id.isolate_id() != self.isolate_id()
            {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Argument should belong to the same JavaScript world as target object".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            self.find_object(ret, remote_object_id.deref(), result);
            return;
        }
        if call_argument.has_value() || call_argument.has_unserializable_value() {
            rt::scoped!(String16, value = String16::new());
            if call_argument.has_value() {
                rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
                {
                    rt::object!(vector<u8, allocator<u8>>, t = call_argument.get_value(Ptr::null()).serialize());
                    convert_cbor_to_json(span_from_vector(t), json.p());
                }
                rt::object!(t = String16::construct_str(json.data_mut().cast(), json.size()));
                rt::object!(String16, t_2 = add(c"(".p(), t));
                rt::temp!(t_3, String16);
                rt::object!(
                    String16,
                    t_4 = (*t_2).add({
                        t_3.p().construct_from_str(c")".p());
                        t_3.live()
                    })
                );
                value.assign_move(t_4);
            } else {
                let mut unserializable_value = rt::room!(String16);
                {
                    rt::object!(t = String16::construct_from_str(Ptr::new(rt::EMPTY.as_ptr())));
                    call_argument.get_unserializable_value(unserializable_value.p(), t);
                }
                let _unserializable_value = rt::guard(unserializable_value.p());
                // Protect against potential identifier resolution for NaN and Infinity.
                if is_resolvable_number_like(Ptr::to(&mut rt::scoped(String16::new_copy(unserializable_value.p())).0)) {
                    rt::object!(String16, t = add(c"Number(\"".p(), unserializable_value.p()));
                    rt::temp!(t_2, String16);
                    rt::object!(
                        String16,
                        t_3 = (*t).add({
                            t_2.p().construct_from_str(c"\")".p());
                            t_2.live()
                        })
                    );
                    value.assign_move(t_3);
                } else {
                    value.assign(unserializable_value.p());
                }
            }
            if !self
                .m_context
                .inspector()
                .compile_and_run_internal_script(
                    self.m_context.context(),
                    to_v8_string(self.m_context.isolate(), value.p()),
                )
                .to_local(result)
            {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Couldn't parse value object in call argument".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            DispatchResponse::success(ret);
            return;
        }
        *result.m() = Local::from_local_primitive(undefined(self.m_context.isolate()));
        DispatchResponse::success(ret);
    }

    pub unsafe fn add_exception_to_details(
        &self,
        ret: Ptr<DispatchResponse>,
        exception: Local<Value>,
        exception_details: Ptr<ExceptionDetails>,
        object_group: Ptr<String16>,
    ) {
        if exception.base.is_empty() {
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            self.wrap_object(
                response,
                exception,
                object_group,
                {
                    if exception.is_native_error() {
                        *t.p().m() = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new(),
                            },
                        };
                        t_3.p().construct_move(t.live());
                    } else {
                        *t_2.p().m() = WrapOptions {
                            mode: WrapMode::Preview,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new(),
                            },
                        };
                        t_3.p().construct_move(t_2.live());
                    }
                    t_3.live()
                },
                wrapped.p(),
            );
        }
        let _response = rt::guard(response);
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        exception_details.set_exception(unique_ptr::new_move(wrapped.p()));
        DispatchResponse::success(ret);
    }

    pub unsafe fn create_exception_details(
        &self,
        ret: Ptr<DispatchResponse>,
        try_catch: Ptr<TryCatch>,
        object_group: Ptr<String16>,
        result: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        if !try_catch.has_caught() {
            DispatchResponse::internal_error(ret);
            return;
        }
        let message = try_catch.message();
        let exception = try_catch.exception();
        self.create_exception_details_message(ret, message, exception, object_group, result);
    }

    pub unsafe fn create_exception_details_message(
        &self,
        ret: Ptr<DispatchResponse>,
        message: Local<Message>,
        exception: Local<Value>,
        object_group: Ptr<String16>,
        result: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        let mut message_text = rt::room!(String16);
        if message.base.is_empty() {
            message_text = String16::new();
        } else {
            to_protocol_string(message_text.p(), self.m_context.isolate(), message.get());
        }
        let _message_text = rt::guard(message_text.p());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = {
            rt::scoped!(ExceptionDetailsBuilder<0>, t = ExceptionDetails::create());
            rt::temp!(t_2, String16);
            t.set_exception_id(self.m_context.inspector().next_exception_id() as i32).set_text({
                if exception.base.is_empty() {
                    *t_2.p().m() = String16::new_copy(message_text.p());
                } else {
                    t_2.p().construct_from_str(c"Uncaught".p());
                }
                t_2.live()
            }).set_line_number(if message.base.is_empty() { 0 } else { message.get_line_number(self.m_context.context()).from_maybe(Ptr::to(&mut 1)).wrapping_sub(1) }).set_column_number(if message.base.is_empty() { 0 } else { message.get_start_column_with_context(self.m_context.context()).from_maybe(Ptr::to(&mut 0)) }).build()
        });
        if !message.base.is_empty() {
            {
                rt::temp!(t, String16);
                exception_details.set_script_id({
                    String16::from_integer(t.p(), message.get_script_origin().script_id());
                    t.live()
                });
            }
            let stack_trace = message.get_stack_trace();
            if !stack_trace.base.is_empty() && stack_trace.get_frame_count() > 0 {
                rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, v8_stack_trace = self.m_context.inspector().debugger().create_stack_trace(stack_trace));
                if v8_stack_trace.to_bool() {
                    exception_details.set_stack_trace(
                        v8_stack_trace.build_inspector_object_impl(self.m_context.inspector().debugger()),
                    );
                }
            }
        }
        rt::object!(
            DispatchResponse,
            response = self.add_exception_to_details(exception, exception_details.get(), object_group)
        );
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        result.assign_move::<(), (), ()>(exception_details.p());
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrap_evaluate_result(
        &self,
        ret: Ptr<DispatchResponse>,
        maybe_result_value: MaybeLocal<Value>,
        try_catch: Ptr<TryCatch>,
        object_group: Ptr<String16>,
        wrap_options: Ptr<WrapOptions>,
        throw_on_side_effect: bool,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        let mut result_value = Local::<Value>::new();
        if !try_catch.has_caught() {
            if !maybe_result_value.to_local(result_value.p()) {
                if !try_catch.can_continue() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                DispatchResponse::internal_error(ret);
                return;
            }
            rt::object!(response = DispatchResponse::success());
            {
                rt::scoped!(
                    OptionalSideEffectCheckScope,
                    side_effect_check_scope = OptionalSideEffectCheckScope::new()
                );
                if throw_on_side_effect {
                    side_effect_check_scope
                        .emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut self.m_context.isolate()));
                }
                rt::object!(DispatchResponse, t = self.wrap_object(result_value, object_group, wrap_options, result));
                response.assign_move(t);
            }
            if response.is_success() {
                if {
                    rt::object!(t = String16::construct_from_str(c"console".p()));
                    (*object_group).eq(t)
                } {
                    self.m_last_evaluation_result.reset_with_isolate(self.m_context.isolate(), result_value.p());
                    self.m_last_evaluation_result.annotate_strong_retainer(GLOBAL_HANDLE_LABEL.p().cast());
                }
                DispatchResponse::success(ret);
                return;
            }
            if !try_catch.has_terminated() && (!throw_on_side_effect || !try_catch.has_caught()) {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        }
        if try_catch.has_terminated() || !try_catch.can_continue() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let exception = try_catch.exception();
        if !throw_on_side_effect {
            self.m_context.inspector().client().dyn_dispatch_error(
                self.m_context.context(),
                try_catch.message(),
                exception,
            );
        }
        rt::object!(response = DispatchResponse::success());
        if throw_on_side_effect {
            rt::object!(side_effect_try_catch = TryCatch::construct(self.m_context.isolate()));
            {
                rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(self.m_context.isolate()));
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_4, WrapOptions);
                rt::object!(
                    DispatchResponse,
                    t_3 = self.wrap_object(
                        exception,
                        object_group,
                        {
                            if exception.is_native_error() {
                                *t.p().m() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_4.p().construct_move(t.live());
                            } else {
                                *t_2.p().m() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_4.p().construct_move(t_2.live());
                            }
                            t_4.live()
                        },
                        result
                    )
                );
                response.assign_move(t_3);
            }
            if !response.is_success() {
                if side_effect_try_catch.has_caught() {
                    rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(self.m_context.isolate()));
                    {
                        let a = side_effect_try_catch.exception();
                        rt::scoped!(
                            WrapOptions,
                            t = WrapOptions {
                                mode: WrapMode::IdOnly,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::new()
                                }
                            }
                        );
                        rt::object!(t_2 = WrapOptions::construct_move(t.p()));
                        rt::object!(DispatchResponse, t_3 = self.wrap_object(a, object_group, t_2, result));
                        response.assign_move(t_3);
                    }
                    if !response.is_success() {
                        *ret.m() = DispatchResponse::new_move(response);
                        return;
                    }
                    self.create_exception_details(ret, side_effect_try_catch, object_group, exception_details);
                    return;
                }
                if side_effect_try_catch.has_terminated() || !side_effect_try_catch.can_continue() {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Execution was terminated".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        } else {
            {
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_3, WrapOptions);
                rt::object!(
                    DispatchResponse,
                    t_4 = self.wrap_object(
                        exception,
                        object_group,
                        {
                            if exception.is_native_error() {
                                *t.p().m() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t.live());
                            } else {
                                *t_2.p().m() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::new(),
                                    },
                                };
                                t_3.p().construct_move(t_2.live());
                            }
                            t_3.live()
                        },
                        result
                    )
                );
                response.assign_move(t_4);
            }
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
        }
        {
            rt::object!(
                DispatchResponse,
                t = self.create_exception_details(try_catch, object_group, exception_details)
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn command_line_api(&self) -> Local<Object> {
        if self.m_command_line_api.is_empty() {
            rt::object!(disable_break = DisableBreakScope::construct(self.m_context.isolate()));
            self.m_command_line_api.reset_with_isolate(
                self.m_context.isolate(),
                Ptr::to(
                    &mut self
                        .m_context
                        .inspector()
                        .console()
                        .create_command_line_api(self.m_context.context(), self.m_session_id),
                ),
            );
            self.m_command_line_api.annotate_strong_retainer(GLOBAL_HANDLE_LABEL.p().cast());
        }
        self.m_command_line_api.get(self.m_context.isolate())
    }
}

impl InjectedScriptScope {
    pub unsafe fn construct(&self, session: Ptr<V8InspectorSessionImpl>) {
        self.m().vptr = Ptr::new(rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE));
        self.m().m_inspector = session.inspector();
        self.m().m_injected_script = <shared_ptr<InjectedScript>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_inspected_context = <shared_ptr<InspectedContext>>::new();
        self.m().m_handle_scope = HandleScope::new(self.m_inspector.isolate());
        self.m_try_catch.construct(self.m_inspector.isolate());
        self.m().m_context = Local::<Context>::new();
        self.m().m_command_line_api_scope =
            unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::new();
        self.m().m_ignore_exceptions_and_mute_console = false;
        self.m().m_previous_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        self.m().m_user_gesture = false;
        self.m().m_allow_eval = false;
        self.m().m_context_group_id = session.context_group_id();
        self.m().m_session_id = session.session_id();
    }

    pub unsafe fn initialize(&self, ret: Ptr<DispatchResponse>) {
        self.cleanup();
        let session = self.m_inspector.session_by_id(self.m_context_group_id, self.m_session_id);
        if session.is_null() {
            DispatchResponse::internal_error(ret);
            return;
        }
        rt::local!(response, DispatchResponse);
        self.find_injected_script(response, session);
        let _response = rt::guard(response);
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        self.m().m_context = self.m_injected_script.context().context();
        self.m_context.enter();
        if self.m_allow_eval {
            self.m_context.allow_code_generation_from_strings(true);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn install_command_line_api(&self) {
        // DCHECK(m_injectedScript && !m_context.is_empty() && !m_commandLineAPIScope.get());
        let session = self.m_inspector.session_by_id(self.m_context_group_id, self.m_session_id);
        if !matches!(session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            return;
        }
        self.m_command_line_api_scope.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<CommandLineAPIScope>()).cast::<CommandLineAPIScope>();
            p.construct(self.m_context, self.m_injected_script.command_line_api(), self.m_context.global());
            p
        });
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn ignore_exceptions_and_mute_console(&self) {
        rt::dcheck!(!self.m_ignore_exceptions_and_mute_console);
        self.m().m_ignore_exceptions_and_mute_console = true;
        self.m_inspector.client().dyn_mute_metrics(self.m_context_group_id);
        self.m_inspector.mute_exceptions(self.m_context_group_id);
        self.m().m_previous_pause_on_exceptions_state =
            self.set_pause_on_exceptions_state(ExceptionBreakState::NoBreakOnException);
    }

    pub unsafe fn set_pause_on_exceptions_state(&self, new_state: ExceptionBreakState) -> ExceptionBreakState {
        if !self.m_inspector.debugger().enabled() {
            return new_state;
        }
        let present_state = self.m_inspector.debugger().get_pause_on_exceptions_state();
        if present_state != new_state {
            self.m_inspector.debugger().set_pause_on_exceptions_state(new_state);
        }
        present_state
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pretend_user_gesture(&self) {
        rt::dcheck!(!self.m_user_gesture);
        self.m().m_user_gesture = true;
        self.m_inspector.client().dyn_begin_user_gesture();
    }

    pub unsafe fn allow_code_generation_from_strings(&self) {
        rt::dcheck!(!self.m_allow_eval);
        if self.m_context.is_code_generation_from_strings_allowed() {
            return;
        }
        self.m().m_allow_eval = true;
        self.m_context.allow_code_generation_from_strings(true);
    }

    pub unsafe fn set_try_catch_verbose(&self) { self.m_try_catch.set_verbose(true); }

    pub unsafe fn cleanup(&self) {
        self.m_command_line_api_scope.reset::<(), (), (), ()>(Ptr::null());
        if !self.m_context.base.is_empty() {
            if self.m_allow_eval {
                self.m_context.allow_code_generation_from_strings(false);
            }
            self.m_context.exit();
            self.m_context.base.clear();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE));
        if self.m_try_catch.has_terminated() {
            self.m_inspector.debugger().report_termination();
        }
        if self.m_ignore_exceptions_and_mute_console {
            self.set_pause_on_exceptions_state(self.m_previous_pause_on_exceptions_state);
            self.m_inspector.client().dyn_unmute_metrics(self.m_context_group_id);
            self.m_inspector.unmute_exceptions(self.m_context_group_id);
        }
        if self.m_user_gesture {
            self.m_inspector.client().dyn_end_user_gesture();
        }
        self.cleanup();
        self.m_command_line_api_scope.destroy::<(), (), (), ()>();
        self.m_try_catch.destroy();
        self.m_handle_scope.destroy();
        self.m_inspected_context.destroy();
        self.m_injected_script.destroy();
    }
}

impl InjectedScriptContextScope {
    pub unsafe fn construct(&self, session: Ptr<V8InspectorSessionImpl>, execution_context_id: i32) {
        InjectedScriptScope::construct(self, session);
        self.m().vptr = Ptr::new(rt::table!(INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE));
        self.m().m_execution_context_id = execution_context_id;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE));
        InjectedScriptScope::destroy(self);
    }

    pub unsafe fn find_injected_script(&self, ret: Ptr<DispatchResponse>, session: Ptr<V8InspectorSessionImpl>) {
        session.find_injected_script(
            ret,
            self.m_execution_context_id,
            self.m_injected_script.p(),
            self.m_inspected_context.p(),
        );
    }
}

impl ObjectScope {
    pub unsafe fn construct(&self, session: Ptr<V8InspectorSessionImpl>, remote_object_id: Ptr<String16>) {
        InjectedScriptScope::construct(self, session);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_SCOPE_VTABLE));
        self.m().m_remote_object_id = String16::new_copy(remote_object_id);
        self.m().m_object_group_name = String16::new();
        self.m().m_object = Local::<Value>::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OBJECT_SCOPE_VTABLE));
        self.m_object_group_name.destroy();
        self.m_remote_object_id.destroy();
        InjectedScriptScope::destroy(self);
    }

    pub unsafe fn find_injected_script(&self, ret: Ptr<DispatchResponse>, session: Ptr<V8InspectorSessionImpl>) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(self.m_remote_object_id.p(), remote_id.p()));
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = session.find_injected_script_remote_object_id_base(
                    remote_id.get().cast(),
                    injected_script.p(),
                    self.m_inspected_context.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        {
            rt::object!(String16, t = injected_script.object_group_name(remote_id.deref()));
            self.m_object_group_name.assign_move(t);
        }
        {
            rt::object!(DispatchResponse, t = injected_script.find_object(remote_id.deref(), self.m_object.p()));
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        self.m_injected_script.assign(injected_script);
        DispatchResponse::success(ret);
    }
}

impl CallFrameScope {
    pub unsafe fn construct(&self, session: Ptr<V8InspectorSessionImpl>, remote_object_id: Ptr<String16>) {
        InjectedScriptScope::construct(self, session);
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_SCOPE_VTABLE));
        self.m().m_remote_call_frame_id = String16::new_copy(remote_object_id);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_SCOPE_VTABLE));
        self.m_remote_call_frame_id.destroy();
        InjectedScriptScope::destroy(self);
    }

    pub unsafe fn find_injected_script(&self, ret: Ptr<DispatchResponse>, session: Ptr<V8InspectorSessionImpl>) {
        rt::scoped!(unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>>, remote_id = unique_ptr::<RemoteCallFrameId, default_delete<RemoteCallFrameId>>::new());
        rt::object!(
            DispatchResponse,
            response = RemoteCallFrameId::parse(self.m_remote_call_frame_id.p(), remote_id.p())
        );
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        self.m().m_frame_ordinal = remote_id.frame_ordinal() as usize;
        session.find_injected_script_remote_object_id_base(
            ret,
            remote_id.get().cast(),
            self.m_injected_script.p(),
            self.m_inspected_context.p(),
        );
    }
}

impl InjectedScript {
    pub unsafe fn isolate_id(&self) -> usize {
        let session = self.m_context.inspector().session_by_id(self.m_context.context_group_id(), self.m_session_id);
        if !session.is_null() { session.isolate_id() } else { 0 }
    }

    pub unsafe fn bind_object(&self, ret: Ptr<String16>, value: Local<Value>, group_name: Ptr<String16>) {
        if self.m_last_bound_object_id <= 0 {
            self.m().m_last_bound_object_id = 1;
        }
        let id = self.m_last_bound_object_id;
        self.m().m_last_bound_object_id = id.wrapping_add(1);
        self.m_id_to_wrapped_object.index_copy(id.p()).reset_with_isolate(self.m_context.isolate(), value.p());
        self.m_id_to_wrapped_object.index_copy(id.p()).annotate_strong_retainer(GLOBAL_HANDLE_LABEL.p().cast());
        if !group_name.is_empty() && id > 0 {
            self.m_id_to_object_group_name.index_copy(id.p()).assign(group_name);
            self.m_name_to_object_group.index_copy(group_name).push_back_copy(id);
        }
        RemoteObjectId::serialize(ret, self.isolate_id(), self.m_context.context_id(), id);
    }

    pub unsafe fn bind_remote_object_if_needed(
        ret: Ptr<DispatchResponse>,
        session_id: i32,
        context: Local<Context>,
        value: Local<Value>,
        group_name: Ptr<String16>,
        remote_object: Ptr<RemoteObject>,
    ) {
        if remote_object.is_null() {
            DispatchResponse::success(ret);
            return;
        }
        if remote_object.has_value() {
            DispatchResponse::success(ret);
            return;
        }
        if remote_object.has_unserializable_value() {
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::object!(String16, t = remote_object.get_type());
            rt::temp!(t_2, String16);
            (*t).ne({
                t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
                t_2.live()
            })
        } {
            let isolate = Isolate::get_current();
            let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
            rt::scoped!(
                shared_ptr<InspectedContext>,
                inspected_context = inspector.get_context(InspectedContext::context_id_with_context(context))
            );
            rt::scoped!(
                shared_ptr<Self>,
                injected_script = if inspected_context.to_bool() {
                    inspected_context.get_injected_script(session_id)
                } else {
                    <shared_ptr<Self>>::from_ptrrtcvoid(Ptr::null())
                }
            );
            if !injected_script.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Cannot find context with specified id".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            rt::object!(String16, t = injected_script.bind_object(value, group_name));
            remote_object.set_object_id(t);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn unbind_object(&self, id: i32) {
        self.m_id_to_wrapped_object.erase_value_2(id.p());
        self.m_id_to_object_group_name.erase_value_2(id.p());
    }
}

impl PromiseHandlerTracker {
    pub unsafe fn construct(&self) {
        self.m_promise_handlers.construct();
        self.m().m_last_used_id = 1;
    }

    pub unsafe fn destroy(&self) {
        self.discard_all();
        self.m_promise_handlers.destroy();
    }

    pub unsafe fn create(
        &self,
        args: Ptr<Ptr<V8InspectorSessionImpl>>,
        args_2: Ptr<i32>,
        args_3: Ptr<String16>,
        args_4: Ptr<unique_ptr<WrapOptions, default_delete<WrapOptions>>>,
        args_5: Ptr<bool>,
        args_6: Ptr<weak_ptr<EvaluateCallback>>,
        args_7: Ptr<Local<Promise>>,
    ) -> isize {
        let v = self.m_last_used_id;
        self.m().m_last_used_id = v.wrapping_add(1);
        let mut id = v;
        let mut handler = rt::new_at(
            rt::operator_new(size_of::<ProtocolPromiseHandler>()).cast::<ProtocolPromiseHandler>(),
            ProtocolPromiseHandler::new(
                *args,
                *args_2,
                args_3,
                unique_ptr::new_move(args_4),
                *args_5,
                weak_ptr::new_copy(*args_6),
                *args_7,
            ),
        );
        self.m_promise_handlers.emplace::<Ptr<isize>, Ptr<Ptr<ProtocolPromiseHandler>>, _, __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>, allocator<__tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>>>(id.p(), handler.p());
        id
    }

    pub unsafe fn discard(&self, id: isize, reason: DiscardReason) {
        let iter = self.m_promise_handlers.find_mut(id.p());
        let _cmp = cmp_ne_impl(iter, self.m_promise_handlers.end_mut());
        rt::check!(_cmp, v8_fatal, c"iter != m_promiseHandlers.end()");
        let handler = iter.arrow().second.get();
        match reason {
            DiscardReason::PromiseCollected => {
                rt::scoped!(string, t = string::with_value(c"Promise was collected".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                self.send_failure(handler, t_2);
            }
            DiscardReason::TearDown => {
                rt::scoped!(
                    string,
                    t = string::with_value(c"Tearing down inspector/session/context".p(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                self.send_failure(handler, t_2);
            }
            DiscardReason::Fulfilled => {
                // Do nothing.
            }
        }
        self.m_promise_handlers.erase_value_2(id.p());
    }

    pub unsafe fn get(&self, id: isize) -> Ptr<ProtocolPromiseHandler> {
        let iter = self.m_promise_handlers.find(id.p());
        if eq_tree_const_iterator(iter, self.m_promise_handlers.end()) {
            return Ptr::null();
        }
        iter.arrow().second.get()
    }

    pub unsafe fn make_weak_for_context(&self, execution_context_id: i32) {
        let begin = self.m_promise_handlers.begin_mut();
        let end = self.m_promise_handlers.end_mut();
        while ne(begin, end) {
            let parts = begin.deref();
            let id = parts.first.p();
            let handler = parts.second.p();
            if handler.m_execution_context_id == execution_context_id {
                handler.make_weak(*id);
            }
            begin.inc();
        }
    }

    pub unsafe fn make_weak_for_object_group(&self, session_id: i32, object_group: Ptr<String16>) {
        let begin = self.m_promise_handlers.begin_mut();
        let end = self.m_promise_handlers.end_mut();
        while ne(begin, end) {
            let parts = begin.deref();
            let id = parts.first.p();
            let handler = parts.second.p();
            if handler.m_session_id == session_id && handler.m_object_group.eq(object_group) {
                handler.make_weak(*id);
            }
            begin.inc();
        }
    }

    pub unsafe fn make_weak_for_session(&self, session_id: i32) {
        let begin = self.m_promise_handlers.begin_mut();
        let end = self.m_promise_handlers.end_mut();
        while ne(begin, end) {
            let parts = begin.deref();
            let id = parts.first.p();
            let handler = parts.second.p();
            if handler.m_session_id == session_id {
                handler.make_weak(*id);
            }
            begin.inc();
        }
    }

    pub unsafe fn send_failure(&self, handler: Ptr<ProtocolPromiseHandler>, response: Ptr<DispatchResponse>) {
        let inspector = handler.m_inspector;
        let session = inspector.session_by_id(handler.m_context_group_id, handler.m_session_id);
        if session.is_null() {
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(session, handler.m_execution_context_id));
        rt::object!(DispatchResponse, res = scope.initialize());
        if !res.is_success() {
            return;
        }
        EvaluateCallback::send_failure_evaluate_callback(
            weak_ptr::new_copy(handler.m_callback),
            scope.injected_script(),
            response,
        );
    }

    pub unsafe fn discard_all(&self) {
        while !self.m_promise_handlers.empty() {
            self.discard(self.m_promise_handlers.begin_mut().arrow().first, DiscardReason::TearDown);
        }
        check!(self.m_promise_handlers.empty(), c"m_promiseHandlers.empty()");
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/injected_script.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
