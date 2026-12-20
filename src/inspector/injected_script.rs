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

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, CustomPreview, DeepSerializedValue, DeepSerializedValueBuilder, ExceptionDetails,
    ExceptionDetailsBuilder, InternalPropertyDescriptor, InternalPropertyDescriptorBuilder, ObjectPreview,
    PrivatePropertyDescriptor, PrivatePropertyDescriptorBuilder, PropertyDescriptor, PropertyDescriptorBuilder,
    PropertyPreview, REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::ClientTrustLevel;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{NewStringType, Number, String, undefined};
use crate::include::v8_promise::{Promise, PromiseResolver};
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::unordered_map;
use crate::lib::hash_table::{HashConstIteratorEvaluateCallback, __hash_node, eq_hash_const_iterator};
use crate::lib::map::{
    MapConstIteratorProtocolPromiseHandler, MapIteratorProtocolPromiseHandler, MapProtocolPromiseHandler,
    eq_tree_const_iterator, ne,
};
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::OptionalSideEffectCheckScope;
use crate::lib::string::string;
use crate::lib::tree::{__tree_iterator, __tree_node};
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
use crate::src::base::logging::{check, cmp_ne_impl_2, v8_fatal};
use crate::src::common::globals::MAX_INT;
use crate::src::copies::base::logging::cmp_eq_impl_isize_2;
use crate::src::debug::debug_interface::{
    DisableBreakScope, ExceptionBreakState, SideEffectCheckScope, get_inspector, get_message_from_promise,
};
use crate::src::inspector::custom_preview::{CustomPreviewBudget, MAX_CUSTOM_PREVIEW_DEPTH, generate_custom_preview};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteCallFrameId, RemoteObjectId, RemoteObjectIdBase};
use crate::src::inspector::string_16::{String16, add};
use crate::src::inspector::string_util::{to_protocol_string, to_v8_string};
use crate::src::inspector::v8_console::{CommandLineAPIScope, V8Console};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapMode, WrapOptions, WrapSerializationOptions};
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
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::V8InspectorClient;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallback {
    pub vptr: *const rt::Table,
}

impl EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(EVALUATE_CALLBACK_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn send_success(
        this: *mut Self,
        result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        ((**(this as *const *const EvaluateCallbackVtable)).send_success)(
            this,
            rt::same_bytes(result),
            rt::same_bytes(exception_details),
        )
    }

    #[inline(always)]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        ((**(this as *const *const EvaluateCallbackVtable)).send_failure)(this, response)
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
    type_info: std::ptr::null(),
    slots: EvaluateCallbackVtable {
        destroy: EvaluateCallback::destroy,
        delete: |p0| unsafe {
            EvaluateCallback::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_success: |p0, p1, p2| rt::pure_virtual(),
        send_failure: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InjectedScript {
    pub m_context: *mut InspectedContext,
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
    pub vptr: *const rt::Table,
    pub m_inspector: *mut V8InspectorImpl,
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
    pub unsafe fn context(this: *const Self) -> Local<Context> { (*this).m_context }

    #[inline]
    pub unsafe fn injected_script(this: *const Self) -> *mut InjectedScript { (*this).m_injected_script.get() }

    #[inline]
    pub unsafe fn try_catch(this: *const Self) -> *const TryCatch { &raw const (*this).m_try_catch }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }

    #[inline(always)]
    pub unsafe fn find_injected_script(ret: *mut DispatchResponse, this: *mut Self, p1: *mut V8InspectorSessionImpl) {
        ((**(this as *const *const InjectedScriptScopeVtable)).find_injected_script)(ret, this, p1)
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
    pub vptr: *const rt::Table,
    pub m_inspector: *mut V8InspectorImpl,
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
    unsafe fn destroy(this: *mut InjectedScriptContextScope) { InjectedScriptContextScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectScope {
    pub base: InjectedScriptScope,
    pub m_remote_object_id: String16,
    pub m_object_group_name: String16,
    pub m_object: Local<Value>,
}

impl ObjectScope {
    #[inline]
    pub unsafe fn object_group_name(this: *const Self) -> *const String16 { &raw const (*this).m_object_group_name }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Local<Value> { (*this).m_object }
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
    unsafe fn destroy(this: *mut ObjectScope) { ObjectScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameScope {
    pub base: InjectedScriptScope,
    pub m_remote_call_frame_id: String16,
    pub m_frame_ordinal: usize,
}

impl CallFrameScope {
    #[inline]
    pub unsafe fn frame_ordinal(this: *const Self) -> usize { (*this).m_frame_ordinal }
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
    unsafe fn destroy(this: *mut CallFrameScope) { CallFrameScope::destroy(this) }
}

impl InjectedScript {
    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut InspectedContext { (*this).m_context }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).m_session_id }
}

pub static INJECTED_SCRIPT_SCOPE_VTABLE: rt::Const<(rt::VTable<InjectedScriptScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScriptScopeVtable {
            destroy: InjectedScriptScope::destroy,
            delete: |p0| unsafe {
                InjectedScriptScope::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            find_injected_script: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE: rt::Const<(rt::VTable<InjectedScriptContextScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InjectedScriptContextScopeVtable {
            destroy: InjectedScriptContextScope::destroy,
            delete: |p0| unsafe {
                InjectedScriptContextScope::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            find_injected_script: InjectedScriptContextScope::find_injected_script,
        },
    },));

pub static OBJECT_SCOPE_VTABLE: rt::Const<(rt::VTable<ObjectScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectScopeVtable {
        destroy: ObjectScope::destroy,
        delete: |p0| unsafe {
            ObjectScope::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        find_injected_script: ObjectScope::find_injected_script,
    },
},));

pub static CALL_FRAME_SCOPE_VTABLE: rt::Const<(rt::VTable<CallFrameScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallFrameScopeVtable {
        destroy: CallFrameScope::destroy,
        delete: |p0| unsafe {
            CallFrameScope::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        find_injected_script: CallFrameScope::find_injected_script,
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

pub unsafe fn is_resolvable_number_like(query: *mut String16) -> bool {
    rt::temp!(t, String16);
    rt::temp!(t_2, String16);
    rt::temp!(t_3, String16);
    String16::construct_from_str(t.p(), c"Infinity".as_ptr());
    String16::eq(query, t.live())
        || String16::eq(query, {
            String16::construct_from_str(t_2.p(), c"-Infinity".as_ptr());
            t_2.live()
        })
        || String16::eq(query, {
            String16::construct_from_str(t_3.p(), c"NaN".as_ptr());
            t_3.live()
        })
}

impl EvaluateCallback {
    pub unsafe fn send_success_evaluate_callback(
        mut callback: weak_ptr<Self>,
        injected_script: *mut InjectedScript,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::scoped!(shared_ptr<Self>, cb = weak_ptr::<Self>::lock(&raw const callback));
        if !cb.to_bool() {
            return;
        }
        InjectedScript::delete_evaluate_callback(injected_script, <shared_ptr<Self>>::new_copy(cb));
        let _cmp = cmp_eq_impl_isize_2(cb.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"cb.use_count() == 1");
        Self::send_success(
            cb.arrow(),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut result),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
    }

    pub unsafe fn send_failure_evaluate_callback(
        mut callback: weak_ptr<Self>,
        injected_script: *mut InjectedScript,
        response: *const DispatchResponse,
    ) {
        let _callback = rt::guard(&raw mut callback);
        rt::scoped!(shared_ptr<Self>, cb = weak_ptr::<Self>::lock(&raw const callback));
        if !cb.to_bool() {
            return;
        }
        InjectedScript::delete_evaluate_callback(injected_script, <shared_ptr<Self>>::new_copy(cb));
        let _cmp = cmp_eq_impl_isize_2(cb.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"cb.use_count() == 1");
        Self::send_failure(cb.arrow(), response);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolPromiseHandler {
    pub m_inspector: *mut V8InspectorImpl,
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
    pub unsafe fn destroy(this: *mut Self) {
        Global::<Promise>::destroy(&raw mut (*this).m_evaluation_result);
        weak_ptr::<EvaluateCallback>::destroy(&raw mut (*this).m_callback);
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::destroy_2::<()>(&raw mut (*this).m_wrap_options);
        String16::destroy(&raw mut (*this).m_object_group);
    }
}

rt::forward!(ProtocolPromiseHandler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ProtocolPromiseHandler {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn add(
        mut session: *mut V8InspectorSessionImpl,
        context: Local<Context>,
        value: Local<Value>,
        mut execution_context_id: i32,
        object_group: *const String16,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        mut repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        rt::object!(scope = InjectedScriptContextScope::construct(session, execution_context_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            return;
        }
        let mut resolver = Local::<PromiseResolver>::new();
        let mut promise: Local<Promise> = if Value::is_promise(Local::<Value>::arrow(&raw const value)) {
            // If value is a promise, we can chain the handlers directly onto `value`.
            value.as_promise()
        } else {
            // Otherwise we do `Promise.resolve(value)`.
            check!(!repl_mode, c"!replMode");
            if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(context), &raw mut resolver) {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateCallback::send_failure_evaluate_callback(
                        weak_ptr::<EvaluateCallback>::new_copy(callback),
                        InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                        {
                            DispatchResponse::internal_error(t.p());
                            t.live()
                        },
                    );
                }
                return;
            }
            if !PromiseResolver::resolve(Local::<PromiseResolver>::arrow(&raw const resolver), context, value)
                .from_maybe(&false)
            {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateCallback::send_failure_evaluate_callback(
                        weak_ptr::<EvaluateCallback>::new_copy(callback),
                        InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                        {
                            DispatchResponse::internal_error(t.p());
                            t.live()
                        },
                    );
                }
                return;
            }
            PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver))
        };
        let inspector = V8InspectorSessionImpl::inspector(session);
        let handler_id = PromiseHandlerTracker::create(
            V8InspectorImpl::promise_handler_tracker(inspector),
            &raw mut session,
            &raw mut execution_context_id,
            object_group,
            &raw mut wrap_options,
            &raw mut repl_mode,
            &raw mut callback,
            &raw mut promise,
        );
        let data = Number::make_f64(V8InspectorImpl::isolate(inspector), handler_id as f64);
        let then_callback_function = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(Self::then_callback),
            Local::<Data>::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ));
        let catch_callback_function = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            context,
            Some(Self::catch_callback),
            Local::<Data>::from_local_number(data),
            0,
            ConstructorBehavior::Throw,
            SideEffectType::HasSideEffect,
        ));
        if Promise::then_with_on_rejected(
            Local::<Promise>::arrow(&raw const promise),
            context,
            then_callback_function,
            catch_callback_function,
        )
        .is_empty()
        {
            // Re-initialize after returning from JS.
            rt::object!(
                DispatchResponse,
                new_response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope)
            );
            if !DispatchResponse::is_success(new_response) {
                return;
            }
            {
                rt::temp!(t, DispatchResponse);
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy(callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    {
                        DispatchResponse::internal_error(t.p());
                        t.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn get_dot_repl_result_string(isolate: *mut Isolate) -> Local<String> {
        // TODO(szuend): Cache the string in a v8::Persistent handle.
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
            isolate,
            c".repl_result".as_ptr() as *const u8,
            NewStringType::Normal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn then_callback(info: *const FunctionCallbackInfo<Value>) {
        let handler_id: isize = rt::f64_to_isize(Number::value(Local::<Number>::arrow(
            &FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_number(),
        )));
        let handler_tracker = V8InspectorImpl::promise_handler_tracker(get_inspector(
            FunctionCallbackInfo::<Value>::get_isolate(info),
        ) as *mut V8InspectorImpl);
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = PromiseHandlerTracker::get(handler_tracker, handler_id);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> = if FunctionCallbackInfo::<Value>::length(info) > 0 {
            FunctionCallbackInfo::<Value>::index(info, 0)
        } else {
            undefined(FunctionCallbackInfo::<Value>::get_isolate(info)).as_value()
        };
        Self::then_callback_local(handler, value);
        PromiseHandlerTracker::discard(handler_tracker, handler_id, DiscardReason::Fulfilled);
    }

    #[inline]
    pub unsafe fn catch_callback(info: *const FunctionCallbackInfo<Value>) {
        let handler_id: isize = rt::f64_to_isize(Number::value(Local::<Number>::arrow(
            &FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_number(),
        )));
        let handler_tracker = V8InspectorImpl::promise_handler_tracker(get_inspector(
            FunctionCallbackInfo::<Value>::get_isolate(info),
        ) as *mut V8InspectorImpl);
        // We currently store the handlers with the inspector. In rare cases the
        // inspector dies (discarding the handler) with the micro task queue
        // running after. Don't do anything in that case.
        let handler = PromiseHandlerTracker::get(handler_tracker, handler_id);
        if handler.is_null() {
            return;
        }
        let value: Local<Value> = if FunctionCallbackInfo::<Value>::length(info) > 0 {
            FunctionCallbackInfo::<Value>::index(info, 0)
        } else {
            undefined(FunctionCallbackInfo::<Value>::get_isolate(info)).as_value()
        };
        Self::catch_callback_local(handler, value);
        PromiseHandlerTracker::discard(handler_tracker, handler_id, DiscardReason::Fulfilled);
    }

    #[inline]
    pub unsafe fn new(
        session: *mut V8InspectorSessionImpl,
        execution_context_id: i32,
        object_group: *const String16,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
        evaluation_result: Local<Promise>,
    ) -> Self {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            m_inspector: V8InspectorSessionImpl::inspector(session),
            m_session_id: V8InspectorSessionImpl::session_id(session),
            m_context_group_id: V8InspectorSessionImpl::context_group_id(session),
            m_execution_context_id: execution_context_id,
            m_object_group: String16::new_copy(object_group),
            m_wrap_options: unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
            m_repl_mode: repl_mode,
            m_is_active: false,
            m_callback: weak_ptr::<EvaluateCallback>::new_move(&raw mut callback),
            m_evaluation_result: rt::room!(Global<Promise>),
        };
        this.m_evaluation_result =
            Global::<Promise>::with_isolate(V8InspectorImpl::isolate(this.m_inspector), evaluation_result);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn make_weak(this: *mut Self, id: isize) {
        if (*this).m_is_active
            || (*this).m_evaluation_result.base.base.is_empty()
            || PersistentBase::<Promise>::is_weak(&raw const (*this).m_evaluation_result.base)
        {
            return;
        }
        PersistentBase::<Promise>::set_weak_with_parameter::<isize>(
            &raw mut (*this).m_evaluation_result.base,
            id as usize as *mut isize,
            Some(Self::cleanup),
            WeakCallbackType::Parameter,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn cleanup(data: *const WeakCallbackInfo<isize>) {
        let id = <WeakCallbackInfo<isize>>::get_parameter(data) as usize as isize;
        let handler_tracker = V8InspectorImpl::promise_handler_tracker(get_inspector(
            <WeakCallbackInfo<isize>>::get_isolate(data),
        ) as *mut V8InspectorImpl);
        // {discard} deletes the {ProtocolPromiseHandler} which resets the handle.
        PromiseHandlerTracker::discard(handler_tracker, id, DiscardReason::PromiseCollected);
    }

    #[inline]
    pub unsafe fn then_callback_local(this: *mut Self, value: Local<Value>) {
        (*this).m_is_active = true;
        // We don't need the m_evaluationResult in the `thenCallback`, but we also
        // don't want `cleanup` running in case we re-enter JS.
        PersistentBase::<Promise>::reset(&raw mut (*this).m_evaluation_result.base);
        let session =
            V8InspectorImpl::session_by_id((*this).m_inspector, (*this).m_context_group_id, (*this).m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, (*this).m_execution_context_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            return;
        }
        // In REPL mode the result is additionally wrapped in an object.
        // The evaluation result can be found at ".repl_result".
        let mut result = value;
        if (*this).m_repl_mode {
            let mut object = Local::<Object>::new();
            if !MaybeLocal::<Object>::to_local(
                &Value::to_object(
                    Local::<Value>::arrow(&raw const result),
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                ),
                &raw mut object,
            ) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
            let name = Self::get_dot_repl_result_string(V8InspectorImpl::isolate((*this).m_inspector));
            if !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const object),
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    Local::<Value>::from_local(name),
                ),
                &raw mut result,
            ) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        // throwOnSideEffect
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::wrap_evaluate_result(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                MaybeLocal::<Value>::from_local(result),
                InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                &raw const (*this).m_object_group,
                (*this).m_wrap_options.deref(),
                false,
                &raw mut wrapped_value,
                &raw mut exception_details,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_value),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn catch_callback_local(this: *mut Self, result: Local<Value>) {
        (*this).m_is_active = true;
        // Hold strongly onto m_evaluationResult now to prevent `cleanup` from
        // running in case any code below triggers GC.
        if PersistentBase::<Promise>::is_weak(&raw const (*this).m_evaluation_result.base) {
            PersistentBase::<Promise>::clear_weak(&raw mut (*this).m_evaluation_result.base);
        }
        let session =
            V8InspectorImpl::session_by_id((*this).m_inspector, (*this).m_context_group_id, (*this).m_session_id);
        if session.is_null() {
            return;
        }
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session));
        rt::object!(scope = InjectedScriptContextScope::construct(session, (*this).m_execution_context_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::wrap_object(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                result,
                &raw const (*this).m_object_group,
                (*this).m_wrap_options.deref(),
                &raw mut wrapped_value,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        let isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector(session));
        let maybe_message: MaybeLocal<Message> = if (*this).m_evaluation_result.base.base.is_empty() {
            MaybeLocal::<Message>::new()
        } else {
            get_message_from_promise(PersistentBase::<Promise>::get(
                &raw const (*this).m_evaluation_result.base,
                isolate,
            ))
        };
        let mut message = Local::<Message>::new();
        // In case a MessageObject was attached to the rejected promise, we
        // construct the exception details from the message object. Otherwise
        // we try to capture a fresh stack trace.
        if MaybeLocal::<Message>::to_local(&raw const maybe_message, &raw mut message) {
            let exception = result;
            V8InspectorClient::dyn_dispatch_error(
                V8InspectorImpl::client(V8InspectorSessionImpl::inspector(session)),
                InjectedScriptScope::context(scope as *const InjectedScriptScope),
                message,
                exception,
            );
            rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
            {
                rt::temp!(t, DispatchResponse);
                InjectedScript::create_exception_details_message(
                    t.p(),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    message,
                    exception,
                    &raw const (*this).m_object_group,
                    &raw mut exception_details,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
            EvaluateCallback::send_success_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_value),
                unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
            );
            return;
        }
        rt::scoped!(String16, message_string = String16::new());
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new());
        if Value::is_native_error(Local::<Value>::arrow(&raw const result)) {
            let mut detail = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Value::to_detail_string(
                    Local::<Value>::arrow(&raw const result),
                    Isolate::get_current_context(isolate),
                ),
                &raw mut detail,
            ) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    add(t_2.p(), c" ".as_ptr(), {
                        to_protocol_string(t.p(), isolate, detail);
                        t.live()
                    });
                    String16::assign_move(&raw mut message_string, t_2.live());
                }
            }
            let stack_trace = Exception::get_stack_trace(result);
            if !stack_trace.base.base.is_empty() {
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move::<(), (), ()>(
                    &raw mut stack,
                    &mut rt::scoped(V8Debugger::create_stack_trace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        stack_trace,
                    ))
                    .0,
                );
            }
        }
        if !stack.to_bool() {
            unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move::<(), (), ()>(
                &raw mut stack,
                &mut rt::scoped(V8Debugger::capture_stack_trace(V8InspectorImpl::debugger((*this).m_inspector), true))
                    .0,
            );
        }
        // REPL mode implicitly handles the script like an async function.
        // Do not prepend the '(in promise)' prefix for these exceptions since that
        // would be confusing for the user. The stringified error is part of the
        // exception and does not need to be added in REPL mode, otherwise it would
        // be printed twice.
        let mut exception_details_text = rt::room!(String16);
        if (*this).m_repl_mode {
            String16::construct_from_str(&raw mut exception_details_text, c"Uncaught".as_ptr());
        } else {
            add(&raw mut exception_details_text, c"Uncaught (in promise)".as_ptr(), &raw const message_string);
        }
        let _exception_details_text = rt::guard(&raw mut exception_details_text);
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(ExceptionDetailsBuilder::<6>::set_line_number(ExceptionDetailsBuilder::<2>::set_text(ExceptionDetailsBuilder::<0>::set_exception_id(&mut rt::scoped(ExceptionDetails::create()).0, V8InspectorImpl::next_exception_id((*this).m_inspector) as i32), &raw const exception_details_text), if stack.to_bool() && !V8StackTraceImpl::is_empty(stack.arrow()) { V8StackTraceImpl::top_line_number(stack.arrow()) } else { 0 }), if stack.to_bool() && !V8StackTraceImpl::is_empty(stack.arrow()) { V8StackTraceImpl::top_column_number(stack.arrow()) } else { 0 })));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::add_exception_to_details(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                result,
                exception_details.get(),
                &raw const (*this).m_object_group,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallback::send_failure_evaluate_callback(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        if stack.to_bool() {
            ExceptionDetails::set_stack_trace(
                exception_details.arrow(),
                V8StackTraceImpl::build_inspector_object_impl(
                    stack.arrow(),
                    V8InspectorImpl::debugger((*this).m_inspector),
                ),
            );
        }
        if stack.to_bool() && !V8StackTraceImpl::is_empty(stack.arrow()) {
            {
                rt::temp!(t, String16);
                ExceptionDetails::set_script_id(exception_details.arrow(), {
                    String16::from_integer(t.p(), V8StackTraceImpl::top_script_id(stack.arrow()));
                    t.live()
                });
            }
        }
        EvaluateCallback::send_success_evaluate_callback(
            weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_value),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
    }
}

impl InjectedScript {
    pub unsafe fn construct(this: *mut Self, context: *mut InspectedContext, session_id: i32) {
        (*this).m_context = context;
        (*this).m_session_id = session_id;
        (*this).m_last_evaluation_result = Global::<Value>::new();
        (*this).m_command_line_api = Global::<Object>::new();
        (*this).m_last_bound_object_id = 1;
        (*this).m_id_to_wrapped_object = UnorderedMapValueGlobal::new();
        (*this).m_id_to_object_group_name = UnorderedMapString16::new();
        (*this).m_name_to_object_group = UnorderedMapI32VectorString16::new();
        (*this).m_evaluate_callbacks = UnorderedSetEvaluateCallback::new();
        (*this).m_custom_preview_enabled = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::discard_evaluate_callbacks(this);
        UnorderedSetEvaluateCallback::destroy_2(&raw mut (*this).m_evaluate_callbacks);
        UnorderedMapI32VectorString16::destroy_6(&raw mut (*this).m_name_to_object_group);
        UnorderedMapString16::destroy_2(&raw mut (*this).m_id_to_object_group_name);
        UnorderedMapValueGlobal::destroy_2(&raw mut (*this).m_id_to_wrapped_object);
        Global::<Object>::destroy(&raw mut (*this).m_command_line_api);
        Global::<Value>::destroy(&raw mut (*this).m_last_evaluation_result);
    }
}

rt::forward!(InjectedScript as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulator {
    pub base: ValueMirrorPropertyAccumulator,
    pub m_mirrors: *mut vector<PropertyMirror, allocator<PropertyMirror>>,
}

impl PropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueMirrorPropertyAccumulator::destroy(this as *mut ValueMirrorPropertyAccumulator);
    }

    #[inline]
    pub unsafe fn new(mirrors: *mut vector<PropertyMirror, allocator<PropertyMirror>>) -> Self {
        let mut this = Self { base: ValueMirrorPropertyAccumulator::new(), m_mirrors: mirrors };
        this.base.vptr = rt::table!(PROPERTY_ACCUMULATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        vector::<PropertyMirror, allocator<PropertyMirror>>::push_back_move_6((*this).m_mirrors, mirror);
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
        type_info: std::ptr::null(),
        slots: PropertyAccumulatorVtable {
            destroy: PropertyAccumulator::destroy,
            delete: |p0| unsafe {
                PropertyAccumulator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add: PropertyAccumulator::add,
        },
    },));

impl InjectedScript {
    pub unsafe fn get_properties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object: Local<Object>,
        group_name: *const String16,
        own_properties: bool,
        accessor_properties_only: bool,
        non_indexed_properties_only: bool,
        wrap_options: *const WrapOptions,
        properties: *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
        exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _handles = rt::scoped(HandleScope::new(InspectedContext::isolate((*this).m_context)));
        let context = InspectedContext::context((*this).m_context);
        let isolate = InspectedContext::isolate((*this).m_context);
        let session_id = (*this).m_session_id;
        rt::object!(try_catch = TryCatch::construct(isolate));
        unique_ptr::<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>::assign_move_vector(
            properties,
            &mut rt::scoped(make_unique::<
                VectorPropertyDescriptor,
                unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
            >(VectorPropertyDescriptor::new()))
            .0,
        );
        rt::scoped!(vector<PropertyMirror, allocator<PropertyMirror>>, mirrors = vector::<PropertyMirror, allocator<PropertyMirror>>::new());
        let mut accumulator = PropertyAccumulator::new(&raw mut mirrors);
        if !ValueMirror::get_properties(
            context,
            object,
            own_properties,
            accessor_properties_only,
            non_indexed_properties_only,
            &raw mut accumulator as *mut ValueMirrorPropertyAccumulator,
        ) {
            if Isolate::is_execution_terminating(isolate) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
            Self::create_exception_details(ret, this, try_catch, group_name, exception_details);
            return;
        }
        for mirror in rt::each(
            vector::<PropertyMirror, allocator<PropertyMirror>>::begin_mut(&raw mut mirrors).__i,
            vector::<PropertyMirror, allocator<PropertyMirror>>::end_mut(&raw mut mirrors).__i,
        ) {
            rt::scoped!(unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>, descriptor = PropertyDescriptorBuilder::<14>::build(PropertyDescriptorBuilder::<14>::set_is_own(PropertyDescriptorBuilder::<6>::set_enumerable(PropertyDescriptorBuilder::<2>::set_configurable(PropertyDescriptorBuilder::<0>::set_name(&mut rt::scoped(PropertyDescriptor::create()).0, &raw const (*mirror).name), (*mirror).configurable), (*mirror).enumerable), (*mirror).is_own)));
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
            if (*mirror).value.to_bool() {
                rt::object!(
                    DispatchResponse,
                    response = Self::wrap_object_mirror(
                        this,
                        (*mirror).value.deref(),
                        group_name,
                        wrap_options,
                        MaybeLocal::<Value>::new(),
                        MAX_CUSTOM_PREVIEW_DEPTH,
                        std::ptr::null_mut::<CustomPreviewBudget>(),
                        &raw mut remote_object
                    )
                );
                if !DispatchResponse::is_success(response) {
                    if Isolate::is_execution_terminating(isolate) {
                        DispatchResponse::server_error(
                            ret,
                            &mut rt::scoped(string::with_s(
                                c"Execution was terminated".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        );
                        return;
                    }
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PropertyDescriptor::set_value(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
                PropertyDescriptor::set_writable(descriptor.arrow(), (*mirror).writable);
            }
            if (*mirror).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                ValueMirror::build_remote_object(
                    response,
                    (*mirror).getter.arrow(),
                    context,
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value((*mirror).getter.arrow() as *const ValueMirrorBase, isolate),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PropertyDescriptor::set_get(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                ValueMirror::build_remote_object(
                    response,
                    (*mirror).setter.arrow(),
                    context,
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value((*mirror).setter.arrow() as *const ValueMirrorBase, isolate),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PropertyDescriptor::set_set(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).symbol.to_bool() {
                rt::local!(response, DispatchResponse);
                ValueMirror::build_remote_object(
                    response,
                    (*mirror).symbol.arrow(),
                    context,
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value((*mirror).symbol.arrow() as *const ValueMirrorBase, isolate),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PropertyDescriptor::set_symbol(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).exception.to_bool() {
                rt::local!(response, DispatchResponse);
                ValueMirror::build_remote_object(
                    response,
                    (*mirror).exception.arrow(),
                    context,
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value((*mirror).exception.arrow() as *const ValueMirrorBase, isolate),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PropertyDescriptor::set_value(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
                PropertyDescriptor::set_was_thrown(descriptor.arrow(), true);
            }
            VectorPropertyDescriptor::emplace_back_10::<
                *mut unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
            >((*properties).arrow(), &raw mut descriptor);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_internal_and_private_properties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        group_name: *const String16,
        accessor_properties_only: bool,
        internal_properties: *mut unique_ptr<
            VectorInternalPropertyDescriptor,
            default_delete<VectorInternalPropertyDescriptor>,
        >,
        private_properties: *mut unique_ptr<
            VectorPrivatePropertyDescriptor,
            default_delete<VectorPrivatePropertyDescriptor>,
        >,
    ) {
        unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::assign_move_vector(internal_properties, &mut rt::scoped(make_unique::<VectorInternalPropertyDescriptor, unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>>(VectorInternalPropertyDescriptor::new())).0);
        unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::assign_move_vector(private_properties, &mut rt::scoped(make_unique::<VectorPrivatePropertyDescriptor, unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>>(VectorPrivatePropertyDescriptor::new())).0);
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            DispatchResponse::success(ret);
            return;
        }
        let value_obj = value.as_();
        let context = InspectedContext::context((*this).m_context);
        let session_id = (*this).m_session_id;
        if !accessor_properties_only {
            if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
            rt::scoped!(vector<InternalPropertyMirror, allocator<InternalPropertyMirror>>, internal_properties_wrappers = vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::new());
            ValueMirror::get_internal_properties(
                InspectedContext::context((*this).m_context),
                value_obj,
                &raw mut internal_properties_wrappers,
            );
            if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
                return;
            }
            for internal_property in rt::each(
                vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::begin_mut(
                    &raw mut internal_properties_wrappers,
                )
                .__i,
                vector::<InternalPropertyMirror, allocator<InternalPropertyMirror>>::end_mut(
                    &raw mut internal_properties_wrappers,
                )
                .__i,
            ) {
                rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    ValueMirror::build_remote_object(
                        response,
                        (*internal_property).value.arrow(),
                        InspectedContext::context((*this).m_context),
                        {
                            WrapOptions::construct_move(t_2.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                            t_2.live()
                        },
                        &raw mut remote_object,
                    );
                }
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value(
                            (*internal_property).value.arrow() as *const ValueMirrorBase,
                            Isolate::get_current(),
                        ),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                VectorInternalPropertyDescriptor::emplace_back_10::<
                    *mut unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
                >(
                    (*internal_properties).arrow(),
                    &mut rt::scoped(InternalPropertyDescriptorBuilder::<2>::build(
                        InternalPropertyDescriptorBuilder::<2>::set_value(
                            InternalPropertyDescriptorBuilder::<0>::set_name(
                                &mut rt::scoped(InternalPropertyDescriptor::create()).0,
                                &raw const (*internal_property).name,
                            ),
                            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                        ),
                    ))
                    .0,
                );
            }
        }
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        rt::object!(vector<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>, private_property_wrappers = ValueMirror::get_private_properties(context, value_obj, accessor_properties_only));
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        for private_property in rt::each(
            vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::begin_mut(private_property_wrappers).__i,
            vector::<PrivatePropertyMirror, allocator<PrivatePropertyMirror>>::end_mut(private_property_wrappers).__i,
        ) {
            rt::scoped!(unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>, descriptor = PrivatePropertyDescriptorBuilder::<2>::build(PrivatePropertyDescriptorBuilder::<0>::set_name(&mut rt::scoped(PrivatePropertyDescriptor::create()).0, &raw const (*private_property).name)));
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
            if (*private_property).value.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    ValueMirror::build_remote_object(
                        response,
                        (*private_property).value.arrow(),
                        context,
                        {
                            WrapOptions::construct_move(t_2.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                            t_2.live()
                        },
                        &raw mut remote_object,
                    );
                }
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value(
                            (*private_property).value.arrow() as *const ValueMirrorBase,
                            Isolate::get_current(),
                        ),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PrivatePropertyDescriptor::set_value(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            if (*private_property).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    ValueMirror::build_remote_object(
                        response,
                        (*private_property).getter.arrow(),
                        context,
                        {
                            WrapOptions::construct_move(t_2.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                            t_2.live()
                        },
                        &raw mut remote_object,
                    );
                }
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value(
                            (*private_property).getter.arrow() as *const ValueMirrorBase,
                            Isolate::get_current(),
                        ),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PrivatePropertyDescriptor::set_get(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            if (*private_property).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    ValueMirror::build_remote_object(
                        response,
                        (*private_property).setter.arrow(),
                        context,
                        {
                            WrapOptions::construct_move(t_2.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                            t_2.live()
                        },
                        &raw mut remote_object,
                    );
                }
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        ValueMirrorBase::v8_value(
                            (*private_property).setter.arrow() as *const ValueMirrorBase,
                            Isolate::get_current(),
                        ),
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                PrivatePropertyDescriptor::set_set(
                    descriptor.arrow(),
                    unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut remote_object),
                );
            }
            VectorPrivatePropertyDescriptor::emplace_back_10::<
                *mut unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
            >((*private_properties).arrow(), &raw mut descriptor);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object(this: *mut Self, object_id: *const String16) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(object_id, &raw mut remote_id));
        if DispatchResponse::is_success(response) {
            Self::unbind_object(this, (*remote_id.arrow()).id());
        }
    }

    pub unsafe fn wrap_object(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        group_name: *const String16,
        wrap_options: *const WrapOptions,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        Self::wrap_object_value(
            ret,
            this,
            value,
            group_name,
            wrap_options,
            MaybeLocal::<Value>::new(),
            MAX_CUSTOM_PREVIEW_DEPTH,
            std::ptr::null_mut::<CustomPreviewBudget>(),
            result,
        );
    }

    pub unsafe fn wrap_object_value(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        group_name: *const String16,
        wrap_options: *const WrapOptions,
        custom_preview_config: MaybeLocal<Value>,
        max_custom_preview_depth: i32,
        budget: *mut CustomPreviewBudget,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let context = InspectedContext::context((*this).m_context);
        rt::object!(context_scope = ContextScope::construct(context));
        let isolate = InspectedContext::isolate((*this).m_context);
        DispatchResponse::internal_error(ret);
        let _response = rt::guard(ret);
        let terminated: bool = {
            rt::object!(try_catch = TryCatch::construct(isolate));
            rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, mirror = ValueMirror::create(context, value));
            if mirror.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    Self::wrap_object_mirror(
                        t.p(),
                        this,
                        mirror.deref(),
                        group_name,
                        wrap_options,
                        custom_preview_config,
                        max_custom_preview_depth,
                        budget,
                        result,
                    );
                    DispatchResponse::assign_move(ret, t.live());
                }
            }
            TryCatch::has_terminated(try_catch)
        };
        if terminated && !Isolate::is_execution_terminating(isolate) {
            V8Debugger::report_termination(V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)));
        }
        core::mem::forget(_response);
    }

    pub unsafe fn wrap_object_mirror(
        ret: *mut DispatchResponse,
        this: *mut Self,
        mirror: *const ValueMirror,
        group_name: *const String16,
        wrap_options: *const WrapOptions,
        custom_preview_config: MaybeLocal<Value>,
        max_custom_preview_depth: i32,
        budget: *mut CustomPreviewBudget,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let custom_preview_enabled = (*this).m_custom_preview_enabled as i32;
        let session_id = (*this).m_session_id;
        let context = InspectedContext::context((*this).m_context);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(response, DispatchResponse);
        ValueMirror::build_remote_object(response, mirror, context, wrap_options, result);
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        // Building the remote object (i.e. the preview) can run JavaScript, which
        // might terminate execution. Don't call into V8 anymore in that case, since
        // the next V8 API call would clear the pending termination exception.
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let value = ValueMirrorBase::v8_value(mirror as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, DispatchResponse);
            Self::bind_remote_object_if_needed(t.p(), session_id, context, value, group_name, (*result).get());
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        if !budget.is_null() {
            let wrapper_chars: usize = {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_5, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_6, String16);
                rt::temp!(t_4, String16);
                RemoteObject::get_class_name(t_2.p(), (*result).arrow(), {
                    *t.p() = String16::new();
                    t.live()
                });
                String16::length(t_2.live())
                    .wrapping_add(String16::length({
                        RemoteObject::get_description(t_3.p(), (*result).arrow(), {
                            *t_5.p() = String16::new();
                            t_5.live()
                        });
                        t_3.live()
                    }))
                    .wrapping_add(String16::length({
                        RemoteObject::get_unserializable_value(t_4.p(), (*result).arrow(), {
                            *t_6.p() = String16::new();
                            t_6.live()
                        });
                        t_4.live()
                    }))
            };
            if !CustomPreviewBudget::take_characters(budget, wrapper_chars) {
                DispatchResponse::internal_error(ret);
                return;
            }
        }
        // Only perform custom previews if either preview is requested or we're
        // already being recursively called from generateCustomPreview() (via
        // substituteObjectTags()).
        if custom_preview_enabled != 0
            && Value::is_object(Local::<Value>::arrow(&raw const value))
            && (matches!((*wrap_options).mode, WrapMode::Preview) || !custom_preview_config.is_empty())
        {
            rt::scoped!(unique_ptr<CustomPreview, default_delete<CustomPreview>>, custom_preview = unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new());
            generate_custom_preview(
                this,
                group_name,
                value.as_(),
                custom_preview_config,
                max_custom_preview_depth,
                budget,
                &raw mut custom_preview,
            );
            // Custom formatters might terminate execution. Don't call into V8 anymore
            // in that case, since the next V8 API call would clear the pending
            // termination exception.
            if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context))
                || (!budget.is_null() && (*budget).exhausted)
            {
                DispatchResponse::internal_error(ret);
                return;
            }
            if custom_preview.to_bool() {
                RemoteObject::set_custom_preview(
                    (*result).arrow(),
                    unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new_move(&raw mut custom_preview),
                );
            }
        }
        if matches!((*wrap_options).mode, WrapMode::Deep) {
            rt::object!(duplicate_tracker = V8SerializationDuplicateTracker::construct(context));
            rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, deep_serialized_value_dict = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
            {
                rt::temp!(t, DispatchResponse);
                ValueMirror::build_deep_serialized_value(
                    t.p(),
                    mirror,
                    context,
                    (*wrap_options).serialization_options.max_depth,
                    PersistentBase::<Object>::get(
                        &raw const (*wrap_options).serialization_options.additional_parameters.base,
                        InspectedContext::isolate((*this).m_context),
                    ),
                    duplicate_tracker,
                    &raw mut deep_serialized_value_dict,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
            rt::scoped!(String16, type_ = String16::new());
            {
                rt::temp!(t, String16);
                DictionaryValue::get_string(
                    deep_serialized_value_dict.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    &raw mut type_,
                );
            }
            rt::scoped!(unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>, deep_serialized_value = DeepSerializedValueBuilder::<2>::build(DeepSerializedValueBuilder::<0>::set_type(&mut rt::scoped(DeepSerializedValue::create()).0, &raw const type_)));
            let maybe_value: *mut Protocol::Value = {
                rt::temp!(t, String16);
                DictionaryValue::get(deep_serialized_value_dict.arrow(), {
                    String16::construct_from_str(t.p(), c"value".as_ptr());
                    t.live()
                })
            };
            if !maybe_value.is_null() {
                DeepSerializedValue::set_value(deep_serialized_value.arrow(), Protocol::Value::dyn_clone(maybe_value));
            }
            let mut weak_local_object_reference: i32 = 0;
            if {
                rt::temp!(t, String16);
                DictionaryValue::get_integer(
                    deep_serialized_value_dict.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"weakLocalObjectReference".as_ptr());
                        t.live()
                    },
                    &raw mut weak_local_object_reference,
                )
            } {
                DeepSerializedValue::set_weak_local_object_reference(
                    deep_serialized_value.arrow(),
                    weak_local_object_reference,
                );
            }
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
            RemoteObject::set_deep_serialized_value(
                (*result).arrow(),
                unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::new_move(
                    &raw mut deep_serialized_value,
                ),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_table(
        this: *mut Self,
        table: Local<Object>,
        maybe_columns: MaybeLocal<Array>,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        let isolate = InspectedContext::isolate((*this).m_context);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = InspectedContext::context((*this).m_context);
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, remote_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, String16);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            Self::wrap_object(
                response,
                this,
                Local::<Value>::from_local_object(table),
                {
                    String16::construct_from_str(t.p(), c"console".as_ptr());
                    t.live()
                },
                {
                    WrapOptions::construct_move(t_2.p(), {
                        *t_3.p() = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::<Object>::new(),
                            },
                        };
                        t_3.live()
                    });
                    t_2.live()
                },
                &raw mut remote_object,
            );
        }
        let _response = rt::guard(response);
        if !remote_object.to_bool() || !DispatchResponse::is_success(response) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(unique_ptr<ValueMirror, default_delete<ValueMirror>>, mirror = ValueMirror::create(context, Local::<Value>::from_local_object(table)));
        if !mirror.to_bool() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new());
        let mut limit: i32 = 1000;
        // generatePreviewForTable
        ValueMirror::dyn_build_object_preview(
            mirror.arrow(),
            context,
            true,
            &raw mut limit,
            &raw mut limit,
            &raw mut preview,
        );
        if !preview.to_bool() || Isolate::is_execution_terminating(isolate) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(vector<String16, allocator<String16>>, selected_columns = vector::<String16, allocator<String16>>::new());
        rt::scoped!(UnorderedSetString16, column_set = UnorderedSetString16::new());
        let mut v8_columns = Local::<Array>::new();
        if MaybeLocal::<Array>::to_local(&raw const maybe_columns, &raw mut v8_columns) {
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut i: u32 = 0;
            while i < Array::length(Local::<Array>::arrow(&raw const v8_columns)) {
                let mut column = Local::<Value>::new();
                if MaybeLocal::<Value>::to_local(
                    &Object::get_u32(Local::<Array>::arrow(&raw const v8_columns) as *mut Object, context, i),
                    &raw mut column,
                ) && Value::is_string(Local::<Value>::arrow(&raw const column))
                {
                    rt::object!(String16, name = to_protocol_string(isolate, column.as_string()));
                    if eq_hash_const_iterator::<String16, String16>(
                        UnorderedSetString16::find_mut(&raw mut column_set, name),
                        UnorderedSetString16::end_mut(&raw mut column_set),
                    ) {
                        UnorderedSetString16::insert_copy_2(&raw mut column_set, name);
                        vector::<String16, allocator<String16>>::push_back_copy_3(&raw mut selected_columns, name);
                    }
                }
                if Isolate::is_execution_terminating(isolate) {
                    return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                }
                i += 1;
            }
        }
        if !vector::<String16, allocator<String16>>::empty(&raw const selected_columns) {
            let range = ObjectPreview::get_properties(preview.arrow());
            for prop in rt::each(VectorPropertyPreview::begin_mut(range).__i, VectorPropertyPreview::end_mut(range).__i)
            {
                let column_preview =
                    PropertyPreview::get_value_preview((*prop).arrow(), std::ptr::null_mut::<ObjectPreview>());
                if column_preview.is_null() {
                    continue;
                }
                // Use raw pointer here since the lifetime of each PropertyPreview is
                // ensured by columnPreview. This saves an additional clone.
                rt::scoped!(UnorderedMapPropertyPreview, column_map = UnorderedMapPropertyPreview::new());
                let range_2 = ObjectPreview::get_properties(column_preview);
                for property in
                    rt::each(VectorPropertyPreview::begin_mut(range_2).__i, VectorPropertyPreview::end_mut(range_2).__i)
                {
                    if {
                        rt::temp!(t, String16);
                        PropertyPreview::get_name(t.p(), (*property).arrow());
                        eq_hash_const_iterator::<String16, String16>(
                            UnorderedSetString16::find_mut(&raw mut column_set, t.live()),
                            UnorderedSetString16::end_mut(&raw mut column_set),
                        )
                    } {
                        continue;
                    }
                    {
                        rt::temp!(t, String16);
                        *UnorderedMapPropertyPreview::index(&raw mut column_map, {
                            PropertyPreview::get_name(t.p(), (*property).arrow());
                            t.live()
                        }) = (*property).get();
                    }
                }
                rt::scoped!(unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>, filtered = make_unique::<VectorPropertyPreview, unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>>(VectorPropertyPreview::new()));
                for column in rt::each(
                    vector::<String16, allocator<String16>>::begin_mut(&raw mut selected_columns).__i,
                    vector::<String16, allocator<String16>>::end_mut(&raw mut selected_columns).__i,
                ) {
                    if eq::<String16, *mut PropertyPreview>(
                        UnorderedMapPropertyPreview::find_mut(&raw mut column_map, column),
                        UnorderedMapPropertyPreview::end_mut(&raw mut column_map),
                    ) {
                        continue;
                    }
                    VectorPropertyPreview::push_back(
                        filtered.arrow(),
                        &mut rt::scoped(ProtocolObject::<PropertyPreview>::clone(
                            *UnorderedMapPropertyPreview::index_copy_2(&raw mut column_map, column)
                                as *const ProtocolObject<PropertyPreview>,
                        ))
                        .0,
                    );
                }
                ObjectPreview::set_properties(
                    column_preview,
                    unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::new_move(
                        &raw mut filtered,
                    ),
                );
            }
        }
        RemoteObject::set_preview(
            remote_object.arrow(),
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(&raw mut preview),
        );
        unique_ptr::new_move(&raw mut remote_object)
    }

    pub unsafe fn add_promise_callback(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        mut value: MaybeLocal<Value>,
        object_group: *const String16,
        mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        repl_mode: bool,
        mut callback: shared_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        UnorderedSetEvaluateCallback::insert_copy_2(&raw mut (*this).m_evaluate_callbacks, &raw const callback);
        // After stashing the shared_ptr in `m_evaluateCallback`, we reset `callback`.
        // `ProtocolPromiseHandler:add` can take longer than the life time of this
        // `InjectedScript` and we don't want `callback` to survive that.
        rt::scoped!(
            weak_ptr<EvaluateCallback>,
            weak_callback = weak_ptr::<EvaluateCallback>::from_shared_ptr(callback)
        );
        <shared_ptr<EvaluateCallback>>::reset(&raw mut callback);
        let _cmp = cmp_eq_impl_isize_2(weak_callback.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"weak_callback.use_count() == 1");
        if value.is_empty() {
            {
                rt::temp!(t, DispatchResponse);
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::new_copy(weak_callback),
                    this,
                    {
                        DispatchResponse::internal_error(t.p());
                        t.live()
                    },
                );
            }
            return;
        }
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                InspectedContext::context((*this).m_context),
                MicrotasksScopeType::RunMicrotasks
            )
        );
        ProtocolPromiseHandler::add(
            session,
            InspectedContext::context((*this).m_context),
            MaybeLocal::<Value>::to_local_checked(&raw mut value),
            InspectedContext::context_id((*this).m_context),
            object_group,
            unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
            repl_mode,
            weak_ptr::<EvaluateCallback>::new_copy(weak_callback),
        );
        // Do not add any code here! `this` might be invalid.
        // `ProtocolPromiseHandler::add` calls into JS which could kill this
        // `InjectedScript`.
    }

    pub unsafe fn discard_evaluate_callbacks(this: *mut Self) {
        while !UnorderedSetEvaluateCallback::empty(&raw const (*this).m_evaluate_callbacks) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                EvaluateCallback::send_failure_evaluate_callback(
                    weak_ptr::<EvaluateCallback>::from_shared_ptr(
                        *UnorderedSetEvaluateCallback::begin_mut(&raw mut (*this).m_evaluate_callbacks).deref(),
                    ),
                    this,
                    {
                        DispatchResponse::server_error(t_2.p(), {
                            *t.p() = string::with_s(
                                c"Execution context was destroyed.".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                );
            }
        }
        check!(
            UnorderedSetEvaluateCallback::empty(&raw const (*this).m_evaluate_callbacks),
            c"m_evaluateCallbacks.empty()"
        );
    }

    pub unsafe fn delete_evaluate_callback(this: *mut Self, mut callback: shared_ptr<EvaluateCallback>) {
        let _callback = rt::guard(&raw mut callback);
        let it = UnorderedSetEvaluateCallback::find_mut(&raw mut (*this).m_evaluate_callbacks, &raw const callback);
        let _cmp = cmp_ne_impl_2::<
            HashConstIteratorEvaluateCallback,
            *mut __hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>,
        >(it, UnorderedSetEvaluateCallback::end_mut(&raw mut (*this).m_evaluate_callbacks));
        rt::check!(_cmp, v8_fatal, c"it != m_evaluateCallbacks.end()");
        UnorderedSetEvaluateCallback::erase(&raw mut (*this).m_evaluate_callbacks, it);
    }

    pub unsafe fn find_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        object_id: *const RemoteObjectId,
        out_object: *mut Local<Value>,
    ) {
        let it = UnorderedMapValueGlobal::find(&raw const (*this).m_id_to_wrapped_object, &(*object_id).id());
        if unordered_map::eq_hash_const_iterator::<i32, Global<Value>>(
            it,
            UnorderedMapValueGlobal::end(&raw const (*this).m_id_to_wrapped_object),
        ) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Could not find object with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        *out_object = PersistentBase::<Value>::get(
            &raw const (*it.arrow()).second as *const PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn object_group_name(ret: *mut String16, this: *const Self, object_id: *const RemoteObjectId) {
        if (*object_id).id() <= 0 {
            *ret = String16::new();
            return;
        }
        let it = UnorderedMapString16::find(&raw const (*this).m_id_to_object_group_name, &(*object_id).id());
        *ret = if !unordered_map::eq_hash_const_iterator::<i32, String16>(
            it,
            UnorderedMapString16::end(&raw const (*this).m_id_to_object_group_name),
        ) {
            String16::new_copy(&raw const (*it.arrow()).second)
        } else {
            String16::new()
        };
    }

    pub unsafe fn release_object_group(this: *mut Self, object_group: *const String16) {
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"console".as_ptr());
            String16::eq(object_group, t.live())
        } {
            PersistentBase::<Value>::reset(&raw mut (*this).m_last_evaluation_result.base);
        }
        if String16::is_empty(object_group) {
            return;
        }
        let it = UnorderedMapI32VectorString16::find_mut(&raw mut (*this).m_name_to_object_group, object_group);
        if eq::<String16, vector<i32, allocator<i32>>>(
            it,
            UnorderedMapI32VectorString16::end_mut(&raw mut (*this).m_name_to_object_group),
        ) {
            return;
        }
        let range = &raw mut (*it.arrow()).second;
        for id in rt::values(
            vector::<i32, allocator<i32>>::begin_mut(range).__i,
            vector::<i32, allocator<i32>>::end_mut(range).__i,
        ) {
            Self::unbind_object(this, id);
        }
        UnorderedMapI32VectorString16::erase(&raw mut (*this).m_name_to_object_group, it);
    }

    pub unsafe fn set_custom_object_formatter_enabled(this: *mut Self, enabled: bool) {
        (*this).m_custom_preview_enabled = enabled;
    }

    pub unsafe fn last_evaluation_result(this: *const Self) -> Local<Value> {
        if (*this).m_last_evaluation_result.base.base.is_empty() {
            return Local::from_local_primitive(undefined(InspectedContext::isolate((*this).m_context)));
        }
        PersistentBase::<Value>::get(
            &raw const (*this).m_last_evaluation_result.base,
            InspectedContext::isolate((*this).m_context),
        )
    }

    pub unsafe fn resolve_call_argument(
        ret: *mut DispatchResponse,
        this: *mut Self,
        call_argument: *mut CallArgument,
        result: *mut Local<Value>,
    ) {
        if CallArgument::has_object_id(call_argument) {
            rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_object_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
            rt::local!(response, DispatchResponse);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                CallArgument::get_object_id(t_2.p(), call_argument, {
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    t.live()
                });
                RemoteObjectId::parse(response, t_2.live(), &raw mut remote_object_id);
            }
            let _response = rt::guard(response);
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
            if (*remote_object_id.arrow()).base.context_id() != InspectedContext::context_id((*this).m_context)
                || (*remote_object_id.arrow()).base.isolate_id() != Self::isolate_id(this)
            {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Argument should belong to the same JavaScript world as target object".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            Self::find_object(ret, this, remote_object_id.deref(), result);
            return;
        }
        if CallArgument::has_value(call_argument) || CallArgument::has_unserializable_value(call_argument) {
            rt::scoped!(String16, value = String16::new());
            if CallArgument::has_value(call_argument) {
                rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
                {
                    rt::temp!(t, vector<u8, allocator<u8>>);
                    Serializable::serialize(
                        t.p(),
                        CallArgument::get_value(call_argument, std::ptr::null_mut::<Protocol::Value>())
                            as *const Serializable,
                    );
                    convert_cbor_to_json(span_from_vector::<u8>(t.live()), &raw mut json);
                }
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, String16);
                    rt::temp!(t_3, String16);
                    rt::temp!(t_4, String16);
                    String16::add(
                        t_4.p(),
                        {
                            add(t_2.p(), c"(".as_ptr(), {
                                String16::construct_str(
                                    t.p(),
                                    vector::<u8, allocator<u8>>::data_mut(&raw mut json) as *const i8,
                                    vector::<u8, allocator<u8>>::size(&raw const json),
                                );
                                t.live()
                            });
                            t_2.live()
                        },
                        {
                            String16::construct_from_str(t_3.p(), c")".as_ptr());
                            t_3.live()
                        },
                    );
                    String16::assign_move(&raw mut value, t_4.live());
                }
            } else {
                let mut unserializable_value = rt::room!(String16);
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                    CallArgument::get_unserializable_value(&raw mut unserializable_value, call_argument, t.live());
                }
                let _unserializable_value = rt::guard(&raw mut unserializable_value);
                // Protect against potential identifier resolution for NaN and Infinity.
                if is_resolvable_number_like(&mut rt::scoped(String16::new_copy(&raw const unserializable_value)).0) {
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, String16);
                        String16::add(
                            t_3.p(),
                            {
                                add(t.p(), c"Number(\"".as_ptr(), &raw const unserializable_value);
                                t.live()
                            },
                            {
                                String16::construct_from_str(t_2.p(), c"\")".as_ptr());
                                t_2.live()
                            },
                        );
                        String16::assign_move(&raw mut value, t_3.live());
                    }
                } else {
                    String16::assign(&raw mut value, &raw const unserializable_value);
                }
            }
            if !MaybeLocal::<Value>::to_local(
                &V8InspectorImpl::compile_and_run_internal_script(
                    InspectedContext::inspector((*this).m_context),
                    InspectedContext::context((*this).m_context),
                    to_v8_string(InspectedContext::isolate((*this).m_context), &raw const value),
                ),
                result,
            ) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Couldn't parse value object in call argument".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            DispatchResponse::success(ret);
            return;
        }
        *result = Local::<Value>::from_local_primitive(undefined(InspectedContext::isolate((*this).m_context)));
        DispatchResponse::success(ret);
    }

    pub unsafe fn add_exception_to_details(
        ret: *mut DispatchResponse,
        this: *mut Self,
        exception: Local<Value>,
        exception_details: *mut ExceptionDetails,
        object_group: *const String16,
    ) {
        if exception.base.base.is_empty() {
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            if Value::is_native_error(Local::<Value>::arrow(&raw const exception)) {
                WrapOptions::construct_move(t_3.p(), {
                    *t.p() = WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    };
                    t.live()
                });
            } else {
                WrapOptions::construct_move(t_3.p(), {
                    *t_2.p() = WrapOptions {
                        mode: WrapMode::Preview,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    };
                    t_2.live()
                });
            }
            Self::wrap_object(response, this, exception, object_group, t_3.live(), &raw mut wrapped);
        }
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        ExceptionDetails::set_exception(
            exception_details,
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn create_exception_details(
        ret: *mut DispatchResponse,
        this: *mut Self,
        try_catch: *const TryCatch,
        object_group: *const String16,
        result: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        if !TryCatch::has_caught(try_catch) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let message = TryCatch::message(try_catch);
        let exception = TryCatch::exception(try_catch);
        Self::create_exception_details_message(ret, this, message, exception, object_group, result);
    }

    pub unsafe fn create_exception_details_message(
        ret: *mut DispatchResponse,
        this: *mut Self,
        message: Local<Message>,
        exception: Local<Value>,
        object_group: *const String16,
        result: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let mut message_text = rt::room!(String16);
        if message.base.base.is_empty() {
            message_text = String16::new();
        } else {
            to_protocol_string(
                &raw mut message_text,
                InspectedContext::isolate((*this).m_context),
                Message::get(Local::<Message>::arrow(&raw const message)),
            );
        }
        let _message_text = rt::guard(&raw mut message_text);
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = {
            rt::temp!(t, ExceptionDetailsBuilder<0>);
            rt::temp!(t_2, String16);
            *t.p() = ExceptionDetails::create();
            ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(ExceptionDetailsBuilder::<6>::set_line_number(ExceptionDetailsBuilder::<2>::set_text(ExceptionDetailsBuilder::<0>::set_exception_id(t.live(), V8InspectorImpl::next_exception_id(InspectedContext::inspector((*this).m_context)) as i32), {
                if exception.base.base.is_empty() {
                    *t_2.p() = String16::new_copy(&raw const message_text);
                } else {
                    String16::construct_from_str(t_2.p(), c"Uncaught".as_ptr());
                }
                t_2.live()
            }), if message.base.base.is_empty() { 0 } else { Message::get_line_number(Local::<Message>::arrow(&raw const message), InspectedContext::context((*this).m_context)).from_maybe(&1).wrapping_sub(1) }), if message.base.base.is_empty() { 0 } else { Message::get_start_column_with_context(Local::<Message>::arrow(&raw const message), InspectedContext::context((*this).m_context)).from_maybe(&0) }))
        });
        if !message.base.base.is_empty() {
            {
                let mut t = rt::room!(ScriptOrigin);
                rt::temp!(t_2, String16);
                ExceptionDetails::set_script_id(exception_details.arrow(), {
                    String16::from_integer(
                        t_2.p(),
                        ScriptOrigin::script_id({
                            t = Message::get_script_origin(Local::<Message>::arrow(&raw const message));
                            &raw const t
                        }),
                    );
                    t_2.live()
                });
            }
            let stack_trace = Message::get_stack_trace(Local::<Message>::arrow(&raw const message));
            if !stack_trace.base.base.is_empty()
                && StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack_trace)) > 0
            {
                rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, v8_stack_trace = V8Debugger::create_stack_trace(V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)), stack_trace));
                if v8_stack_trace.to_bool() {
                    ExceptionDetails::set_stack_trace(
                        exception_details.arrow(),
                        V8StackTraceImpl::build_inspector_object_impl(
                            v8_stack_trace.arrow(),
                            V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)),
                        ),
                    );
                }
            }
        }
        rt::object!(
            DispatchResponse,
            response = Self::add_exception_to_details(this, exception, exception_details.get(), object_group)
        );
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::assign_move::<(), (), ()>(
            result,
            &raw mut exception_details,
        );
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wrap_evaluate_result(
        ret: *mut DispatchResponse,
        this: *mut Self,
        maybe_result_value: MaybeLocal<Value>,
        try_catch: *const TryCatch,
        object_group: *const String16,
        wrap_options: *const WrapOptions,
        throw_on_side_effect: bool,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let mut result_value = Local::<Value>::new();
        if !TryCatch::has_caught(try_catch) {
            if !MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut result_value) {
                if !TryCatch::can_continue(try_catch) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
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
                    OptionalSideEffectCheckScope::emplace_3::<Isolate>(
                        &raw mut side_effect_check_scope,
                        &mut InspectedContext::isolate((*this).m_context),
                    );
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::wrap_object(t.p(), this, result_value, object_group, wrap_options, result);
                    DispatchResponse::assign_move(response, t.live());
                }
            }
            if DispatchResponse::is_success(response) {
                if {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c"console".as_ptr());
                    String16::eq(object_group, t.live())
                } {
                    PersistentBase::<Value>::reset_with_isolate(
                        &raw mut (*this).m_last_evaluation_result.base,
                        InspectedContext::isolate((*this).m_context),
                        &raw const result_value,
                    );
                    PersistentBase::<Value>::annotate_strong_retainer(
                        &raw mut (*this).m_last_evaluation_result.base,
                        GLOBAL_HANDLE_LABEL.p() as *const i8,
                    );
                }
                DispatchResponse::success(ret);
                return;
            }
            if !TryCatch::has_terminated(try_catch) && (!throw_on_side_effect || !TryCatch::has_caught(try_catch)) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
        }
        if TryCatch::has_terminated(try_catch) || !TryCatch::can_continue(try_catch) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let exception = TryCatch::exception(try_catch);
        if !throw_on_side_effect {
            V8InspectorClient::dyn_dispatch_error(
                V8InspectorImpl::client(InspectedContext::inspector((*this).m_context)),
                InspectedContext::context((*this).m_context),
                TryCatch::message(try_catch),
                exception,
            );
        }
        rt::object!(response = DispatchResponse::success());
        if throw_on_side_effect {
            rt::object!(side_effect_try_catch = TryCatch::construct(InspectedContext::isolate((*this).m_context)));
            {
                rt::object!(
                    side_effect_check_scope =
                        SideEffectCheckScope::construct(InspectedContext::isolate((*this).m_context))
                );
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    rt::temp!(t_4, WrapOptions);
                    rt::temp!(t_3, DispatchResponse);
                    Self::wrap_object(
                        t_3.p(),
                        this,
                        exception,
                        object_group,
                        {
                            if Value::is_native_error(Local::<Value>::arrow(&raw const exception)) {
                                WrapOptions::construct_move(t_4.p(), {
                                    *t.p() = WrapOptions {
                                        mode: WrapMode::IdOnly,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t.live()
                                });
                            } else {
                                WrapOptions::construct_move(t_4.p(), {
                                    *t_2.p() = WrapOptions {
                                        mode: WrapMode::Preview,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t_2.live()
                                });
                            }
                            t_4.live()
                        },
                        result,
                    );
                    DispatchResponse::assign_move(response, t_3.live());
                }
            }
            if !DispatchResponse::is_success(response) {
                if TryCatch::has_caught(side_effect_try_catch) {
                    rt::object!(
                        side_effect_check_scope =
                            SideEffectCheckScope::construct(InspectedContext::isolate((*this).m_context))
                    );
                    {
                        rt::temp!(t, WrapOptions);
                        rt::temp!(t_2, WrapOptions);
                        rt::temp!(t_3, DispatchResponse);
                        Self::wrap_object(
                            t_3.p(),
                            this,
                            TryCatch::exception(side_effect_try_catch),
                            object_group,
                            {
                                WrapOptions::construct_move(t_2.p(), {
                                    *t.p() = WrapOptions {
                                        mode: WrapMode::IdOnly,
                                        serialization_options: WrapSerializationOptions {
                                            max_depth: MAX_INT,
                                            additional_parameters: Global::<Object>::new(),
                                        },
                                    };
                                    t.live()
                                });
                                t_2.live()
                            },
                            result,
                        );
                        DispatchResponse::assign_move(response, t_3.live());
                    }
                    if !DispatchResponse::is_success(response) {
                        *ret = DispatchResponse::new_move(response);
                        return;
                    }
                    Self::create_exception_details(ret, this, side_effect_try_catch, object_group, exception_details);
                    return;
                }
                if TryCatch::has_terminated(side_effect_try_catch) || !TryCatch::can_continue(side_effect_try_catch) {
                    DispatchResponse::server_error(
                        ret,
                        &mut rt::scoped(string::with_s(
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    return;
                }
                *ret = DispatchResponse::new_move(response);
                return;
            }
        } else {
            {
                rt::temp!(t, WrapOptions);
                rt::temp!(t_2, WrapOptions);
                rt::temp!(t_3, WrapOptions);
                rt::temp!(t_4, DispatchResponse);
                Self::wrap_object(
                    t_4.p(),
                    this,
                    exception,
                    object_group,
                    {
                        if Value::is_native_error(Local::<Value>::arrow(&raw const exception)) {
                            WrapOptions::construct_move(t_3.p(), {
                                *t.p() = WrapOptions {
                                    mode: WrapMode::IdOnly,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t.live()
                            });
                        } else {
                            WrapOptions::construct_move(t_3.p(), {
                                *t_2.p() = WrapOptions {
                                    mode: WrapMode::Preview,
                                    serialization_options: WrapSerializationOptions {
                                        max_depth: MAX_INT,
                                        additional_parameters: Global::<Object>::new(),
                                    },
                                };
                                t_2.live()
                            });
                        }
                        t_3.live()
                    },
                    result,
                );
                DispatchResponse::assign_move(response, t_4.live());
            }
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
        }
        {
            rt::temp!(t, DispatchResponse);
            Self::create_exception_details(t.p(), this, try_catch, object_group, exception_details);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn command_line_api(this: *mut Self) -> Local<Object> {
        if (*this).m_command_line_api.base.base.is_empty() {
            rt::object!(disable_break = DisableBreakScope::construct(InspectedContext::isolate((*this).m_context)));
            PersistentBase::<Object>::reset_with_isolate(
                &raw mut (*this).m_command_line_api.base,
                InspectedContext::isolate((*this).m_context),
                &V8Console::create_command_line_api(
                    V8InspectorImpl::console(InspectedContext::inspector((*this).m_context)),
                    InspectedContext::context((*this).m_context),
                    (*this).m_session_id,
                ),
            );
            PersistentBase::<Object>::annotate_strong_retainer(
                &raw mut (*this).m_command_line_api.base,
                GLOBAL_HANDLE_LABEL.p() as *const i8,
            );
        }
        PersistentBase::<Object>::get(
            &raw const (*this).m_command_line_api.base,
            InspectedContext::isolate((*this).m_context),
        )
    }
}

impl InjectedScriptScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        (*this).vptr = rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE);
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_injected_script = <shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_inspected_context = <shared_ptr<InspectedContext>>::new();
        (*this).m_handle_scope = HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector));
        TryCatch::construct(&raw mut (*this).m_try_catch, V8InspectorImpl::isolate((*this).m_inspector));
        (*this).m_context = Local::<Context>::new();
        (*this).m_command_line_api_scope =
            unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::new();
        (*this).m_ignore_exceptions_and_mute_console = false;
        (*this).m_previous_pause_on_exceptions_state = ExceptionBreakState::NoBreakOnException;
        (*this).m_user_gesture = false;
        (*this).m_allow_eval = false;
        (*this).m_context_group_id = V8InspectorSessionImpl::context_group_id(session);
        (*this).m_session_id = V8InspectorSessionImpl::session_id(session);
    }

    pub unsafe fn initialize(ret: *mut DispatchResponse, this: *mut Self) {
        Self::cleanup(this);
        let session =
            V8InspectorImpl::session_by_id((*this).m_inspector, (*this).m_context_group_id, (*this).m_session_id);
        if session.is_null() {
            DispatchResponse::internal_error(ret);
            return;
        }
        rt::local!(response, DispatchResponse);
        Self::find_injected_script(response, this, session);
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        (*this).m_context = InspectedContext::context(InjectedScript::context((*this).m_injected_script.arrow()));
        Context::enter(Local::<Context>::arrow(&raw const (*this).m_context));
        if (*this).m_allow_eval {
            Context::allow_code_generation_from_strings(Local::<Context>::arrow(&raw const (*this).m_context), true);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn install_command_line_api(this: *mut Self) {
        let session =
            V8InspectorImpl::session_by_id((*this).m_inspector, (*this).m_context_group_id, (*this).m_session_id);
        if !matches!(V8InspectorSessionImpl::client_trust_level(session), ClientTrustLevel::FullyTrusted) {
            return;
        }
        let p = rt::operator_new(size_of::<CommandLineAPIScope>()) as *mut CommandLineAPIScope;
        CommandLineAPIScope::construct(
            p,
            (*this).m_context,
            InjectedScript::command_line_api((*this).m_injected_script.arrow()),
            Context::global(Local::<Context>::arrow(&raw const (*this).m_context)),
        );
        unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::reset::<()>(
            &raw mut (*this).m_command_line_api_scope,
            p,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn ignore_exceptions_and_mute_console(this: *mut Self) {
        (*this).m_ignore_exceptions_and_mute_console = true;
        V8InspectorClient::dyn_mute_metrics(V8InspectorImpl::client((*this).m_inspector), (*this).m_context_group_id);
        V8InspectorImpl::mute_exceptions((*this).m_inspector, (*this).m_context_group_id);
        (*this).m_previous_pause_on_exceptions_state =
            Self::set_pause_on_exceptions_state(this, ExceptionBreakState::NoBreakOnException);
    }

    pub unsafe fn set_pause_on_exceptions_state(
        this: *mut Self,
        new_state: ExceptionBreakState,
    ) -> ExceptionBreakState {
        if !V8Debugger::enabled(V8InspectorImpl::debugger((*this).m_inspector)) {
            return new_state;
        }
        let present_state = V8Debugger::get_pause_on_exceptions_state(V8InspectorImpl::debugger((*this).m_inspector));
        if present_state != new_state {
            V8Debugger::set_pause_on_exceptions_state(V8InspectorImpl::debugger((*this).m_inspector), new_state);
        }
        present_state
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pretend_user_gesture(this: *mut Self) {
        (*this).m_user_gesture = true;
        V8InspectorClient::dyn_begin_user_gesture(V8InspectorImpl::client((*this).m_inspector));
    }

    pub unsafe fn allow_code_generation_from_strings(this: *mut Self) {
        if Context::is_code_generation_from_strings_allowed(Local::<Context>::arrow(&raw const (*this).m_context)) {
            return;
        }
        (*this).m_allow_eval = true;
        Context::allow_code_generation_from_strings(Local::<Context>::arrow(&raw const (*this).m_context), true);
    }

    pub unsafe fn set_try_catch_verbose(this: *mut Self) { TryCatch::set_verbose(&raw mut (*this).m_try_catch, true); }

    pub unsafe fn cleanup(this: *mut Self) {
        unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::reset::<()>(
            &raw mut (*this).m_command_line_api_scope,
            std::ptr::null_mut::<CommandLineAPIScope>(),
        );
        if !(*this).m_context.base.base.is_empty() {
            if (*this).m_allow_eval {
                Context::allow_code_generation_from_strings(
                    Local::<Context>::arrow(&raw const (*this).m_context),
                    false,
                );
            }
            Context::exit(Local::<Context>::arrow(&raw const (*this).m_context));
            IndirectHandleBase::clear(&raw mut (*this).m_context.base.base);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(INJECTED_SCRIPT_SCOPE_VTABLE);
        if TryCatch::has_terminated(&raw const (*this).m_try_catch) {
            V8Debugger::report_termination(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if (*this).m_ignore_exceptions_and_mute_console {
            Self::set_pause_on_exceptions_state(this, (*this).m_previous_pause_on_exceptions_state);
            V8InspectorClient::dyn_unmute_metrics(
                V8InspectorImpl::client((*this).m_inspector),
                (*this).m_context_group_id,
            );
            V8InspectorImpl::unmute_exceptions((*this).m_inspector, (*this).m_context_group_id);
        }
        if (*this).m_user_gesture {
            V8InspectorClient::dyn_end_user_gesture(V8InspectorImpl::client((*this).m_inspector));
        }
        Self::cleanup(this);
        unique_ptr::<CommandLineAPIScope, default_delete<CommandLineAPIScope>>::destroy_2::<()>(
            &raw mut (*this).m_command_line_api_scope,
        );
        TryCatch::destroy(&raw mut (*this).m_try_catch);
        HandleScope::destroy(&raw mut (*this).m_handle_scope);
        <shared_ptr<InspectedContext>>::destroy(&raw mut (*this).m_inspected_context);
        <shared_ptr<InjectedScript>>::destroy(&raw mut (*this).m_injected_script);
    }
}

impl InjectedScriptContextScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl, execution_context_id: i32) {
        InjectedScriptScope::construct(this as *mut InjectedScriptScope, session);
        (*this).vptr = rt::table!(INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE);
        (*this).m_execution_context_id = execution_context_id;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE);
        InjectedScriptScope::destroy(this as *mut InjectedScriptScope);
    }

    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        V8InspectorSessionImpl::find_injected_script(
            ret,
            session,
            (*this).m_execution_context_id,
            &raw mut (*this).m_injected_script,
            &raw mut (*this).m_inspected_context,
        );
    }
}

impl ObjectScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl, remote_object_id: *const String16) {
        InjectedScriptScope::construct(this as *mut InjectedScriptScope, session);
        (*this).base.vptr = rt::table!(OBJECT_SCOPE_VTABLE);
        (*this).m_remote_object_id = String16::new_copy(remote_object_id);
        (*this).m_object_group_name = String16::new();
        (*this).m_object = Local::<Value>::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(OBJECT_SCOPE_VTABLE);
        String16::destroy(&raw mut (*this).m_object_group_name);
        String16::destroy(&raw mut (*this).m_remote_object_id);
        InjectedScriptScope::destroy(this as *mut InjectedScriptScope);
    }

    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(
            DispatchResponse,
            response = RemoteObjectId::parse(&raw const (*this).m_remote_object_id, &raw mut remote_id)
        );
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        {
            rt::temp!(t, DispatchResponse);
            V8InspectorSessionImpl::find_injected_script_remote_object_id_base(
                t.p(),
                session,
                remote_id.get() as *mut RemoteObjectIdBase,
                &raw mut injected_script,
                &raw mut (*this).base.m_inspected_context,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        {
            rt::temp!(t, String16);
            InjectedScript::object_group_name(t.p(), injected_script.arrow(), remote_id.deref());
            String16::assign_move(&raw mut (*this).m_object_group_name, t.live());
        }
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::find_object(t.p(), injected_script.arrow(), remote_id.deref(), &raw mut (*this).m_object);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        <shared_ptr<InjectedScript>>::assign(&raw mut (*this).base.m_injected_script, injected_script);
        DispatchResponse::success(ret);
    }
}

impl CallFrameScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl, remote_object_id: *const String16) {
        InjectedScriptScope::construct(this as *mut InjectedScriptScope, session);
        (*this).base.vptr = rt::table!(CALL_FRAME_SCOPE_VTABLE);
        (*this).m_remote_call_frame_id = String16::new_copy(remote_object_id);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CALL_FRAME_SCOPE_VTABLE);
        String16::destroy(&raw mut (*this).m_remote_call_frame_id);
        InjectedScriptScope::destroy(this as *mut InjectedScriptScope);
    }

    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        rt::scoped!(unique_ptr<RemoteCallFrameId, default_delete<RemoteCallFrameId>>, remote_id = unique_ptr::<RemoteCallFrameId, default_delete<RemoteCallFrameId>>::new());
        rt::object!(
            DispatchResponse,
            response = RemoteCallFrameId::parse(&raw const (*this).m_remote_call_frame_id, &raw mut remote_id)
        );
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        (*this).m_frame_ordinal = (*remote_id.arrow()).frame_ordinal() as usize;
        V8InspectorSessionImpl::find_injected_script_remote_object_id_base(
            ret,
            session,
            remote_id.get() as *mut RemoteObjectIdBase,
            &raw mut (*this).base.m_injected_script,
            &raw mut (*this).base.m_inspected_context,
        );
    }
}

impl InjectedScript {
    pub unsafe fn isolate_id(this: *const Self) -> usize {
        let session = V8InspectorImpl::session_by_id(
            InspectedContext::inspector((*this).m_context),
            InspectedContext::context_group_id((*this).m_context),
            (*this).m_session_id,
        );
        if !session.is_null() { V8InspectorSessionImpl::isolate_id(session) } else { 0 }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn bind_object(ret: *mut String16, this: *mut Self, value: Local<Value>, group_name: *const String16) {
        if (*this).m_last_bound_object_id <= 0 {
            (*this).m_last_bound_object_id = 1;
        }
        let id = (*this).m_last_bound_object_id;
        (*this).m_last_bound_object_id = id.wrapping_add(1);
        PersistentBase::<Value>::reset_with_isolate(
            UnorderedMapValueGlobal::index_copy_5(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
            &raw const value,
        );
        PersistentBase::<Value>::annotate_strong_retainer(
            UnorderedMapValueGlobal::index_copy_5(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            GLOBAL_HANDLE_LABEL.p() as *const i8,
        );
        if !String16::is_empty(group_name) && id > 0 {
            String16::assign(
                UnorderedMapString16::index_copy_2(&raw mut (*this).m_id_to_object_group_name, &raw const id),
                group_name,
            );
            vector::<i32, allocator<i32>>::push_back_copy(
                UnorderedMapI32VectorString16::index_copy(&raw mut (*this).m_name_to_object_group, group_name),
                id,
            );
        }
        RemoteObjectId::serialize(ret, Self::isolate_id(this), InspectedContext::context_id((*this).m_context), id);
    }

    pub unsafe fn bind_remote_object_if_needed(
        ret: *mut DispatchResponse,
        session_id: i32,
        context: Local<Context>,
        value: Local<Value>,
        group_name: *const String16,
        remote_object: *mut RemoteObject,
    ) {
        if remote_object.is_null() {
            DispatchResponse::success(ret);
            return;
        }
        if RemoteObject::has_value(remote_object) {
            DispatchResponse::success(ret);
            return;
        }
        if RemoteObject::has_unserializable_value(remote_object) {
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            RemoteObject::get_type(t.p(), remote_object);
            String16::ne(t.live(), {
                String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_UNDEFINED.p());
                t_2.live()
            })
        } {
            let isolate = Isolate::get_current();
            let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
            rt::scoped!(
                shared_ptr<InspectedContext>,
                inspected_context =
                    V8InspectorImpl::get_context(inspector, InspectedContext::context_id_with_context(context))
            );
            rt::scoped!(
                shared_ptr<Self>,
                injected_script = if inspected_context.to_bool() {
                    InspectedContext::get_injected_script(inspected_context.arrow(), session_id)
                } else {
                    <shared_ptr<Self>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
                }
            );
            if !injected_script.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Cannot find context with specified id".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            {
                rt::temp!(t, String16);
                Self::bind_object(t.p(), injected_script.arrow(), value, group_name);
                RemoteObject::set_object_id(remote_object, t.live());
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn unbind_object(this: *mut Self, id: i32) {
        UnorderedMapValueGlobal::erase_k(&raw mut (*this).m_id_to_wrapped_object, &raw const id);
        UnorderedMapString16::erase_k(&raw mut (*this).m_id_to_object_group_name, &raw const id);
    }
}

impl PromiseHandlerTracker {
    pub unsafe fn construct(this: *mut Self) {
        MapProtocolPromiseHandler::construct(&raw mut (*this).m_promise_handlers);
        (*this).m_last_used_id = 1;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::discard_all(this);
        MapProtocolPromiseHandler::destroy_8(&raw mut (*this).m_promise_handlers);
    }

    pub unsafe fn create(
        this: *mut Self,
        args: *mut *mut V8InspectorSessionImpl,
        args_2: *mut i32,
        args_3: *const String16,
        args_4: *mut unique_ptr<WrapOptions, default_delete<WrapOptions>>,
        args_5: *mut bool,
        args_6: *mut weak_ptr<EvaluateCallback>,
        args_7: *mut Local<Promise>,
    ) -> isize {
        let v = (*this).m_last_used_id;
        (*this).m_last_used_id = v.wrapping_add(1);
        let mut id = v;
        let mut handler = rt::new_at(
            rt::operator_new(size_of::<ProtocolPromiseHandler>()) as *mut ProtocolPromiseHandler,
            ProtocolPromiseHandler::new(
                *args,
                *args_2,
                args_3,
                unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(args_4),
                *args_5,
                weak_ptr::<EvaluateCallback>::new_copy(*args_6),
                *args_7,
            ),
        );
        MapProtocolPromiseHandler::emplace::<
            *mut isize,
            *mut *mut ProtocolPromiseHandler,
            __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
            *mut isize,
            *mut *mut ProtocolPromiseHandler,
            (),
        >(&raw mut (*this).m_promise_handlers, &raw mut id, &raw mut handler);
        id
    }

    pub unsafe fn discard(this: *mut Self, id: isize, reason: DiscardReason) {
        let iter = MapProtocolPromiseHandler::find_mut_4(&raw mut (*this).m_promise_handlers, &raw const id);
        let _cmp = cmp_ne_impl_2::<
            MapIteratorProtocolPromiseHandler,
            __tree_iterator<
                ValueTypeProtocolPromiseHandler,
                *mut __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
            >,
        >(iter, MapProtocolPromiseHandler::end_mut(&raw mut (*this).m_promise_handlers));
        rt::check!(_cmp, v8_fatal, c"iter != m_promiseHandlers.end()");
        let handler = (*MapIteratorProtocolPromiseHandler::arrow(&raw const iter)).second.get();
        match reason {
            DiscardReason::PromiseCollected => {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::server_error(t_2.p(), {
                    *t.p() = string::with_s(c"Promise was collected".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                Self::send_failure(this, handler, t_2.live());
            }
            DiscardReason::TearDown => {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::server_error(t_2.p(), {
                    *t.p() =
                        string::with_s(c"Tearing down inspector/session/context".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                Self::send_failure(this, handler, t_2.live());
            }
            DiscardReason::Fulfilled => {
                // Do nothing.
            }
        }
        MapProtocolPromiseHandler::erase_k_2(&raw mut (*this).m_promise_handlers, &raw const id);
    }

    pub unsafe fn get(this: *const Self, id: isize) -> *mut ProtocolPromiseHandler {
        let iter = MapProtocolPromiseHandler::find(&raw const (*this).m_promise_handlers, &raw const id);
        if eq_tree_const_iterator::<
            isize,
            unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
            __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
        >(iter, MapProtocolPromiseHandler::end(&raw const (*this).m_promise_handlers))
        {
            return std::ptr::null_mut::<ProtocolPromiseHandler>();
        }
        (*MapConstIteratorProtocolPromiseHandler::arrow(&raw const iter)).second.get()
    }

    pub unsafe fn make_weak_for_context(this: *mut Self, execution_context_id: i32) {
        let mut begin = MapProtocolPromiseHandler::begin_mut(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end_mut(&raw mut (*this).m_promise_handlers);
        while ne::<
            isize,
            unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
            __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
        >(begin, end)
        {
            let parts = MapIteratorProtocolPromiseHandler::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_execution_context_id == execution_context_id {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            MapIteratorProtocolPromiseHandler::inc(&raw mut begin);
        }
    }

    pub unsafe fn make_weak_for_object_group(this: *mut Self, session_id: i32, object_group: *const String16) {
        let mut begin = MapProtocolPromiseHandler::begin_mut(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end_mut(&raw mut (*this).m_promise_handlers);
        while ne::<
            isize,
            unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
            __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
        >(begin, end)
        {
            let parts = MapIteratorProtocolPromiseHandler::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_session_id == session_id
                && String16::eq(&raw const (*(*handler).arrow()).m_object_group, object_group)
            {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            MapIteratorProtocolPromiseHandler::inc(&raw mut begin);
        }
    }

    pub unsafe fn make_weak_for_session(this: *mut Self, session_id: i32) {
        let mut begin = MapProtocolPromiseHandler::begin_mut(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end_mut(&raw mut (*this).m_promise_handlers);
        while ne::<
            isize,
            unique_ptr<ProtocolPromiseHandler, default_delete<ProtocolPromiseHandler>>,
            __tree_node<ValueTypeProtocolPromiseHandler, PairIsizeConst>,
        >(begin, end)
        {
            let parts = MapIteratorProtocolPromiseHandler::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_session_id == session_id {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            MapIteratorProtocolPromiseHandler::inc(&raw mut begin);
        }
    }

    pub unsafe fn send_failure(
        this: *const Self,
        handler: *mut ProtocolPromiseHandler,
        response: *const DispatchResponse,
    ) {
        let inspector = (*handler).m_inspector;
        let session = V8InspectorImpl::session_by_id(inspector, (*handler).m_context_group_id, (*handler).m_session_id);
        if session.is_null() {
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(session, (*handler).m_execution_context_id));
        rt::object!(DispatchResponse, res = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(res) {
            return;
        }
        EvaluateCallback::send_failure_evaluate_callback(
            weak_ptr::<EvaluateCallback>::new_copy((*handler).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            response,
        );
    }

    pub unsafe fn discard_all(this: *mut Self) {
        while !MapProtocolPromiseHandler::empty(&raw const (*this).m_promise_handlers) {
            Self::discard(
                this,
                (*MapIteratorProtocolPromiseHandler::arrow(&MapProtocolPromiseHandler::begin_mut(
                    &raw mut (*this).m_promise_handlers,
                )))
                .first,
                DiscardReason::TearDown,
            );
        }
        check!(MapProtocolPromiseHandler::empty(&raw const (*this).m_promise_handlers), c"m_promiseHandlers.empty()");
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/injected_script.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
