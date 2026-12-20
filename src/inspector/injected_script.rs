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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, ValueVtable};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, DeepSerializedValue, DeepSerializedValueBuilder, ExceptionDetails, ExceptionDetailsBuilder,
    InternalPropertyDescriptor, InternalPropertyDescriptorBuilder, ObjectPreview, PrivatePropertyDescriptor,
    PrivatePropertyDescriptorBuilder, PropertyDescriptor, PropertyDescriptorBuilder, PropertyPreview,
    REMOTE_OBJECT_TYPE_ENUM_UNDEFINED, RemoteObject,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_inspector::{ClientTrustLevel, V8InspectorClientVtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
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
use crate::lib::hash_table::{HashNodeEvaluateCallback, __hash_const_iterator, eq_hash_const_iterator};
use crate::lib::map::{MapProtocolPromiseHandler, __map_const_iterator, __map_iterator, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    UniquePtrCommandLineAPIScope, UniquePtrCustomPreview, UniquePtrDeepSerializedValue_2, UniquePtrDictionaryValue,
    UniquePtrExceptionDetails, UniquePtrInternalPropertyDescriptor, UniquePtrInternalPropertyDescriptorUniquePtrVector,
    UniquePtrObjectPreview, UniquePtrPrivatePropertyDescriptor, UniquePtrPrivatePropertyDescriptorUniquePtrVector,
    UniquePtrPropertyDescriptorUniquePtrVector, UniquePtrPropertyDescriptor_2, UniquePtrPropertyPreviewUniquePtrVector,
    UniquePtrProtocolPromiseHandler, UniquePtrRemoteCallFrameId, UniquePtrRemoteObjectId, UniquePtrRemoteObject_2,
    UniquePtrV8StackTraceImpl, UniquePtrValueMirror, UniquePtrWrapOptions, allocator, make_unique, shared_ptr,
    weak_ptr,
};
use crate::lib::optional::{OptionalMoveBaseSideEffectCheckScope, optional_2};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorIsizeValueTypeProtocolPromiseHandler, TreeIteratorProtocolPromiseHandler,
    TreeNodeProtocolPromiseHandler,
};
use crate::lib::unordered_map::{
    UnorderedMapI32VectorString16, UnorderedMapPropertyPreview, UnorderedMapString16, UnorderedMapValueGlobal, eq,
};
use crate::lib::unordered_set::{UnorderedSetEvaluateCallback, UnorderedSetString16};
use crate::lib::vector::{
    VectorI32Allocator, VectorInternalPropertyDescriptor, VectorInternalPropertyMirror,
    VectorPrivatePropertyDescriptor, VectorPrivatePropertyMirror, VectorPropertyDescriptorUniquePtrAllocator,
    VectorPropertyMirror, VectorPropertyPreview, VectorString16Allocator, VectorWasmType,
};
use crate::src::base::logging::{check, cmp_ne_impl_2, v8_fatal};
use crate::src::common::globals::MAX_INT;
use crate::src::copies::base::logging::cmp_eq_impl_i32;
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
    PropertyMirror, ValueMirror, ValueMirrorBase, ValueMirrorPropertyAccumulator, ValueMirrorVtable,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::json::convert_cbor_to_json;
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallback {
    pub vptr: *const rt::Table,
}

impl EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const EVALUATE_CALLBACK_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    pub m_command_line_api_scope: UniquePtrCommandLineAPIScope,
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
    pub m_command_line_api_scope: UniquePtrCommandLineAPIScope,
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
    pub unsafe fn send_success(
        mut callback: weak_ptr<Self>,
        injected_script: *mut InjectedScript,
        mut result: UniquePtrRemoteObject_2,
        mut exception_details: UniquePtrExceptionDetails,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::scoped!(shared_ptr<Self>, cb = weak_ptr::<Self>::lock(&raw const callback));
        if !cb.to_bool() {
            return;
        }
        InjectedScript::delete_evaluate_callback(injected_script, <shared_ptr<Self>>::new_copy(cb));
        let _cmp = cmp_eq_impl_i32(cb.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"cb.use_count() == 1");
        let object = cb.arrow();
        ((**(object as *const *const EvaluateCallbackVtable)).send_success)(
            object,
            rt::same_bytes(UniquePtrRemoteObject_2::new_move(&raw mut result)),
            rt::same_bytes(UniquePtrExceptionDetails::new_move(&raw mut exception_details)),
        );
    }

    pub unsafe fn send_failure(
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
        let _cmp = cmp_eq_impl_i32(cb.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"cb.use_count() == 1");
        let object = cb.arrow();
        ((**(object as *const *const EvaluateCallbackVtable)).send_failure)(object, response);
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
    pub m_wrap_options: UniquePtrWrapOptions,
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
        UniquePtrWrapOptions::destroy_2::<()>(&raw mut (*this).m_wrap_options);
        String16::destroy(&raw mut (*this).m_object_group);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ProtocolPromiseHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ProtocolPromiseHandler::destroy(this) }
}

impl ProtocolPromiseHandler {
    #[inline]
    pub unsafe fn add(
        mut session: *mut V8InspectorSessionImpl,
        context: Local<Context>,
        value: Local<Value>,
        mut execution_context_id: i32,
        object_group: *const String16,
        mut wrap_options: UniquePtrWrapOptions,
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
                    EvaluateCallback::send_failure(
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
                    EvaluateCallback::send_failure(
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
                EvaluateCallback::send_failure(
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
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        execution_context_id: i32,
        object_group: *const String16,
        mut wrap_options: UniquePtrWrapOptions,
        repl_mode: bool,
        mut callback: weak_ptr<EvaluateCallback>,
        evaluation_result: Local<Promise>,
    ) {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_session_id = V8InspectorSessionImpl::session_id(session);
        (*this).m_context_group_id = V8InspectorSessionImpl::context_group_id(session);
        (*this).m_execution_context_id = execution_context_id;
        String16::construct_copy(&raw mut (*this).m_object_group, object_group);
        (*this).m_wrap_options = UniquePtrWrapOptions::new_move(&raw mut wrap_options);
        (*this).m_repl_mode = repl_mode;
        (*this).m_is_active = false;
        (*this).m_callback = weak_ptr::<EvaluateCallback>::new_move(&raw mut callback);
        (*this).m_evaluation_result =
            Global::<Promise>::with_isolate(V8InspectorImpl::isolate((*this).m_inspector), evaluation_result);
    }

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
                EvaluateCallback::send_failure(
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
                EvaluateCallback::send_failure(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
        }
        rt::scoped!(UniquePtrRemoteObject_2, wrapped_value = UniquePtrRemoteObject_2::new());
        rt::scoped!(UniquePtrExceptionDetails, exception_details = UniquePtrExceptionDetails::new());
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
            EvaluateCallback::send_failure(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                response,
            );
            return;
        }
        EvaluateCallback::send_success(
            weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            UniquePtrRemoteObject_2::new_move(&raw mut wrapped_value),
            UniquePtrExceptionDetails::new_move(&raw mut exception_details),
        );
    }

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
        rt::scoped!(UniquePtrRemoteObject_2, wrapped_value = UniquePtrRemoteObject_2::new());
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
            EvaluateCallback::send_failure(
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
            let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector(session));
            ((**(object as *const *const V8InspectorClientVtable)).dispatch_error)(
                object,
                rt::same_bytes(InjectedScriptScope::context(scope as *const InjectedScriptScope)),
                rt::same_bytes(message),
                rt::same_bytes(exception),
            );
            rt::scoped!(UniquePtrExceptionDetails, exception_details = UniquePtrExceptionDetails::new());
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
                EvaluateCallback::send_failure(
                    weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    response,
                );
                return;
            }
            EvaluateCallback::send_success(
                weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                UniquePtrRemoteObject_2::new_move(&raw mut wrapped_value),
                UniquePtrExceptionDetails::new_move(&raw mut exception_details),
            );
            return;
        }
        rt::object!(message_string = String16::construct());
        rt::scoped!(UniquePtrV8StackTraceImpl, stack = UniquePtrV8StackTraceImpl::new());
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
                    String16::assign_move(message_string, t_2.live());
                }
            }
            let stack_trace = Exception::get_stack_trace(result);
            if !stack_trace.base.base.is_empty() {
                UniquePtrV8StackTraceImpl::assign_move::<(), ()>(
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
            UniquePtrV8StackTraceImpl::assign_move::<(), ()>(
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
            add(&raw mut exception_details_text, c"Uncaught (in promise)".as_ptr(), message_string);
        }
        let _exception_details_text = rt::guard(&raw mut exception_details_text);
        rt::scoped!(
            UniquePtrExceptionDetails,
            exception_details = ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(
                ExceptionDetailsBuilder::<6>::set_line_number(
                    ExceptionDetailsBuilder::<2>::set_text(
                        ExceptionDetailsBuilder::<0>::set_exception_id(
                            &mut rt::scoped(ExceptionDetails::create()).0,
                            V8InspectorImpl::next_exception_id((*this).m_inspector) as i32
                        ),
                        &raw const exception_details_text
                    ),
                    if stack.to_bool()
                        && !{
                            let object = stack.arrow() as *const V8StackTraceImpl;
                            V8StackTraceImpl::is_empty(object)
                        }
                    {
                        let object = stack.arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::top_line_number(object)
                    } else {
                        0
                    }
                ),
                if stack.to_bool()
                    && !{
                        let object = stack.arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::is_empty(object)
                    }
                {
                    let object = stack.arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::top_column_number(object)
                } else {
                    0
                }
            ))
        );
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
            EvaluateCallback::send_failure(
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
        if stack.to_bool()
            && !{
                let object = stack.arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::is_empty(object)
            }
        {
            {
                rt::temp!(t, String16);
                ExceptionDetails::set_script_id(exception_details.arrow(), {
                    String16::from_integer(t.p(), {
                        let object = stack.arrow() as *const V8StackTraceImpl;
                        V8StackTraceImpl::top_script_id(object)
                    });
                    t.live()
                });
            }
        }
        EvaluateCallback::send_success(
            weak_ptr::<EvaluateCallback>::new_copy((*this).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            UniquePtrRemoteObject_2::new_move(&raw mut wrapped_value),
            UniquePtrExceptionDetails::new_move(&raw mut exception_details),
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
        UnorderedSetEvaluateCallback::destroy_3(&raw mut (*this).m_evaluate_callbacks);
        UnorderedMapI32VectorString16::destroy_7(&raw mut (*this).m_name_to_object_group);
        UnorderedMapString16::destroy_2(&raw mut (*this).m_id_to_object_group_name);
        UnorderedMapValueGlobal::destroy_2(&raw mut (*this).m_id_to_wrapped_object);
        Global::<Object>::destroy(&raw mut (*this).m_command_line_api);
        Global::<Value>::destroy(&raw mut (*this).m_last_evaluation_result);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for InjectedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InjectedScript::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccumulator {
    pub base: ValueMirrorPropertyAccumulator,
    pub m_mirrors: *mut VectorPropertyMirror,
}

impl PropertyAccumulator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueMirrorPropertyAccumulator::destroy(this as *mut ValueMirrorPropertyAccumulator);
    }

    #[inline]
    pub unsafe fn new(mirrors: *mut VectorPropertyMirror) -> Self {
        let mut this = Self { base: ValueMirrorPropertyAccumulator::new(), m_mirrors: mirrors };
        this.base.vptr = &raw const PROPERTY_ACCUMULATOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, mirror: *mut PropertyMirror) -> bool {
        VectorPropertyMirror::push_back_move_move_3((*this).m_mirrors, mirror);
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
        properties: *mut UniquePtrPropertyDescriptorUniquePtrVector,
        exception_details: *mut UniquePtrExceptionDetails,
    ) {
        let _handles = rt::scoped(HandleScope::new(InspectedContext::isolate((*this).m_context)));
        let context = InspectedContext::context((*this).m_context);
        let isolate = InspectedContext::isolate((*this).m_context);
        let session_id = (*this).m_session_id;
        rt::object!(try_catch = TryCatch::construct(isolate));
        UniquePtrPropertyDescriptorUniquePtrVector::assign_move_vector_unique_ptr_move(
            properties,
            &mut rt::scoped(make_unique::<VectorPropertyDescriptorUniquePtrAllocator>(
                VectorPropertyDescriptorUniquePtrAllocator::new(),
            ))
            .0,
        );
        rt::scoped!(VectorPropertyMirror, mirrors = VectorPropertyMirror::new());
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
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            Self::create_exception_details(ret, this, try_catch, group_name, exception_details);
            return;
        }
        for mirror in
            rt::each(VectorPropertyMirror::begin(&raw mut mirrors).__i, VectorPropertyMirror::end(&raw mut mirrors).__i)
        {
            rt::scoped!(
                UniquePtrPropertyDescriptor_2,
                descriptor = PropertyDescriptorBuilder::<14>::build(PropertyDescriptorBuilder::<14>::set_is_own(
                    PropertyDescriptorBuilder::<6>::set_enumerable(
                        PropertyDescriptorBuilder::<2>::set_configurable(
                            PropertyDescriptorBuilder::<0>::set_name(
                                &mut rt::scoped(PropertyDescriptor::create()).0,
                                &raw const (*mirror).name
                            ),
                            (*mirror).configurable
                        ),
                        (*mirror).enumerable
                    ),
                    (*mirror).is_own
                ))
            );
            rt::scoped!(UniquePtrRemoteObject_2, remote_object = UniquePtrRemoteObject_2::new());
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
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Execution was terminated".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            DispatchResponse::server_error(ret, t.live());
                        }
                        return;
                    }
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PropertyDescriptor::set_value(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
                PropertyDescriptor::set_writable(descriptor.arrow(), (*mirror).writable);
            }
            if (*mirror).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                let object_2 = (*mirror).getter.arrow() as *const ValueMirror;
                ((**(object_2 as *const *const ValueMirrorVtable)).build_remote_object)(
                    response,
                    object_2,
                    rt::same_bytes(context),
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object_3 = (*mirror).getter.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object_3 as *const ValueMirrorBase, isolate)
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PropertyDescriptor::set_get(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                let object_2 = (*mirror).setter.arrow() as *const ValueMirror;
                ((**(object_2 as *const *const ValueMirrorVtable)).build_remote_object)(
                    response,
                    object_2,
                    rt::same_bytes(context),
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object_3 = (*mirror).setter.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object_3 as *const ValueMirrorBase, isolate)
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PropertyDescriptor::set_set(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).symbol.to_bool() {
                rt::local!(response, DispatchResponse);
                let object_2 = (*mirror).symbol.arrow() as *const ValueMirror;
                ((**(object_2 as *const *const ValueMirrorVtable)).build_remote_object)(
                    response,
                    object_2,
                    rt::same_bytes(context),
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object_3 = (*mirror).symbol.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object_3 as *const ValueMirrorBase, isolate)
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PropertyDescriptor::set_symbol(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            if (*mirror).exception.to_bool() {
                rt::local!(response, DispatchResponse);
                let object_2 = (*mirror).exception.arrow() as *const ValueMirror;
                ((**(object_2 as *const *const ValueMirrorVtable)).build_remote_object)(
                    response,
                    object_2,
                    rt::same_bytes(context),
                    wrap_options,
                    &raw mut remote_object,
                );
                let _response = rt::guard(response);
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object_3 = (*mirror).exception.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object_3 as *const ValueMirrorBase, isolate)
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(isolate) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PropertyDescriptor::set_value(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
                PropertyDescriptor::set_was_thrown(descriptor.arrow(), true);
            }
            VectorPropertyDescriptorUniquePtrAllocator::emplace_back_13::<*mut UniquePtrPropertyDescriptor_2>(
                (*properties).arrow(),
                &raw mut descriptor,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_internal_and_private_properties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        value: Local<Value>,
        group_name: *const String16,
        accessor_properties_only: bool,
        internal_properties: *mut UniquePtrInternalPropertyDescriptorUniquePtrVector,
        private_properties: *mut UniquePtrPrivatePropertyDescriptorUniquePtrVector,
    ) {
        UniquePtrInternalPropertyDescriptorUniquePtrVector::assign_move_vector_unique_ptr_move(
            internal_properties,
            &mut rt::scoped(make_unique::<VectorInternalPropertyDescriptor>(VectorInternalPropertyDescriptor::new())).0,
        );
        UniquePtrPrivatePropertyDescriptorUniquePtrVector::assign_move_vector_unique_ptr_move(
            private_properties,
            &mut rt::scoped(make_unique::<VectorPrivatePropertyDescriptor>(VectorPrivatePropertyDescriptor::new())).0,
        );
        if !Value::is_object(Local::<Value>::arrow(&raw const value)) {
            DispatchResponse::success(ret);
            return;
        }
        let value_obj = value.as_();
        let context = InspectedContext::context((*this).m_context);
        let session_id = (*this).m_session_id;
        if !accessor_properties_only {
            if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            rt::scoped!(
                VectorInternalPropertyMirror,
                internal_properties_wrappers = VectorInternalPropertyMirror::new()
            );
            ValueMirror::get_internal_properties(
                InspectedContext::context((*this).m_context),
                value_obj,
                &raw mut internal_properties_wrappers,
            );
            if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Execution was terminated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            for internal_property in rt::each(
                VectorInternalPropertyMirror::begin(&raw mut internal_properties_wrappers).__i,
                VectorInternalPropertyMirror::end(&raw mut internal_properties_wrappers).__i,
            ) {
                rt::scoped!(UniquePtrRemoteObject_2, remote_object = UniquePtrRemoteObject_2::new());
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    let object = (*internal_property).value.arrow() as *const ValueMirror;
                    ((**(object as *const *const ValueMirrorVtable)).build_remote_object)(
                        response,
                        object,
                        rt::same_bytes(InspectedContext::context((*this).m_context)),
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
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object = (*internal_property).value.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object as *const ValueMirrorBase, Isolate::get_current())
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                VectorInternalPropertyDescriptor::emplace_back_13::<*mut UniquePtrInternalPropertyDescriptor>(
                    (*internal_properties).arrow(),
                    &mut rt::scoped(InternalPropertyDescriptorBuilder::<2>::build(
                        InternalPropertyDescriptorBuilder::<2>::set_value(
                            InternalPropertyDescriptorBuilder::<0>::set_name(
                                &mut rt::scoped(InternalPropertyDescriptor::create()).0,
                                &raw const (*internal_property).name,
                            ),
                            UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                        ),
                    ))
                    .0,
                );
            }
        }
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Execution was terminated".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::object!(
            VectorPrivatePropertyMirror,
            private_property_wrappers =
                ValueMirror::get_private_properties(context, value_obj, accessor_properties_only)
        );
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Execution was terminated".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        for private_property in rt::each(
            VectorPrivatePropertyMirror::begin(private_property_wrappers).__i,
            VectorPrivatePropertyMirror::end(private_property_wrappers).__i,
        ) {
            rt::scoped!(
                UniquePtrPrivatePropertyDescriptor,
                descriptor =
                    PrivatePropertyDescriptorBuilder::<2>::build(PrivatePropertyDescriptorBuilder::<0>::set_name(
                        &mut rt::scoped(PrivatePropertyDescriptor::create()).0,
                        &raw const (*private_property).name
                    ))
            );
            rt::scoped!(UniquePtrRemoteObject_2, remote_object = UniquePtrRemoteObject_2::new());
            if (*private_property).value.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    let object = (*private_property).value.arrow() as *const ValueMirror;
                    ((**(object as *const *const ValueMirrorVtable)).build_remote_object)(
                        response,
                        object,
                        rt::same_bytes(context),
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
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object = (*private_property).value.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object as *const ValueMirrorBase, Isolate::get_current())
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::set_value(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            if (*private_property).getter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    let object = (*private_property).getter.arrow() as *const ValueMirror;
                    ((**(object as *const *const ValueMirrorVtable)).build_remote_object)(
                        response,
                        object,
                        rt::same_bytes(context),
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
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object = (*private_property).getter.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object as *const ValueMirrorBase, Isolate::get_current())
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::set_get(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            if (*private_property).setter.to_bool() {
                rt::local!(response, DispatchResponse);
                {
                    rt::temp!(t, WrapOptions);
                    rt::temp!(t_2, WrapOptions);
                    let object = (*private_property).setter.arrow() as *const ValueMirror;
                    ((**(object as *const *const ValueMirrorVtable)).build_remote_object)(
                        response,
                        object,
                        rt::same_bytes(context),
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
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                {
                    rt::temp!(t, DispatchResponse);
                    Self::bind_remote_object_if_needed(
                        t.p(),
                        session_id,
                        context,
                        {
                            let object = (*private_property).setter.arrow() as *const ValueMirror;
                            ValueMirrorBase::v8_value(object as *const ValueMirrorBase, Isolate::get_current())
                        },
                        group_name,
                        remote_object.get(),
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if !DispatchResponse::is_success(response) {
                    DispatchResponse::construct_move(ret, response);
                    return;
                }
                PrivatePropertyDescriptor::set_set(
                    descriptor.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut remote_object),
                );
            }
            VectorPrivatePropertyDescriptor::emplace_back_13::<*mut UniquePtrPrivatePropertyDescriptor>(
                (*private_properties).arrow(),
                &raw mut descriptor,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object(this: *mut Self, object_id: *const String16) {
        rt::scoped!(UniquePtrRemoteObjectId, remote_id = UniquePtrRemoteObjectId::new());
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
        result: *mut UniquePtrRemoteObject_2,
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
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let context = InspectedContext::context((*this).m_context);
        rt::object!(context_scope = ContextScope::construct(context));
        let isolate = InspectedContext::isolate((*this).m_context);
        DispatchResponse::internal_error(ret);
        let _response = rt::guard(ret);
        let terminated: bool = {
            rt::object!(try_catch = TryCatch::construct(isolate));
            rt::scoped!(UniquePtrValueMirror, mirror = ValueMirror::create(context, value));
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
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let custom_preview_enabled = (*this).m_custom_preview_enabled as i32;
        let session_id = (*this).m_session_id;
        let context = InspectedContext::context((*this).m_context);
        rt::object!(context_scope = ContextScope::construct(context));
        rt::local!(response, DispatchResponse);
        ((**(mirror as *const *const ValueMirrorVtable)).build_remote_object)(
            response,
            mirror,
            rt::same_bytes(context),
            wrap_options,
            result,
        );
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        // Building the remote object (i.e. the preview) can run JavaScript, which
        // might terminate execution. Don't call into V8 anymore in that case, since
        // the next V8 API call would clear the pending termination exception.
        if Isolate::is_execution_terminating(InspectedContext::isolate((*this).m_context)) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let value: Local<Value> = ValueMirrorBase::v8_value(mirror as *const ValueMirrorBase, Isolate::get_current());
        {
            rt::temp!(t, DispatchResponse);
            Self::bind_remote_object_if_needed(t.p(), session_id, context, value, group_name, (*result).get());
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        if !budget.is_null() {
            let wrapper_chars: usize = {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                rt::temp!(t_5, String16);
                rt::temp!(t_6, String16);
                RemoteObject::get_class_name(t_2.p(), (*result).arrow(), {
                    String16::construct(t.p());
                    t.live()
                });
                String16::length(t_2.live())
                    .wrapping_add(String16::length({
                        RemoteObject::get_description(t_4.p(), (*result).arrow(), {
                            String16::construct(t_3.p());
                            t_3.live()
                        });
                        t_4.live()
                    }))
                    .wrapping_add(String16::length({
                        RemoteObject::get_unserializable_value(t_6.p(), (*result).arrow(), {
                            String16::construct(t_5.p());
                            t_5.live()
                        });
                        t_6.live()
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
            rt::scoped!(UniquePtrCustomPreview, custom_preview = UniquePtrCustomPreview::new());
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
                    UniquePtrCustomPreview::new_move(&raw mut custom_preview),
                );
            }
        }
        if matches!((*wrap_options).mode, WrapMode::Deep) {
            rt::object!(duplicate_tracker = V8SerializationDuplicateTracker::construct(context));
            rt::scoped!(UniquePtrDictionaryValue, deep_serialized_value_dict = UniquePtrDictionaryValue::new());
            {
                rt::temp!(t, DispatchResponse);
                ((**(mirror as *const *const ValueMirrorVtable)).build_deep_serialized_value)(
                    t.p(),
                    mirror,
                    rt::same_bytes(context),
                    (*wrap_options).serialization_options.max_depth,
                    rt::same_bytes(PersistentBase::<Object>::get(
                        &raw const (*wrap_options).serialization_options.additional_parameters.base,
                        InspectedContext::isolate((*this).m_context),
                    )),
                    duplicate_tracker,
                    &raw mut deep_serialized_value_dict,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                DispatchResponse::construct_move(ret, response);
                return;
            }
            rt::object!(type_ = String16::construct());
            {
                rt::temp!(t, String16);
                DictionaryValue::get_string(
                    deep_serialized_value_dict.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    type_,
                );
            }
            rt::scoped!(
                UniquePtrDeepSerializedValue_2,
                deep_serialized_value = DeepSerializedValueBuilder::<2>::build(
                    DeepSerializedValueBuilder::<0>::set_type(&mut rt::scoped(DeepSerializedValue::create()).0, type_)
                )
            );
            let maybe_value: *mut Protocol::Value = {
                rt::temp!(t, String16);
                DictionaryValue::get(deep_serialized_value_dict.arrow(), {
                    String16::construct_from_str(t.p(), c"value".as_ptr());
                    t.live()
                })
            };
            if !maybe_value.is_null() {
                DeepSerializedValue::set_value(
                    deep_serialized_value.arrow(),
                    ((**(maybe_value as *const *const ValueVtable)).clone)(maybe_value),
                );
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
                DispatchResponse::construct_move(ret, response);
                return;
            }
            RemoteObject::set_deep_serialized_value(
                (*result).arrow(),
                UniquePtrDeepSerializedValue_2::new_move(&raw mut deep_serialized_value),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_table(
        this: *mut Self,
        table: Local<Object>,
        maybe_columns: MaybeLocal<Array>,
    ) -> UniquePtrRemoteObject_2 {
        let isolate = InspectedContext::isolate((*this).m_context);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = InspectedContext::context((*this).m_context);
        rt::scoped!(UniquePtrRemoteObject_2, remote_object = UniquePtrRemoteObject_2::new());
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
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(
            UniquePtrValueMirror,
            mirror = ValueMirror::create(context, Local::<Value>::from_local_object(table))
        );
        if !mirror.to_bool() {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(UniquePtrObjectPreview, preview = UniquePtrObjectPreview::new());
        let mut limit: i32 = 1000;
        // generatePreviewForTable
        let object = mirror.arrow() as *const ValueMirror;
        ((**(object as *const *const ValueMirrorVtable)).build_object_preview)(
            object,
            rt::same_bytes(context),
            true,
            &raw mut limit,
            &raw mut limit,
            &raw mut preview,
        );
        if !preview.to_bool() || Isolate::is_execution_terminating(isolate) {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(VectorString16Allocator, selected_columns = VectorString16Allocator::new());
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
                        UnorderedSetString16::find(&raw mut column_set, name),
                        UnorderedSetString16::end(&raw mut column_set),
                    ) {
                        UnorderedSetString16::insert_x(&raw mut column_set, name);
                        VectorString16Allocator::push_back_2(&raw mut selected_columns, name);
                    }
                }
                if Isolate::is_execution_terminating(isolate) {
                    return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                }
                i += 1;
            }
        }
        if !VectorString16Allocator::empty(&raw const selected_columns) {
            let range = ObjectPreview::get_properties(preview.arrow());
            for prop in rt::each(VectorPropertyPreview::begin(range).__i, VectorPropertyPreview::end(range).__i) {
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
                    rt::each(VectorPropertyPreview::begin(range_2).__i, VectorPropertyPreview::end(range_2).__i)
                {
                    if {
                        rt::temp!(t, String16);
                        PropertyPreview::get_name(t.p(), (*property).arrow());
                        eq_hash_const_iterator::<String16, String16>(
                            UnorderedSetString16::find(&raw mut column_set, t.live()),
                            UnorderedSetString16::end(&raw mut column_set),
                        )
                    } {
                        continue;
                    }
                    {
                        rt::temp!(t, String16);
                        *UnorderedMapPropertyPreview::index_move(&raw mut column_map, {
                            PropertyPreview::get_name(t.p(), (*property).arrow());
                            t.live()
                        }) = (*property).get();
                    }
                }
                rt::scoped!(
                    UniquePtrPropertyPreviewUniquePtrVector,
                    filtered = make_unique::<VectorPropertyPreview>(VectorPropertyPreview::new())
                );
                for column in rt::each(
                    VectorString16Allocator::begin(&raw mut selected_columns).__i,
                    VectorString16Allocator::end(&raw mut selected_columns).__i,
                ) {
                    if eq::<String16, *mut PropertyPreview>(
                        UnorderedMapPropertyPreview::find(&raw mut column_map, column),
                        UnorderedMapPropertyPreview::end(&raw mut column_map),
                    ) {
                        continue;
                    }
                    VectorPropertyPreview::push_back_move(
                        filtered.arrow(),
                        &mut rt::scoped(ProtocolObject::<PropertyPreview>::clone(*UnorderedMapPropertyPreview::index(
                            &raw mut column_map,
                            column,
                        )
                            as *const ProtocolObject<PropertyPreview>))
                        .0,
                    );
                }
                ObjectPreview::set_properties(
                    column_preview,
                    UniquePtrPropertyPreviewUniquePtrVector::new_move(&raw mut filtered),
                );
            }
        }
        RemoteObject::set_preview(remote_object.arrow(), UniquePtrObjectPreview::new_move(&raw mut preview));
        UniquePtrRemoteObject_2::new_move(&raw mut remote_object)
    }

    pub unsafe fn add_promise_callback(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        mut value: MaybeLocal<Value>,
        object_group: *const String16,
        mut wrap_options: UniquePtrWrapOptions,
        repl_mode: bool,
        mut callback: shared_ptr<EvaluateCallback>,
    ) {
        let _wrap_options = rt::guard(&raw mut wrap_options);
        let _callback = rt::guard(&raw mut callback);
        UnorderedSetEvaluateCallback::insert_x(&raw mut (*this).m_evaluate_callbacks, &raw const callback);
        // After stashing the shared_ptr in `m_evaluateCallback`, we reset `callback`.
        // `ProtocolPromiseHandler:add` can take longer than the life time of this
        // `InjectedScript` and we don't want `callback` to survive that.
        rt::scoped!(
            weak_ptr<EvaluateCallback>,
            weak_callback = weak_ptr::<EvaluateCallback>::from_shared_ptr(callback)
        );
        <shared_ptr<EvaluateCallback>>::reset(&raw mut callback);
        let _cmp = cmp_eq_impl_i32(weak_callback.use_count(), 1);
        rt::check!(_cmp, v8_fatal, c"weak_callback.use_count() == 1");
        if value.is_empty() {
            {
                rt::temp!(t, DispatchResponse);
                EvaluateCallback::send_failure(weak_ptr::<EvaluateCallback>::new_copy(weak_callback), this, {
                    DispatchResponse::internal_error(t.p());
                    t.live()
                });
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
            UniquePtrWrapOptions::new_move(&raw mut wrap_options),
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
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, DispatchResponse);
                EvaluateCallback::send_failure(
                    weak_ptr::<EvaluateCallback>::from_shared_ptr(
                        *UnorderedSetEvaluateCallback::begin(&raw mut (*this).m_evaluate_callbacks).deref(),
                    ),
                    this,
                    {
                        DispatchResponse::server_error(t_2.p(), {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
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
        let it = UnorderedSetEvaluateCallback::find(&raw mut (*this).m_evaluate_callbacks, &raw const callback);
        let _cmp = cmp_ne_impl_2::<__hash_const_iterator<*mut HashNodeEvaluateCallback>, *mut HashNodeEvaluateCallback>(
            it,
            UnorderedSetEvaluateCallback::end(&raw mut (*this).m_evaluate_callbacks),
        );
        rt::check!(_cmp, v8_fatal, c"it != m_evaluateCallbacks.end()");
        UnorderedSetEvaluateCallback::erase(&raw mut (*this).m_evaluate_callbacks, it);
    }

    pub unsafe fn find_object(
        ret: *mut DispatchResponse,
        this: *const Self,
        object_id: *const RemoteObjectId,
        out_object: *mut Local<Value>,
    ) {
        let it = UnorderedMapValueGlobal::find_const(&raw const (*this).m_id_to_wrapped_object, &(*object_id).id());
        if unordered_map::eq_hash_const_iterator::<i32, Global<Value>>(
            it,
            UnorderedMapValueGlobal::end_const(&raw const (*this).m_id_to_wrapped_object),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Could not find object with given id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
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
            String16::construct(ret);
            return;
        }
        let it = UnorderedMapString16::find_const(&raw const (*this).m_id_to_object_group_name, &(*object_id).id());
        if !unordered_map::eq_hash_const_iterator::<i32, String16>(
            it,
            UnorderedMapString16::end_const(&raw const (*this).m_id_to_object_group_name),
        ) {
            String16::construct_copy(ret, &raw const (*it.arrow()).second);
        } else {
            String16::construct(ret);
        }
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
        let it = UnorderedMapI32VectorString16::find(&raw mut (*this).m_name_to_object_group, object_group);
        if eq::<String16, VectorI32Allocator>(
            it,
            UnorderedMapI32VectorString16::end(&raw mut (*this).m_name_to_object_group),
        ) {
            return;
        }
        let range = &raw mut (*it.arrow()).second;
        for id in rt::values(VectorI32Allocator::begin(range).__i, VectorI32Allocator::end(range).__i) {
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
            rt::scoped!(UniquePtrRemoteObjectId, remote_object_id = UniquePtrRemoteObjectId::new());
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
                DispatchResponse::construct_move(ret, response);
                return;
            }
            if (*remote_object_id.arrow()).base.context_id() != InspectedContext::context_id((*this).m_context)
                || (*remote_object_id.arrow()).base.isolate_id() != Self::isolate_id(this)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Argument should belong to the same JavaScript world as target object".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            Self::find_object(ret, this, remote_object_id.deref(), result);
            return;
        }
        if CallArgument::has_value(call_argument) || CallArgument::has_unserializable_value(call_argument) {
            rt::object!(value = String16::construct());
            if CallArgument::has_value(call_argument) {
                rt::scoped!(VectorWasmType, json = VectorWasmType::new());
                {
                    rt::temp!(t, VectorWasmType);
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
                                String16::construct_with_characters_str(
                                    t.p(),
                                    VectorWasmType::data(&raw mut json) as *const i8,
                                    VectorWasmType::size(&raw const json),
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
                    String16::assign_move(value, t_4.live());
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
                if {
                    rt::temp!(t, String16);
                    String16::construct_copy(t.p(), &raw const unserializable_value);
                    is_resolvable_number_like(t.live())
                } {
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
                        String16::assign_move(value, t_3.live());
                    }
                } else {
                    String16::assign(value, &raw const unserializable_value);
                }
            }
            if !MaybeLocal::<Value>::to_local(
                &V8InspectorImpl::compile_and_run_internal_script(
                    InspectedContext::inspector((*this).m_context),
                    InspectedContext::context((*this).m_context),
                    to_v8_string(InspectedContext::isolate((*this).m_context), value),
                ),
                result,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Couldn't parse value object in call argument".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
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
        rt::scoped!(UniquePtrRemoteObject_2, wrapped = UniquePtrRemoteObject_2::new());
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
            DispatchResponse::construct_move(ret, response);
            return;
        }
        ExceptionDetails::set_exception(exception_details, UniquePtrRemoteObject_2::new_move(&raw mut wrapped));
        DispatchResponse::success(ret);
    }

    pub unsafe fn create_exception_details(
        ret: *mut DispatchResponse,
        this: *mut Self,
        try_catch: *const TryCatch,
        object_group: *const String16,
        result: *mut UniquePtrExceptionDetails,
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
        result: *mut UniquePtrExceptionDetails,
    ) {
        let mut message_text = rt::room!(String16);
        if message.base.base.is_empty() {
            String16::construct(&raw mut message_text);
        } else {
            to_protocol_string(
                &raw mut message_text,
                InspectedContext::isolate((*this).m_context),
                Message::get(Local::<Message>::arrow(&raw const message)),
            );
        }
        let _message_text = rt::guard(&raw mut message_text);
        rt::scoped!(
            UniquePtrExceptionDetails,
            exception_details = {
                rt::temp!(t, ExceptionDetailsBuilder<0>);
                rt::temp!(t_2, String16);
                *t.p() = ExceptionDetails::create();
                ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(
                    ExceptionDetailsBuilder::<6>::set_line_number(
                        ExceptionDetailsBuilder::<2>::set_text(
                            ExceptionDetailsBuilder::<0>::set_exception_id(
                                t.live(),
                                V8InspectorImpl::next_exception_id(InspectedContext::inspector((*this).m_context))
                                    as i32,
                            ),
                            {
                                if exception.base.base.is_empty() {
                                    String16::construct_copy(t_2.p(), &raw const message_text);
                                } else {
                                    String16::construct_from_str(t_2.p(), c"Uncaught".as_ptr());
                                }
                                t_2.live()
                            },
                        ),
                        if message.base.base.is_empty() {
                            0
                        } else {
                            Message::get_line_number(
                                Local::<Message>::arrow(&raw const message),
                                InspectedContext::context((*this).m_context),
                            )
                            .from_maybe(&1)
                            .wrapping_sub(1)
                        },
                    ),
                    if message.base.base.is_empty() {
                        0
                    } else {
                        Message::get_start_column_with_context(
                            Local::<Message>::arrow(&raw const message),
                            InspectedContext::context((*this).m_context),
                        )
                        .from_maybe(&0)
                    },
                ))
            }
        );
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
                rt::scoped!(
                    UniquePtrV8StackTraceImpl,
                    v8_stack_trace = V8Debugger::create_stack_trace(
                        V8InspectorImpl::debugger(InspectedContext::inspector((*this).m_context)),
                        stack_trace
                    )
                );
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
            DispatchResponse::construct_move(ret, response);
            return;
        }
        UniquePtrExceptionDetails::assign_move::<(), ()>(result, &raw mut exception_details);
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_evaluate_result(
        ret: *mut DispatchResponse,
        this: *mut Self,
        maybe_result_value: MaybeLocal<Value>,
        try_catch: *const TryCatch,
        object_group: *const String16,
        wrap_options: *const WrapOptions,
        throw_on_side_effect: bool,
        result: *mut UniquePtrRemoteObject_2,
        exception_details: *mut UniquePtrExceptionDetails,
    ) {
        let mut result_value = Local::<Value>::new();
        if !TryCatch::has_caught(try_catch) {
            if !MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut result_value) {
                if !TryCatch::can_continue(try_catch) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                DispatchResponse::internal_error(ret);
                return;
            }
            rt::object!(response = DispatchResponse::success());
            {
                rt::scoped!(optional_2<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope>, side_effect_check_scope = optional_2::<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope>::new());
                if throw_on_side_effect {
                    optional_2::<SideEffectCheckScope, OptionalMoveBaseSideEffectCheckScope>::emplace_3::<Isolate>(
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
                DispatchResponse::construct_move(ret, response);
                return;
            }
        }
        if TryCatch::has_terminated(try_catch) || !TryCatch::can_continue(try_catch) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Execution was terminated".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let exception = TryCatch::exception(try_catch);
        if !throw_on_side_effect {
            let object = V8InspectorImpl::client(InspectedContext::inspector((*this).m_context));
            ((**(object as *const *const V8InspectorClientVtable)).dispatch_error)(
                object,
                rt::same_bytes(InspectedContext::context((*this).m_context)),
                rt::same_bytes(TryCatch::message(try_catch)),
                rt::same_bytes(exception),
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
                        DispatchResponse::construct_move(ret, response);
                        return;
                    }
                    Self::create_exception_details(ret, this, side_effect_try_catch, object_group, exception_details);
                    return;
                }
                if TryCatch::has_terminated(side_effect_try_catch) || !TryCatch::can_continue(side_effect_try_catch) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Execution was terminated".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                DispatchResponse::construct_move(ret, response);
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
                DispatchResponse::construct_move(ret, response);
                return;
            }
        }
        {
            rt::temp!(t, DispatchResponse);
            Self::create_exception_details(t.p(), this, try_catch, object_group, exception_details);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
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
        (*this).vptr = &raw const INJECTED_SCRIPT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_injected_script = <shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).m_inspected_context = <shared_ptr<InspectedContext>>::new();
        (*this).m_handle_scope = HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector));
        TryCatch::construct(&raw mut (*this).m_try_catch, V8InspectorImpl::isolate((*this).m_inspector));
        (*this).m_context = Local::<Context>::new();
        (*this).m_command_line_api_scope = UniquePtrCommandLineAPIScope::new();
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
        ((**(this as *const *const InjectedScriptScopeVtable)).find_injected_script)(response, this, session);
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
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
        UniquePtrCommandLineAPIScope::reset::<()>(&raw mut (*this).m_command_line_api_scope, p);
    }

    pub unsafe fn ignore_exceptions_and_mute_console(this: *mut Self) {
        (*this).m_ignore_exceptions_and_mute_console = true;
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).mute_metrics)(object, (*this).m_context_group_id);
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

    pub unsafe fn pretend_user_gesture(this: *mut Self) {
        (*this).m_user_gesture = true;
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).begin_user_gesture)(object);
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
        UniquePtrCommandLineAPIScope::reset::<()>(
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

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const INJECTED_SCRIPT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        if TryCatch::has_terminated(&raw const (*this).m_try_catch) {
            V8Debugger::report_termination(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if (*this).m_ignore_exceptions_and_mute_console {
            Self::set_pause_on_exceptions_state(this, (*this).m_previous_pause_on_exceptions_state);
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).unmute_metrics)(object, (*this).m_context_group_id);
            V8InspectorImpl::unmute_exceptions((*this).m_inspector, (*this).m_context_group_id);
        }
        if (*this).m_user_gesture {
            let object = V8InspectorImpl::client((*this).m_inspector);
            ((**(object as *const *const V8InspectorClientVtable)).end_user_gesture)(object);
        }
        Self::cleanup(this);
        UniquePtrCommandLineAPIScope::destroy_2::<()>(&raw mut (*this).m_command_line_api_scope);
        TryCatch::destroy(&raw mut (*this).m_try_catch);
        HandleScope::destroy(&raw mut (*this).m_handle_scope);
        <shared_ptr<InspectedContext>>::destroy(&raw mut (*this).m_inspected_context);
        <shared_ptr<InjectedScript>>::destroy(&raw mut (*this).m_injected_script);
    }
}

impl InjectedScriptContextScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl, execution_context_id: i32) {
        InjectedScriptScope::construct(this as *mut InjectedScriptScope, session);
        (*this).vptr = &raw const INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_execution_context_id = execution_context_id;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const INJECTED_SCRIPT_CONTEXT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.vptr = &raw const OBJECT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_remote_object_id, remote_object_id);
        String16::construct(&raw mut (*this).m_object_group_name);
        (*this).m_object = Local::<Value>::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const OBJECT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).m_object_group_name);
        String16::destroy(&raw mut (*this).m_remote_object_id);
        InjectedScriptScope::destroy(this as *mut InjectedScriptScope);
    }

    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        rt::scoped!(UniquePtrRemoteObjectId, remote_id = UniquePtrRemoteObjectId::new());
        rt::object!(
            DispatchResponse,
            response = RemoteObjectId::parse(&raw const (*this).m_remote_object_id, &raw mut remote_id)
        );
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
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
            DispatchResponse::construct_move(ret, response);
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
            DispatchResponse::construct_move(ret, response);
            return;
        }
        <shared_ptr<InjectedScript>>::assign(&raw mut (*this).base.m_injected_script, injected_script);
        DispatchResponse::success(ret);
    }
}

impl CallFrameScope {
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl, remote_object_id: *const String16) {
        InjectedScriptScope::construct(this as *mut InjectedScriptScope, session);
        (*this).base.vptr = &raw const CALL_FRAME_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_remote_call_frame_id, remote_object_id);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CALL_FRAME_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).m_remote_call_frame_id);
        InjectedScriptScope::destroy(this as *mut InjectedScriptScope);
    }

    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
    ) {
        rt::scoped!(UniquePtrRemoteCallFrameId, remote_id = UniquePtrRemoteCallFrameId::new());
        rt::object!(
            DispatchResponse,
            response = RemoteCallFrameId::parse(&raw const (*this).m_remote_call_frame_id, &raw mut remote_id)
        );
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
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

    pub unsafe fn bind_object(ret: *mut String16, this: *mut Self, value: Local<Value>, group_name: *const String16) {
        if (*this).m_last_bound_object_id <= 0 {
            (*this).m_last_bound_object_id = 1;
        }
        let id = (*this).m_last_bound_object_id;
        (*this).m_last_bound_object_id = id.wrapping_add(1);
        PersistentBase::<Value>::reset_with_isolate(
            UnorderedMapValueGlobal::index(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            InspectedContext::isolate((*this).m_context),
            &raw const value,
        );
        PersistentBase::<Value>::annotate_strong_retainer(
            UnorderedMapValueGlobal::index(&raw mut (*this).m_id_to_wrapped_object, &raw const id)
                as *mut PersistentBase<Value>,
            GLOBAL_HANDLE_LABEL.p() as *const i8,
        );
        if !String16::is_empty(group_name) && id > 0 {
            String16::assign(
                UnorderedMapString16::index(&raw mut (*this).m_id_to_object_group_name, &raw const id),
                group_name,
            );
            VectorI32Allocator::push_back(
                UnorderedMapI32VectorString16::index(&raw mut (*this).m_name_to_object_group, group_name),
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
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Cannot find context with specified id".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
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
        MapProtocolPromiseHandler::destroy_6(&raw mut (*this).m_promise_handlers);
    }

    pub unsafe fn create(
        this: *mut Self,
        args: *mut *mut V8InspectorSessionImpl,
        args_2: *mut i32,
        args_3: *const String16,
        args_4: *mut UniquePtrWrapOptions,
        args_5: *mut bool,
        args_6: *mut weak_ptr<EvaluateCallback>,
        args_7: *mut Local<Promise>,
    ) -> isize {
        let v = (*this).m_last_used_id;
        (*this).m_last_used_id = v.wrapping_add(1);
        let mut id = v;
        let p = rt::operator_new(size_of::<ProtocolPromiseHandler>()) as *mut ProtocolPromiseHandler;
        ProtocolPromiseHandler::construct(
            p,
            *args,
            *args_2,
            args_3,
            UniquePtrWrapOptions::new_move(args_4),
            *args_5,
            weak_ptr::<EvaluateCallback>::new_copy(*args_6),
            *args_7,
        );
        let mut handler = p;
        MapProtocolPromiseHandler::emplace_2::<
            *mut ProtocolPromiseHandler,
            *mut isize,
            *mut *mut ProtocolPromiseHandler,
            allocator<TreeNodeProtocolPromiseHandler>,
        >(&raw mut (*this).m_promise_handlers, &raw mut id, &raw mut handler);
        id
    }

    pub unsafe fn discard(this: *mut Self, id: isize, reason: DiscardReason) {
        let iter = MapProtocolPromiseHandler::find(&raw mut (*this).m_promise_handlers, &raw const id);
        let _cmp = cmp_ne_impl_2::<
            __map_iterator<TreeIteratorProtocolPromiseHandler>,
            TreeIteratorProtocolPromiseHandler,
        >(iter, MapProtocolPromiseHandler::end(&raw mut (*this).m_promise_handlers));
        rt::check!(_cmp, v8_fatal, c"iter != m_promiseHandlers.end()");
        let handler = (*__map_iterator::<TreeIteratorProtocolPromiseHandler>::arrow(&raw const iter)).second.get();
        match reason {
            DiscardReason::PromiseCollected => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::server_error(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Promise was collected".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                Self::send_failure(this, handler, t_2.live());
            }
            DiscardReason::TearDown => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::server_error(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Tearing down inspector/session/context".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                Self::send_failure(this, handler, t_2.live());
            }
            DiscardReason::Fulfilled => {
                // Do nothing.
            }
        }
        MapProtocolPromiseHandler::erase_k_4(&raw mut (*this).m_promise_handlers, &raw const id);
    }

    pub unsafe fn get(this: *const Self, id: isize) -> *mut ProtocolPromiseHandler {
        let iter = MapProtocolPromiseHandler::find_const(&raw const (*this).m_promise_handlers, &raw const id);
        if eq_tree_const_iterator::<isize, UniquePtrProtocolPromiseHandler, TreeNodeProtocolPromiseHandler>(
            iter,
            MapProtocolPromiseHandler::end_const(&raw const (*this).m_promise_handlers),
        ) {
            return std::ptr::null_mut::<ProtocolPromiseHandler>();
        }
        (*__map_const_iterator::<TreeConstIteratorIsizeValueTypeProtocolPromiseHandler>::arrow(&raw const iter))
            .second
            .get()
    }

    pub unsafe fn make_weak_for_context(this: *mut Self, execution_context_id: i32) {
        let mut begin = MapProtocolPromiseHandler::begin(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end(&raw mut (*this).m_promise_handlers);
        while ne::<isize, UniquePtrProtocolPromiseHandler, TreeNodeProtocolPromiseHandler>(begin, end) {
            let parts = __map_iterator::<TreeIteratorProtocolPromiseHandler>::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_execution_context_id == execution_context_id {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            __map_iterator::<TreeIteratorProtocolPromiseHandler>::inc(&raw mut begin);
        }
    }

    pub unsafe fn make_weak_for_object_group(this: *mut Self, session_id: i32, object_group: *const String16) {
        let mut begin = MapProtocolPromiseHandler::begin(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end(&raw mut (*this).m_promise_handlers);
        while ne::<isize, UniquePtrProtocolPromiseHandler, TreeNodeProtocolPromiseHandler>(begin, end) {
            let parts = __map_iterator::<TreeIteratorProtocolPromiseHandler>::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_session_id == session_id
                && String16::eq(&raw const (*(*handler).arrow()).m_object_group, object_group)
            {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            __map_iterator::<TreeIteratorProtocolPromiseHandler>::inc(&raw mut begin);
        }
    }

    pub unsafe fn make_weak_for_session(this: *mut Self, session_id: i32) {
        let mut begin = MapProtocolPromiseHandler::begin(&raw mut (*this).m_promise_handlers);
        let end = MapProtocolPromiseHandler::end(&raw mut (*this).m_promise_handlers);
        while ne::<isize, UniquePtrProtocolPromiseHandler, TreeNodeProtocolPromiseHandler>(begin, end) {
            let parts = __map_iterator::<TreeIteratorProtocolPromiseHandler>::deref(&raw const begin);
            let id = &raw const (*parts).first;
            let handler = &raw mut (*parts).second;
            if (*(*handler).arrow()).m_session_id == session_id {
                ProtocolPromiseHandler::make_weak((*handler).arrow(), *id);
            }
            __map_iterator::<TreeIteratorProtocolPromiseHandler>::inc(&raw mut begin);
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
        EvaluateCallback::send_failure(
            weak_ptr::<EvaluateCallback>::new_copy((*handler).m_callback),
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            response,
        );
    }

    pub unsafe fn discard_all(this: *mut Self) {
        while !MapProtocolPromiseHandler::empty(&raw const (*this).m_promise_handlers) {
            Self::discard(
                this,
                (*__map_iterator::<TreeIteratorProtocolPromiseHandler>::arrow(&MapProtocolPromiseHandler::begin(
                    &raw mut (*this).m_promise_handlers,
                )))
                .first,
                DiscardReason::TearDown,
            );
        }
        check!(MapProtocolPromiseHandler::empty(&raw const (*this).m_promise_handlers), c"m_promiseHandlers.empty()");
    }
}
