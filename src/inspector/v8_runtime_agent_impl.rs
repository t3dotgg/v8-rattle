//
// Copyright (C) 2011 Google Inc. All rights reserved.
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
// From src/inspector/v8-runtime-agent-impl.cc, src/inspector/v8-runtime-agent-impl.h

use crate::gen_::src::inspector::protocol::Protocol;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallback, AwaitPromiseCallbackImpl, Backend, BackendEvaluateCallback, CallFunctionOnCallback,
    CallFunctionOnCallbackImpl, EvaluateCallbackImpl, ExceptionDetails, ExecutionContextDescription,
    ExecutionContextDescriptionBuilder, Frontend, ID_ONLY, RemoteObject, RunScriptCallback, RunScriptCallbackImpl,
    SERIALIZATION_ENUM_DEEP, SERIALIZATION_ENUM_JSON, SerializationOptions, TerminateExecutionCallback,
    TerminateExecutionCallbackImpl,
};
use crate::include::cppgc::heap_statistics;
use crate::include::cppgc::heap_statistics::DetailLevel;
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::ClientTrustLevel;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Integer, Name, String, null};
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_script::{Script, UnboundScript};
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    Delete, NewWithPMockTaskRunner, UniquePtrScript, UniquePtrString16Vector, __shared_ptr_pointer, allocator,
    default_delete, make_unique, make_unique_4, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::{OptionalString16, __optional_destruct_base, __optional_storage_base, optional};
use crate::lib::span::span;
use crate::lib::string::{add_str, string};
use crate::lib::type_traits::CallWithArgs;
use crate::lib::unordered_map::{UnorderedMapI32UnorderedSet, UnorderedMapScript, eq};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorCallArgument, VectorInternalPropertyDescriptor, VectorPrivatePropertyDescriptor, VectorPropertyDescriptor,
    VectorStringGlobal, vector,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::vector::vector_of;
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{
    EvaluateGlobalMode, SideEffectCheckScope, call_function_on, create_message_from_exception, evaluate_global,
    get_inspector, global_lexical_scope_names, throw_side_effect_error,
};
use crate::src::inspector::injected_script::{
    EvaluateCallback, InjectedScript, InjectedScriptContextScope, InjectedScriptScope, ObjectScope,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, add};
use crate::src::inspector::string_util::{to_protocol_string, to_v8_string, to_v8_string_internalized_str};
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::{EvaluateScope, V8InspectorImpl};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::convert_json_to_cbor_u16;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::V8InspectorClient;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_debugger_barrier: shared_ptr<V8DebuggerBarrier>,
    pub m_enabled: bool,
    pub m_compiled_scripts: UnorderedMapScript,
    /// Binding name -> executionContextIds mapping.
    pub m_active_bindings: UnorderedMapI32UnorderedSet,
}

impl V8RuntimeAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8RuntimeAgentImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).m_enabled }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImplVtable {
    pub destroy: unsafe fn(*mut V8RuntimeAgentImpl),
    pub delete: unsafe fn(*mut V8RuntimeAgentImpl),
    pub await_promise: unsafe fn(*mut V8RuntimeAgentImpl, *const String16, u16, u16, usize),
    pub call_function_on: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut OptionalString16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
        *mut OptionalString16,
        u16,
        *mut OptionalString16,
        usize,
        usize,
    ),
    pub compile_script: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        *const String16,
        bool,
        usize,
        *mut OptionalString16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub discard_console_entries: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub evaluate: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut OptionalString16,
        u16,
        u16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional<f64>,
        u16,
        u16,
        u16,
        *mut OptionalString16,
        usize,
        usize,
    ),
    pub get_isolate_id: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *mut String16),
    pub get_heap_usage:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *mut f64, *mut f64, *mut f64, *mut f64),
    pub get_properties: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        u16,
        u16,
        u16,
        u16,
        *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
        *mut unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
        *mut unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub global_lexical_scope_names:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, usize, *mut UniquePtrString16Vector),
    pub query_objects: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub release_object: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub release_object_group: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub run_if_waiting_for_debugger: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub run_script: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        usize,
        *mut OptionalString16,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
    ),
    pub set_custom_object_formatter_enabled: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, bool),
    pub set_max_call_stack_size_to_capture: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, i32),
    pub terminate_execution: unsafe fn(*mut V8RuntimeAgentImpl, usize),
    pub add_binding:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16, usize, *mut OptionalString16),
    pub remove_binding: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub get_exception_details: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
}

pub static V8_RUNTIME_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8RuntimeAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8RuntimeAgentImplVtable {
            destroy: V8RuntimeAgentImpl::destroy,
            delete: |p0| unsafe {
                V8RuntimeAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            await_promise: |p0, p1, p2, p3, p4| unsafe {
                V8RuntimeAgentImpl::await_promise(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            call_function_on: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14| unsafe {
                V8RuntimeAgentImpl::call_function_on(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                    p10,
                    rt::same_bytes(p11),
                    p12,
                    rt::same_bytes(p13),
                    rt::same_bytes(p14),
                )
            },
            compile_script: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8RuntimeAgentImpl::compile_script(p0, p1, p2, p3, p4, rt::same_bytes(p5), p6, p7)
            },
            disable: V8RuntimeAgentImpl::disable,
            discard_console_entries: V8RuntimeAgentImpl::discard_console_entries,
            enable: V8RuntimeAgentImpl::enable,
            evaluate: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, p15, p16, p17| unsafe {
                V8RuntimeAgentImpl::evaluate(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                    rt::same_bytes(p10),
                    p11,
                    rt::same_bytes(p12),
                    rt::same_bytes(p13),
                    rt::same_bytes(p14),
                    p15,
                    rt::same_bytes(p16),
                    rt::same_bytes(p17),
                )
            },
            get_isolate_id: V8RuntimeAgentImpl::get_isolate_id,
            get_heap_usage: V8RuntimeAgentImpl::get_heap_usage,
            get_properties: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                V8RuntimeAgentImpl::get_properties(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    p7,
                    p8,
                    p9,
                    p10,
                )
            },
            global_lexical_scope_names: |p0, p1, p2, p3| unsafe {
                V8RuntimeAgentImpl::global_lexical_scope_names(p0, p1, rt::same_bytes(p2), p3)
            },
            query_objects: V8RuntimeAgentImpl::query_objects,
            release_object: V8RuntimeAgentImpl::release_object,
            release_object_group: V8RuntimeAgentImpl::release_object_group,
            run_if_waiting_for_debugger: V8RuntimeAgentImpl::run_if_waiting_for_debugger,
            run_script: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
                V8RuntimeAgentImpl::run_script(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                )
            },
            set_custom_object_formatter_enabled: V8RuntimeAgentImpl::set_custom_object_formatter_enabled,
            set_max_call_stack_size_to_capture: V8RuntimeAgentImpl::set_max_call_stack_size_to_capture,
            terminate_execution: |p0, p1| unsafe { V8RuntimeAgentImpl::terminate_execution(p0, rt::same_bytes(p1)) },
            add_binding: |p0, p1, p2, p3, p4| unsafe {
                V8RuntimeAgentImpl::add_binding_string16(p0, p1, p2, rt::same_bytes(p3), p4)
            },
            remove_binding: V8RuntimeAgentImpl::remove_binding,
            get_exception_details: V8RuntimeAgentImpl::get_exception_details,
        },
    },));

rt::forward!(V8RuntimeAgentImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub static CUSTOM_OBJECT_FORMATTER_ENABLED: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"customObjectFormatterEnabled"));

pub static MAX_CALL_STACK_SIZE_TO_CAPTURE: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"maxCallStackSizeToCapture"));

pub static RUNTIME_ENABLED: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"runtimeEnabled"));

pub static CONTEXT_BINDINGS: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"contextBindings"));

pub static GLOBAL_BINDINGS: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"globalBindings"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper<ProtocolCallback> {
    pub base: EvaluateCallback,
    pub m_callback: unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>,
}

impl<ProtocolCallback: Copy> EvaluateCallbackWrapper<ProtocolCallback> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const EvaluateCallbackWrapperVtable<ProtocolCallback>)).delete)(this)
    }

    #[inline]
    pub unsafe fn wrap(
        mut callback: unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>,
    ) -> shared_ptr<EvaluateCallback>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
        unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>: rt::Destroy,
        __shared_ptr_pointer<*mut Self, shared_ptr_shared_ptr_default_delete<EvaluateCallback, Self>, allocator<Self>>:
            NewWithPMockTaskRunner<Self, EvaluateCallback>,
        Self: New<ProtocolCallback>,
    {
        let _callback = rt::guard(&raw mut callback);
        <shared_ptr<EvaluateCallback>>::with_p_2::<EvaluateCallbackWrapper<ProtocolCallback>>(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            <Self as New<ProtocolCallback>>::new(
                unique_ptr::<ProtocolCallback, default_delete<ProtocolCallback>>::new_move(&raw mut callback),
            ),
        ))
    }

    #[inline]
    pub unsafe fn send_success<T: Copy>(
        this: *mut Self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) where
        T: SendSuccess,
    {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        <T as SendSuccess>::send_success(
            (*this).m_callback.arrow() as *mut T,
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut result),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
    }
}

impl EvaluateCallbackWrapper<AwaitPromiseCallback> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_AWAIT_PROMISE_CALLBACK_VTABLE);
        unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::destroy::<(), (), ()>(
            &raw mut (*this).m_callback,
        );
        EvaluateCallback::destroy(this as *mut EvaluateCallback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        AwaitPromiseCallbackImpl::send_failure((*this).m_callback.arrow() as *mut AwaitPromiseCallbackImpl, response);
    }

    #[inline]
    pub unsafe fn new(mut callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: EvaluateCallback::new(),
            m_callback: unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::new_move(
                &raw mut callback,
            ),
        };
        this.base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_AWAIT_PROMISE_CALLBACK_VTABLE);
        this
    }
}

impl EvaluateCallbackWrapper<CallFunctionOnCallback> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE);
        unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::destroy::<(), (), ()>(
            &raw mut (*this).m_callback,
        );
        EvaluateCallback::destroy(this as *mut EvaluateCallback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        CallFunctionOnCallbackImpl::send_failure(
            (*this).m_callback.arrow() as *mut CallFunctionOnCallbackImpl,
            response,
        );
    }

    #[inline]
    pub unsafe fn new(
        mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
    ) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: EvaluateCallback::new(),
            m_callback: unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::new_move(
                &raw mut callback,
            ),
        };
        this.base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE);
        this
    }
}

impl EvaluateCallbackWrapper<BackendEvaluateCallback> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE);
        unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::destroy::<(), (), ()>(
            &raw mut (*this).m_callback,
        );
        EvaluateCallback::destroy(this as *mut EvaluateCallback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        EvaluateCallbackImpl::send_failure((*this).m_callback.arrow() as *mut EvaluateCallbackImpl, response);
    }

    #[inline]
    pub unsafe fn new(
        mut callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>,
    ) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: EvaluateCallback::new(),
            m_callback: unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::new_move(
                &raw mut callback,
            ),
        };
        this.base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE);
        this
    }
}

impl EvaluateCallbackWrapper<RunScriptCallback> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE);
        unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::destroy::<(), (), ()>(
            &raw mut (*this).m_callback,
        );
        EvaluateCallback::destroy(this as *mut EvaluateCallback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        RunScriptCallbackImpl::send_failure((*this).m_callback.arrow() as *mut RunScriptCallbackImpl, response);
    }

    #[inline]
    pub unsafe fn new(mut callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: EvaluateCallback::new(),
            m_callback: unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::new_move(&raw mut callback),
        };
        this.base.vptr = rt::table!(EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE);
        this
    }
}

impl<ProtocolCallback: Copy> Delete<(), (), ()> for EvaluateCallbackWrapper<ProtocolCallback> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { EvaluateCallbackWrapper::<ProtocolCallback>::delete(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapperVtable<ProtocolCallback> {
    pub destroy: unsafe fn(*mut EvaluateCallbackWrapper<ProtocolCallback>),
    pub delete: unsafe fn(*mut EvaluateCallbackWrapper<ProtocolCallback>),
    pub send_success: unsafe fn(*mut EvaluateCallbackWrapper<ProtocolCallback>, usize, usize),
    pub send_failure: unsafe fn(*mut EvaluateCallbackWrapper<ProtocolCallback>, *const DispatchResponse),
}

pub static EVALUATE_CALLBACK_WRAPPER_AWAIT_PROMISE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<AwaitPromiseCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<AwaitPromiseCallback> {
        destroy: EvaluateCallbackWrapper::<AwaitPromiseCallback>::destroy,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper::<AwaitPromiseCallback>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_success: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper::<AwaitPromiseCallback>::send_success::<AwaitPromiseCallbackImpl>(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        send_failure: EvaluateCallbackWrapper::<AwaitPromiseCallback>::send_failure,
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<CallFunctionOnCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<CallFunctionOnCallback> {
        destroy: EvaluateCallbackWrapper::<CallFunctionOnCallback>::destroy,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper::<CallFunctionOnCallback>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_success: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper::<CallFunctionOnCallback>::send_success::<CallFunctionOnCallbackImpl>(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        send_failure: EvaluateCallbackWrapper::<CallFunctionOnCallback>::send_failure,
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<BackendEvaluateCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<BackendEvaluateCallback> {
        destroy: EvaluateCallbackWrapper::<BackendEvaluateCallback>::destroy,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper::<BackendEvaluateCallback>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_success: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper::<BackendEvaluateCallback>::send_success::<EvaluateCallbackImpl>(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        send_failure: EvaluateCallbackWrapper::<BackendEvaluateCallback>::send_failure,
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<RunScriptCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<RunScriptCallback> {
        destroy: EvaluateCallbackWrapper::<RunScriptCallback>::destroy,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper::<RunScriptCallback>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_success: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper::<RunScriptCallback>::send_success::<RunScriptCallbackImpl>(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        send_failure: EvaluateCallbackWrapper::<RunScriptCallback>::send_failure,
    },
},));

pub trait New<ProtocolCallback>: Sized {
    unsafe fn new(callback: unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>) -> Self;
}

pub trait SendSuccess: Sized {
    unsafe fn send_success(
        this: *mut Self,
        result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    );
}

rt::forward!(EvaluateCallbackWrapper<AwaitPromiseCallback> as New<AwaitPromiseCallback>: new(callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) -> Self = EvaluateCallbackWrapper::<AwaitPromiseCallback>::new);
rt::forward!(EvaluateCallbackWrapper<CallFunctionOnCallback> as New<CallFunctionOnCallback>: new(callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>) -> Self = EvaluateCallbackWrapper::<CallFunctionOnCallback>::new);
rt::forward!(EvaluateCallbackWrapper<BackendEvaluateCallback> as New<BackendEvaluateCallback>: new(callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>) -> Self = EvaluateCallbackWrapper::<BackendEvaluateCallback>::new);
rt::forward!(EvaluateCallbackWrapper<RunScriptCallback> as New<RunScriptCallback>: new(callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) -> Self = EvaluateCallbackWrapper::<RunScriptCallback>::new);

pub trait SendFailure: Sized {
    unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse);
}

pub unsafe fn wrap_evaluate_result_async<ProtocolCallback: Copy, T: Copy>(
    injected_script: *mut InjectedScript,
    maybe_result_value: MaybeLocal<Value>,
    try_catch: *const TryCatch,
    object_group: *const String16,
    wrap_options: *const WrapOptions,
    throw_on_side_effect: bool,
    callback: *mut ProtocolCallback,
) -> bool
where
    T: SendSuccess + SendFailure,
{
    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
    rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
    rt::object!(
        DispatchResponse,
        response = InjectedScript::wrap_evaluate_result(
            injected_script,
            maybe_result_value,
            try_catch,
            object_group,
            wrap_options,
            throw_on_side_effect,
            &raw mut result,
            &raw mut exception_details
        )
    );
    if DispatchResponse::is_success(response) {
        <T as SendSuccess>::send_success(
            callback as *mut T,
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut result),
            unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut exception_details),
        );
        return true;
    }
    <T as SendFailure>::send_failure(callback as *mut T, response);
    false
}

/// Side-effect-free evaluation (`throwOnSideEffect`) does not run microtasks,
/// since awaiting a promise or assimilating an arbitrary thenable would run
/// user code outside of the side-effect check. Instead, only unwrap the result
/// if it is an already fulfilled `v8::Promise` (e.g. an `async` function or a
/// REPL mode script that completed synchronously), and report a possible side
/// effect otherwise.
pub unsafe fn unwrap_promise_for_side_effect_free_evaluate(
    scope: *mut InjectedScriptScope,
    maybe_result_value: MaybeLocal<Value>,
    repl_mode: bool,
) -> MaybeLocal<Value> {
    let mut value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut value)
        || !Value::is_promise(Local::<Value>::arrow(&raw const value))
        || !matches!(Promise::state(Local::<Promise>::arrow(&value.as_promise())), PromiseState::Fulfilled)
    {
        throw_side_effect_error(InjectedScriptScope::context(scope));
        return MaybeLocal::new();
    }
    let mut result = Promise::result(Local::<Promise>::arrow(&value.as_promise()));
    if repl_mode {
        let isolate = InspectedContext::isolate(InjectedScript::context(InjectedScriptScope::injected_script(scope)));
        rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(isolate));
        let mut object = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(
            &Value::to_object(Local::<Value>::arrow(&raw const result), InjectedScriptScope::context(scope)),
            &raw mut object,
        ) {
            return MaybeLocal::new();
        }
        let dot_repl_result = to_v8_string_internalized_str(isolate, c".repl_result".as_ptr());
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const object),
                InjectedScriptScope::context(scope),
                Local::<Value>::from_local(dot_repl_result),
            ),
            &raw mut result,
        ) {
            return MaybeLocal::new();
        }
    }
    MaybeLocal::from_local(result)
}

pub unsafe fn inner_call_function_on(
    session: *mut V8InspectorSessionImpl,
    scope: *mut InjectedScriptScope,
    recv: Local<Value>,
    expression: *const String16,
    mut optional_arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
    silent: bool,
    mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
    user_gesture: bool,
    await_promise: bool,
    object_group: *const String16,
    throw_on_side_effect: bool,
    mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
) {
    let _optional_arguments = rt::guard(&raw mut optional_arguments);
    let _wrap_options = rt::guard(&raw mut wrap_options);
    let _callback = rt::guard(&raw mut callback);
    let inspector = V8InspectorSessionImpl::inspector(session);
    rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::new(V8InspectorImpl::isolate(inspector)));
    if optional_arguments.to_bool() {
        let arguments = optional_arguments.deref();
        let argc = VectorCallArgument::size(arguments) as i32;
        LocalVector::<Value>::resize(&raw mut args, argc as usize);
        for i in 0..argc {
            rt::object!(
                DispatchResponse,
                response = InjectedScript::resolve_call_argument(
                    InjectedScriptScope::injected_script(scope),
                    (*VectorCallArgument::index_mut(arguments, i as usize)).get(),
                    LocalVector::<Value>::index(&raw mut args, i as usize)
                )
            );
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
        }
    }
    if silent {
        InjectedScriptScope::ignore_exceptions_and_mute_console(scope);
    }
    if user_gesture {
        InjectedScriptScope::pretend_user_gesture(scope);
    }
    // Temporarily enable allow evals for inspector.
    InjectedScriptScope::allow_code_generation_from_strings(scope);
    let mut maybe_function_value = MaybeLocal::<Value>::new();
    let mut function_script = Local::<Script>::new();
    if {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        MaybeLocal::<Script>::to_local(
            &V8InspectorImpl::compile_script(
                inspector,
                InjectedScriptScope::context(scope),
                {
                    String16::add(
                        t_3.p(),
                        {
                            add(t.p(), c"(".as_ptr(), expression);
                            t.live()
                        },
                        {
                            String16::construct_from_str(t_2.p(), c")".as_ptr());
                            t_2.live()
                        },
                    );
                    t_3.live()
                },
                {
                    *t_4.p() = String16::new();
                    t_4.live()
                },
            ),
            &raw mut function_script,
        )
    } {
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                InjectedScriptScope::context(scope),
                if throw_on_side_effect {
                    MicrotasksScopeType::DoNotRunMicrotasks
                } else {
                    MicrotasksScopeType::RunMicrotasks
                }
            )
        );
        maybe_function_value =
            Script::run(Local::<Script>::arrow(&raw const function_script), InjectedScriptScope::context(scope));
    }
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope));
    if !DispatchResponse::is_success(response) {
        CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
        return;
    }
    if TryCatch::has_caught(InjectedScriptScope::try_catch(scope)) {
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            wrap_evaluate_result_async::<CallFunctionOnCallback, CallFunctionOnCallbackImpl>(
                InjectedScriptScope::injected_script(scope),
                maybe_function_value,
                InjectedScriptScope::try_catch(scope),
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
                throw_on_side_effect,
                callback.get(),
            );
        }
        return;
    }
    let mut function_value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(&raw const maybe_function_value, &raw mut function_value)
        || !Value::is_function(Local::<Value>::arrow(&raw const function_value))
    {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, DispatchResponse);
            CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, {
                DispatchResponse::server_error(t_2.p(), {
                    *t.p() = string::with_s(
                        c"Given expression does not evaluate to a function".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                t_2.live()
            });
        }
        return;
    }
    let mut maybe_result_value: MaybeLocal<Value> = {
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                InjectedScriptScope::context(scope),
                if throw_on_side_effect {
                    MicrotasksScopeType::DoNotRunMicrotasks
                } else {
                    MicrotasksScopeType::RunMicrotasks
                }
            )
        );
        call_function_on(
            InjectedScriptScope::context(scope),
            function_value.as_function(),
            recv,
            vector_of::<LocalVector<Value>, Local<Value>>(&raw mut args),
            throw_on_side_effect,
        )
    };
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    {
        rt::temp!(t, DispatchResponse);
        InjectedScriptScope::initialize(t.p(), scope);
        DispatchResponse::assign_move(response, t.live());
    }
    if !DispatchResponse::is_success(response) {
        CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
        return;
    }
    if await_promise && throw_on_side_effect && !TryCatch::has_caught(InjectedScriptScope::try_catch(scope)) {
        // Keep reporting an internal error for an empty result without a caught
        // exception (e.g. when the evaluation timed out).
        if maybe_result_value.is_empty() {
            {
                rt::temp!(t, DispatchResponse);
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::internal_error(t.p());
                    t.live()
                });
            }
            return;
        }
        // replMode
        maybe_result_value = unwrap_promise_for_side_effect_free_evaluate(scope, maybe_result_value, false);
        wrap_evaluate_result_async::<CallFunctionOnCallback, CallFunctionOnCallbackImpl>(
            InjectedScriptScope::injected_script(scope),
            maybe_result_value,
            InjectedScriptScope::try_catch(scope),
            object_group,
            wrap_options.deref(),
            throw_on_side_effect,
            callback.get(),
        );
        return;
    }
    if !await_promise || TryCatch::has_caught(InjectedScriptScope::try_catch(scope)) {
        wrap_evaluate_result_async::<CallFunctionOnCallback, CallFunctionOnCallbackImpl>(
            InjectedScriptScope::injected_script(scope),
            maybe_result_value,
            InjectedScriptScope::try_catch(scope),
            object_group,
            wrap_options.deref(),
            throw_on_side_effect,
            callback.get(),
        );
        return;
    }
    // replMode
    InjectedScript::add_promise_callback(
        InjectedScriptScope::injected_script(scope),
        session,
        maybe_result_value,
        object_group,
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
        false,
        EvaluateCallbackWrapper::<CallFunctionOnCallback>::wrap(unique_ptr::<
            CallFunctionOnCallback,
            default_delete<CallFunctionOnCallback>,
        >::new_move(&raw mut callback)),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn ensure_context(
    ret: *mut DispatchResponse,
    inspector: *mut V8InspectorImpl,
    context_group_id: i32,
    mut execution_context_id: optional<i32>,
    unique_context_id: *mut OptionalString16,
    context_id: *mut i32,
) {
    if execution_context_id.base.base.base.base.base.has_value() {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*unique_context_id).base.base.base.base.base,
        ) {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_s(
                    c"contextId and uniqueContextId are mutually exclusive".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        *context_id = *optional::<i32>::value_mut(&raw mut execution_context_id);
    } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &raw const (*unique_context_id).base.base.base.base.base,
    ) {
        rt::local!(unique_id = V8DebuggerId::construct_from_string16(OptionalString16::value_mut(unique_context_id)));
        if !V8DebuggerId::is_valid(unique_id) {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_s(c"invalid uniqueContextId".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let id = V8InspectorImpl::resolve_unique_context_id(inspector, *unique_id);
        if id == 0 {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_s(c"uniqueContextId not found".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        *context_id = id;
    } else {
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let default_context = V8InspectorClient::dyn_ensure_default_context_in_group(
            V8InspectorImpl::client(inspector),
            context_group_id,
        );
        if default_context.base.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Cannot find default execution context".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        *context_id = InspectedContext::context_id_with_context(default_context);
    }
    DispatchResponse::success(ret);
}

pub unsafe fn parse_additional_serialization_parameters(
    ret: *mut DispatchResponse,
    additional_parameters: *mut DictionaryValue,
    isolate: *mut Isolate,
    result: *mut Local<Object>,
) {
    rt::scoped!(LocalVector<Name>, keys = LocalVector::<Name>::new(isolate));
    rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
    if !additional_parameters.is_null() {
        let mut i: usize = 0;
        while i < DictionaryValue::size(additional_parameters) {
            'next: {
                rt::scoped!(
                    String16,
                    key = {
                        rt::temp!(t, pair<String16, *mut Protocol::Value>);
                        DictionaryValue::at(t.p(), additional_parameters, i);
                        String16::new_move(&raw mut (*t.live()).first)
                    }
                );
                LocalVector::<Name>::push_back(
                    &raw mut keys,
                    Local::<Name>::from_local(to_v8_string(isolate, &raw const key)),
                );
                let value: *mut Protocol::Value = {
                    rt::temp!(t, pair<String16, *mut Protocol::Value>);
                    DictionaryValue::at(t.p(), additional_parameters, i);
                    (*t.live()).second
                };
                rt::scoped!(String16, string_value = String16::new());
                if Protocol::Value::dyn_as_string(value, &raw mut string_value) {
                    LocalVector::<Value>::push_back(
                        &raw mut values,
                        Local::<Value>::from_local(to_v8_string(isolate, &raw const string_value)),
                    );
                    break 'next;
                }
                let mut int_value: i32 = 0;
                if Protocol::Value::dyn_as_integer(value, &raw mut int_value) {
                    LocalVector::<Value>::push_back(
                        &raw mut values,
                        Local::<Value>::from_local_integer(Integer::make(isolate, int_value)),
                    );
                    break 'next;
                }
                DispatchResponse::invalid_params(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Values of serializationOptions.additionalParameters can be only of type string or integer."
                            .as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            i += 1;
        }
    }
    check!(
        LocalVector::<Name>::size(&raw const keys) == LocalVector::<Value>::size(&raw const values),
        c"keys.size() == values.size()"
    );
    *result = Object::make_with_prototype_or_null(
        isolate,
        Local::<Value>::from_local_primitive(null(isolate)),
        LocalVector::<Name>::data(&raw mut keys),
        LocalVector::<Value>::data(&raw mut values),
        LocalVector::<Name>::size(&raw const keys),
    );
    DispatchResponse::success(ret);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_wrap_options_serialization_options(
    ret: *mut DispatchResponse,
    return_by_value: optional<bool>,
    generate_preview: optional<bool>,
    mut maybe_serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
    isolate: *mut Isolate,
    result: *mut unique_ptr<WrapOptions, default_delete<WrapOptions>>,
) {
    let _maybe_serialization_options = rt::guard(&raw mut maybe_serialization_options);
    if maybe_serialization_options.to_bool() {
        let mut serialization_mode_str = rt::room!(String16);
        SerializationOptions::get_serialization(&raw mut serialization_mode_str, maybe_serialization_options.arrow());
        let _serialization_mode_str = rt::guard(&raw mut serialization_mode_str);
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *SERIALIZATION_ENUM_DEEP.p());
            String16::eq(&raw const serialization_mode_str, t.live())
        } {
            let mut additional_parameters = Local::<Object>::new();
            rt::object!(
                DispatchResponse,
                response = parse_additional_serialization_parameters(
                    SerializationOptions::get_additional_parameters(
                        maybe_serialization_options.arrow(),
                        std::ptr::null_mut::<DictionaryValue>()
                    ),
                    isolate,
                    &raw mut additional_parameters
                )
            );
            if !DispatchResponse::is_success(response) {
                *ret = DispatchResponse::new_move(response);
                return;
            }
            unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
                result,
                &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::Deep,
                        serialization_options: WrapSerializationOptions {
                            max_depth: SerializationOptions::get_max_depth(
                                maybe_serialization_options.arrow(),
                                MAX_INT,
                            ),
                            additional_parameters: Global::<Object>::with_isolate(isolate, additional_parameters),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *SERIALIZATION_ENUM_JSON.p());
            String16::eq(&raw const serialization_mode_str, t.live())
        } {
            unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
                result,
                &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::Json,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), *ID_ONLY.p());
            String16::eq(&raw const serialization_mode_str, t.live())
        } {
            unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
                result,
                &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c"Unknown serializationOptions.serialization value ".as_ptr(), {
                String16::utf8(t.p(), &raw const serialization_mode_str);
                t.live()
            });
            DispatchResponse::invalid_params(ret, t_2.live());
        }
        return;
    }
    if optional::<bool>::value_or(&raw const return_by_value, &mut false) {
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
            result,
            &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Json,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::<Object>::new(),
                    },
                })
                .0,
            ))
            .0,
        );
        DispatchResponse::success(ret);
        return;
    }
    if optional::<bool>::value_or(&raw const generate_preview, &mut false) {
        unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
            result,
            &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Preview,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::<Object>::new(),
                    },
                })
                .0,
            ))
            .0,
        );
        DispatchResponse::success(ret);
        return;
    }
    unique_ptr::<WrapOptions, default_delete<WrapOptions>>::assign_move_unique_ptr(
        result,
        &mut rt::scoped(make_unique_4::<*mut WrapOptions, WrapOptions>(
            &mut rt::scoped(WrapOptions {
                mode: WrapMode::IdOnly,
                serialization_options: WrapSerializationOptions {
                    max_depth: MAX_INT,
                    additional_parameters: Global::<Object>::new(),
                },
            })
            .0,
        ))
        .0,
    );
    DispatchResponse::success(ret);
}

pub unsafe fn get_wrap_options(
    ret: *mut DispatchResponse,
    return_by_value: optional<bool>,
    generate_preview: optional<bool>,
    isolate: *mut Isolate,
    result: *mut unique_ptr<WrapOptions, default_delete<WrapOptions>>,
) {
    // empty serialization options
    get_wrap_options_serialization_options(
        ret,
        return_by_value,
        generate_preview,
        unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        ),
        isolate,
        result,
    );
}

impl V8RuntimeAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
    ) {
        let _debugger_barrier = rt::guard(&raw mut debugger_barrier);
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = rt::table!(V8_RUNTIME_AGENT_IMPL_VTABLE);
        (*this).m_session = session;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontend_channel);
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_debugger_barrier = <shared_ptr<V8DebuggerBarrier>>::new_copy(debugger_barrier);
        (*this).m_enabled = false;
        (*this).m_compiled_scripts = UnorderedMapScript::new();
        (*this).m_active_bindings = UnorderedMapI32UnorderedSet::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_RUNTIME_AGENT_IMPL_VTABLE);
        UnorderedMapI32UnorderedSet::destroy_6(&raw mut (*this).m_active_bindings);
        UnorderedMapScript::destroy_8(&raw mut (*this).m_compiled_scripts);
        <shared_ptr<V8DebuggerBarrier>>::destroy(&raw mut (*this).m_debugger_barrier);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        expression: *const String16,
        object_group: *mut OptionalString16,
        include_command_line_api: optional<bool>,
        silent: optional<bool>,
        execution_context_id: optional<i32>,
        return_by_value: optional<bool>,
        generate_preview: optional<bool>,
        user_gesture: optional<bool>,
        maybe_await_promise: optional<bool>,
        throw_on_side_effect: optional<bool>,
        mut timeout: optional<f64>,
        disable_breaks: optional<bool>,
        maybe_repl_mode: optional<bool>,
        allow_unsafe_eval_blocked_by_csp: optional<bool>,
        unique_context_id: *mut OptionalString16,
        mut serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
        mut callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>,
    ) {
        let _serialization_options = rt::guard(&raw mut serialization_options);
        let _callback = rt::guard(&raw mut callback);
        let mut context_id: i32 = 0;
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            ensure_context(
                response,
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                execution_context_id,
                {
                    OptionalString16::construct_move(t.p(), unique_context_id);
                    t.live()
                },
                &raw mut context_id,
            );
        }
        let _response = rt::guard(response);
        if !DispatchResponse::is_success(response) {
            EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct((*this).m_session, context_id));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, response);
            return;
        }
        if optional::<bool>::value_or(&raw const silent, &mut false) {
            InjectedScriptScope::ignore_exceptions_and_mute_console(scope as *mut InjectedScriptScope);
        }
        if optional::<bool>::value_or(&raw const user_gesture, &mut false) {
            InjectedScriptScope::pretend_user_gesture(scope as *mut InjectedScriptScope);
        }
        if optional::<bool>::value_or(&raw const include_command_line_api, &mut false) {
            InjectedScriptScope::install_command_line_api(scope as *mut InjectedScriptScope);
            if TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, DispatchResponse);
                    EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, {
                        DispatchResponse::server_error(t_2.p(), {
                            *t.p() = string::with_s(
                                c"Failed to install command line API".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    });
                }
                return;
            }
        }
        let repl_mode = optional::<bool>::value_or(&raw const maybe_repl_mode, &mut false);
        if optional::<bool>::value_or(&raw const allow_unsafe_eval_blocked_by_csp, &mut true) {
            // Temporarily enable allow evals for inspector.
            InjectedScriptScope::allow_code_generation_from_strings(scope as *mut InjectedScriptScope);
        }
        let mut maybe_result_value: MaybeLocal<Value> = {
            rt::object!(evaluate_scope = EvaluateScope::construct(scope as *const InjectedScriptScope));
            if timeout.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateScope::set_timeout(
                        t.p(),
                        evaluate_scope,
                        *optional::<f64>::value_mut(&raw mut timeout) / 1000.0,
                    );
                    DispatchResponse::assign_move(response, t.live());
                }
                if !DispatchResponse::is_success(response) {
                    EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, response);
                    return;
                }
            }
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    if optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false) {
                        MicrotasksScopeType::DoNotRunMicrotasks
                    } else {
                        MicrotasksScopeType::RunMicrotasks
                    }
                )
            );
            let mut mode = EvaluateGlobalMode::Default;
            if optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false) {
                mode = EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect;
            } else if optional::<bool>::value_or(&raw const disable_breaks, &mut false) {
                mode = EvaluateGlobalMode::DisableBreaks;
            }
            let source = to_v8_string(V8InspectorImpl::isolate((*this).m_inspector), expression);
            evaluate_global(V8InspectorImpl::isolate((*this).m_inspector), source, mode, repl_mode)
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, response);
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::temp!(t, DispatchResponse);
            get_wrap_options_serialization_options(
                t.p(),
                return_by_value,
                generate_preview,
                unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new_move(
                    &raw mut serialization_options,
                ),
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrap_options,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, response);
            return;
        }
        // REPL mode always returns a promise that must be awaited.
        let await_ = repl_mode || optional::<bool>::value_or(&raw const maybe_await_promise, &mut false);
        if await_
            && optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false)
            && !TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope))
        {
            // Keep reporting an internal error for an empty result without a caught
            // exception (e.g. when the evaluation timed out).
            if maybe_result_value.is_empty() {
                {
                    rt::temp!(t, DispatchResponse);
                    EvaluateCallbackImpl::send_failure(callback.arrow() as *mut EvaluateCallbackImpl, {
                        DispatchResponse::internal_error(t.p());
                        t.live()
                    });
                }
                return;
            }
            maybe_result_value = unwrap_promise_for_side_effect_free_evaluate(
                scope as *mut InjectedScriptScope,
                maybe_result_value,
                repl_mode,
            );
            // throwOnSideEffect
            {
                rt::temp!(t, String16);
                wrap_evaluate_result_async::<BackendEvaluateCallback, EvaluateCallbackImpl>(
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    maybe_result_value,
                    InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                    {
                        OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                        t.live()
                    },
                    wrap_options.deref(),
                    true,
                    callback.get(),
                );
            }
            return;
        }
        if !await_ || TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
            {
                rt::temp!(t, String16);
                wrap_evaluate_result_async::<BackendEvaluateCallback, EvaluateCallbackImpl>(
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    maybe_result_value,
                    InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                    {
                        OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                        t.live()
                    },
                    wrap_options.deref(),
                    optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false),
                    callback.get(),
                );
            }
            return;
        }
        {
            rt::temp!(t, String16);
            InjectedScript::add_promise_callback(
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                (*this).m_session,
                maybe_result_value,
                {
                    OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                    t.live()
                },
                unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
                repl_mode,
                EvaluateCallbackWrapper::<BackendEvaluateCallback>::wrap(unique_ptr::<
                    BackendEvaluateCallback,
                    default_delete<BackendEvaluateCallback>,
                >::new_move(&raw mut callback)),
            );
        }
    }

    pub unsafe fn await_promise(
        this: *mut Self,
        promise_object_id: *const String16,
        return_by_value: optional<bool>,
        generate_preview: optional<bool>,
        mut callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        rt::object!(scope = ObjectScope::construct((*this).m_session, promise_object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            AwaitPromiseCallbackImpl::send_failure(callback.arrow() as *mut AwaitPromiseCallbackImpl, response);
            return;
        }
        if !Value::is_promise(Local::<Value>::arrow(&ObjectScope::object(scope))) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                AwaitPromiseCallbackImpl::send_failure(callback.arrow() as *mut AwaitPromiseCallbackImpl, {
                    DispatchResponse::server_error(t_2.p(), {
                        *t.p() = string::with_s(
                            c"Could not find promise with given id".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::temp!(t, DispatchResponse);
            get_wrap_options(
                t.p(),
                return_by_value,
                generate_preview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrap_options,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            AwaitPromiseCallbackImpl::send_failure(callback.arrow() as *mut AwaitPromiseCallbackImpl, response);
            return;
        }
        // replMode
        InjectedScript::add_promise_callback(
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            (*this).m_session,
            MaybeLocal::<Value>::from_local(ObjectScope::object(scope)),
            ObjectScope::object_group_name(scope),
            unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
            false,
            EvaluateCallbackWrapper::<AwaitPromiseCallback>::wrap(unique_ptr::<
                AwaitPromiseCallback,
                default_delete<AwaitPromiseCallback>,
            >::new_move(&raw mut callback)),
        );
    }

    pub unsafe fn call_function_on(
        this: *mut Self,
        expression: *const String16,
        object_id: *mut OptionalString16,
        mut optional_arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
        silent: optional<bool>,
        return_by_value: optional<bool>,
        generate_preview: optional<bool>,
        user_gesture: optional<bool>,
        await_promise: optional<bool>,
        execution_context_id: optional<i32>,
        object_group: *mut OptionalString16,
        throw_on_side_effect: optional<bool>,
        unique_context_id: *mut OptionalString16,
        mut serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
        mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
    ) {
        let _optional_arguments = rt::guard(&raw mut optional_arguments);
        let _serialization_options = rt::guard(&raw mut serialization_options);
        let _callback = rt::guard(&raw mut callback);
        let just_count: i32 = if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*object_id).base.base.base.base.base,
        ) {
            1
        } else {
            0
        } + if execution_context_id.base.base.base.base.base.has_value() { 1 } else { 0 }
            + if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &raw const (*unique_context_id).base.base.base.base.base,
            ) {
                1
            } else {
                0
            };
        if just_count > 1 {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::invalid_params(t_2.p(), {
                        *t.p() = string::with_s(
                            c"ObjectId, executionContextId and uniqueContextId must mutually exclude each other"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        if just_count < 1 {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::invalid_params(t_2.p(), {
                        *t.p() = string::with_s(
                            c"Either objectId or executionContextId or uniqueContextId must be specified".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*object_id).base.base.base.base.base,
        ) {
            rt::object!(scope = ObjectScope::construct((*this).m_session, OptionalString16::value_mut(object_id)));
            rt::object!(
                DispatchResponse,
                response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope)
            );
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
            rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
            {
                rt::temp!(t, DispatchResponse);
                get_wrap_options_serialization_options(
                    t.p(),
                    return_by_value,
                    generate_preview,
                    unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new_move(
                        &raw mut serialization_options,
                    ),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    &raw mut wrap_options,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
            {
                rt::temp!(t, String16);
                inner_call_function_on(
                    (*this).m_session,
                    scope as *mut InjectedScriptScope,
                    ObjectScope::object(scope),
                    expression,
                    unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::new_move(
                        &raw mut optional_arguments,
                    ),
                    optional::<bool>::value_or(&raw const silent, &mut false),
                    unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
                    optional::<bool>::value_or(&raw const user_gesture, &mut false),
                    optional::<bool>::value_or(&raw const await_promise, &mut false),
                    {
                        OptionalString16::value_or::<*const String16>(
                            t.p(),
                            object_group,
                            ObjectScope::object_group_name(scope),
                        );
                        t.live()
                    },
                    optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false),
                    unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::new_move(
                        &raw mut callback,
                    ),
                );
            }
        } else {
            let mut context_id: i32 = 0;
            rt::local!(response, DispatchResponse);
            {
                rt::temp!(t, OptionalString16);
                ensure_context(
                    response,
                    (*this).m_inspector,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                    execution_context_id,
                    {
                        OptionalString16::construct_move(t.p(), unique_context_id);
                        t.live()
                    },
                    &raw mut context_id,
                );
            }
            let _response = rt::guard(response);
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
            rt::object!(scope = InjectedScriptContextScope::construct((*this).m_session, context_id));
            {
                rt::temp!(t, DispatchResponse);
                InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
            rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
            {
                rt::temp!(t, DispatchResponse);
                get_wrap_options_serialization_options(
                    t.p(),
                    return_by_value,
                    generate_preview,
                    unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new_move(
                        &raw mut serialization_options,
                    ),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    &raw mut wrap_options,
                );
                DispatchResponse::assign_move(response, t.live());
            }
            if !DispatchResponse::is_success(response) {
                CallFunctionOnCallbackImpl::send_failure(callback.arrow() as *mut CallFunctionOnCallbackImpl, response);
                return;
            }
            {
                rt::temp!(t, String16);
                inner_call_function_on(
                    (*this).m_session,
                    scope as *mut InjectedScriptScope,
                    Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(
                        &InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    ))),
                    expression,
                    unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::new_move(
                        &raw mut optional_arguments,
                    ),
                    optional::<bool>::value_or(&raw const silent, &mut false),
                    unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
                    optional::<bool>::value_or(&raw const user_gesture, &mut false),
                    optional::<bool>::value_or(&raw const await_promise, &mut false),
                    {
                        OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                        t.live()
                    },
                    optional::<bool>::value_or(&raw const throw_on_side_effect, &mut false),
                    unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::new_move(
                        &raw mut callback,
                    ),
                );
            }
        }
    }

    pub unsafe fn get_properties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *const String16,
        own_properties: optional<bool>,
        accessor_properties_only: optional<bool>,
        generate_preview: optional<bool>,
        non_indexed_properties_only: optional<bool>,
        result: *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
        internal_properties: *mut unique_ptr<
            VectorInternalPropertyDescriptor,
            default_delete<VectorInternalPropertyDescriptor>,
        >,
        private_properties: *mut unique_ptr<
            VectorPrivatePropertyDescriptor,
            default_delete<VectorPrivatePropertyDescriptor>,
        >,
        exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        rt::object!(scope = ObjectScope::construct((*this).m_session, object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        InjectedScriptScope::ignore_exceptions_and_mute_console(scope as *mut InjectedScriptScope);
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                InjectedScriptScope::context(scope as *const InjectedScriptScope),
                MicrotasksScopeType::RunMicrotasks
            )
        );
        if !Value::is_object(Local::<Value>::arrow(&ObjectScope::object(scope))) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Value with given id is not an object".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let object = ObjectScope::object(scope).as_();
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        // returnByValue
        {
            rt::temp!(t, DispatchResponse);
            get_wrap_options(
                t.p(),
                optional::<bool>::from_v(false),
                generate_preview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrap_options,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        {
            let mut t = false;
            let mut t_3 = false;
            let mut t_4 = false;
            rt::temp!(t_2, DispatchResponse);
            InjectedScript::get_properties(
                t_2.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                object,
                ObjectScope::object_group_name(scope),
                optional::<bool>::value_or(&raw const own_properties, &raw mut t),
                optional::<bool>::value_or(&raw const accessor_properties_only, &raw mut t_3),
                optional::<bool>::value_or(&raw const non_indexed_properties_only, &raw mut t_4),
                wrap_options.deref(),
                result,
                exception_details,
            );
            DispatchResponse::assign_move(response, t_2.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        if (*exception_details).to_bool() {
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>, internal_properties_protocol_array = unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>, private_properties_protocol_array = unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::new());
        {
            let mut t = false;
            rt::temp!(t_2, DispatchResponse);
            InjectedScript::get_internal_and_private_properties(
                t_2.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                Local::<Value>::from_local_object(object),
                ObjectScope::object_group_name(scope),
                optional::<bool>::value_or(&raw const accessor_properties_only, &raw mut t),
                &raw mut internal_properties_protocol_array,
                &raw mut private_properties_protocol_array,
            );
            DispatchResponse::assign_move(response, t_2.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        if !VectorInternalPropertyDescriptor::empty(internal_properties_protocol_array.arrow()) {
            unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::assign_move_vector(internal_properties, &raw mut internal_properties_protocol_array);
        }
        if !VectorPrivatePropertyDescriptor::empty(private_properties_protocol_array.arrow()) {
            unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::assign_move_vector(private_properties, &raw mut private_properties_protocol_array);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object(ret: *mut DispatchResponse, this: *mut Self, object_id: *const String16) {
        rt::object!(scope = ObjectScope::construct((*this).m_session, object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        InjectedScript::release_object(
            InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
            object_id,
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object_group(ret: *mut DispatchResponse, this: *mut Self, object_group: *const String16) {
        V8InspectorSessionImpl::release_object_group_string16((*this).m_session, object_group);
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_if_waiting_for_debugger(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_debugger_barrier.to_bool() {
            <shared_ptr<V8DebuggerBarrier>>::reset(&raw mut (*this).m_debugger_barrier);
            DispatchResponse::success(ret);
            return;
        }
        // TODO(chromium:1352175): the below is provisional until client-side changes
        // land. The call should come through the barrier only once client properly
        // communicates whether the session is waiting for debugger.
        V8InspectorClient::dyn_run_if_waiting_for_debugger(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_custom_object_formatter_enabled(ret: *mut DispatchResponse, this: *mut Self, enabled: bool) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CUSTOM_OBJECT_FORMATTER_ENABLED.p() as *const i8);
                    t.live()
                },
                enabled,
            );
        }
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        V8InspectorSessionImpl::set_custom_object_formatter_enabled((*this).m_session, enabled);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_max_call_stack_size_to_capture(ret: *mut DispatchResponse, this: *mut Self, size: i32) {
        if size < 0 {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"maxCallStackSizeToCapture should be non-negative".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_CALL_STACK_SIZE_TO_CAPTURE.p() as *const i8);
                    t.live()
                },
                size,
            );
        }
        V8Debugger::set_max_call_stack_size_to_capture(V8InspectorImpl::debugger((*this).m_inspector), this, size);
        DispatchResponse::success(ret);
    }

    pub unsafe fn discard_console_entries(ret: *mut DispatchResponse, this: *mut Self) {
        let storage = V8InspectorImpl::ensure_console_message_storage(
            (*this).m_inspector,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        V8ConsoleMessageStorage::clear(storage);
        DispatchResponse::success(ret);
    }

    pub unsafe fn compile_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        expression: *const String16,
        source_url: *const String16,
        persist_script: bool,
        execution_context_id: optional<i32>,
        script_id: *mut OptionalString16,
        exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        if !(*this).m_enabled {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                execution_context_id,
                /* uniqueContextId */ &mut rt::scoped(OptionalString16::new()).0,
                &raw mut context_id
            )
        );
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct((*this).m_session, context_id));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        if !persist_script {
            V8Debugger::mute_script_parsed_events(V8InspectorImpl::debugger((*this).m_inspector));
        }
        let mut script = Local::<Script>::new();
        let is_ok = MaybeLocal::<Script>::to_local(
            &V8InspectorImpl::compile_script(
                (*this).m_inspector,
                InjectedScriptScope::context(scope as *const InjectedScriptScope),
                expression,
                source_url,
            ),
            &raw mut script,
        );
        if !persist_script {
            V8Debugger::unmute_script_parsed_events(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if !is_ok {
            if TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, DispatchResponse);
                    InjectedScript::create_exception_details(
                        t_2.p(),
                        InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                        InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                        {
                            *t.p() = String16::new();
                            t.live()
                        },
                        exception_details,
                    );
                    DispatchResponse::assign_move(response, t_2.live());
                }
                if !DispatchResponse::is_success(response) {
                    *ret = DispatchResponse::new_move(response);
                    return;
                }
                DispatchResponse::success(ret);
                return;
            } else {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(c"Script compilation failed".as_ptr(), rt::zeroed!(allocator<i8>)))
                        .0,
                );
                return;
            }
        }
        if !persist_script {
            DispatchResponse::success(ret);
            return;
        }
        rt::object!(
            script_value_id = String16::from_integer(UnboundScript::script_id(Local::<UnboundScript>::arrow(
                &Script::get_unbound_script(Local::<Script>::arrow(&raw const script))
            )))
        );
        rt::scoped!(
            UniquePtrScript,
            global = UniquePtrScript::with_p(rt::new_at(
                rt::operator_new(size_of::<Global<Script>>()) as *mut Global<Script>,
                Global::<Script>::with_isolate(V8InspectorImpl::isolate((*this).m_inspector), script)
            ))
        );
        UniquePtrScript::assign_move_unique_ptr(
            UnorderedMapScript::index_copy(&raw mut (*this).m_compiled_scripts, script_value_id),
            &raw mut global,
        );
        OptionalString16::assign_v_ref(script_id, script_value_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn run_script(
        this: *mut Self,
        script_id: *const String16,
        execution_context_id: optional<i32>,
        object_group: *mut OptionalString16,
        silent: optional<bool>,
        include_command_line_api: optional<bool>,
        return_by_value: optional<bool>,
        generate_preview: optional<bool>,
        await_promise: optional<bool>,
        mut callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !(*this).m_enabled {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, {
                    DispatchResponse::server_error(t_2.p(), {
                        *t.p() = string::with_s(c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        let it = UnorderedMapScript::find_mut(&raw mut (*this).m_compiled_scripts, script_id);
        if eq::<String16, UniquePtrScript>(it, UnorderedMapScript::end_mut(&raw mut (*this).m_compiled_scripts)) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, {
                    DispatchResponse::server_error(t_2.p(), {
                        *t.p() = string::with_s(c"No script with given id".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                execution_context_id,
                /* uniqueContextId */ &mut rt::scoped(OptionalString16::new()).0,
                &raw mut context_id
            )
        );
        if !DispatchResponse::is_success(response) {
            RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct((*this).m_session, context_id));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, response);
            return;
        }
        if optional::<bool>::value_or(&raw const silent, &mut false) {
            InjectedScriptScope::ignore_exceptions_and_mute_console(scope as *mut InjectedScriptScope);
        }
        rt::scoped!(UniquePtrScript, script_wrapper = UniquePtrScript::new_move(&raw mut (*it.arrow()).second));
        UnorderedMapScript::erase(&raw mut (*this).m_compiled_scripts, it);
        let script = PersistentBase::<Script>::get(
            script_wrapper.arrow() as *const PersistentBase<Script>,
            V8InspectorImpl::isolate((*this).m_inspector),
        );
        if script.base.base.is_empty() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, {
                    DispatchResponse::server_error(t_2.p(), {
                        *t.p() = string::with_s(c"Script execution failed".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        if optional::<bool>::value_or(&raw const include_command_line_api, &mut false) {
            InjectedScriptScope::install_command_line_api(scope as *mut InjectedScriptScope);
        }
        let mut maybe_result_value: MaybeLocal<Value> = {
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    MicrotasksScopeType::RunMicrotasks
                )
            );
            Script::run(
                Local::<Script>::arrow(&raw const script),
                InjectedScriptScope::context(scope as *const InjectedScriptScope),
            )
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, response);
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::temp!(t, DispatchResponse);
            get_wrap_options(
                t.p(),
                return_by_value,
                generate_preview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrap_options,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            RunScriptCallbackImpl::send_failure(callback.arrow() as *mut RunScriptCallbackImpl, response);
            return;
        }
        if !optional::<bool>::value_or(&raw const await_promise, &mut false)
            || TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope))
        {
            // throwOnSideEffect
            {
                rt::temp!(t, String16);
                wrap_evaluate_result_async::<RunScriptCallback, RunScriptCallbackImpl>(
                    InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                    maybe_result_value,
                    InjectedScriptScope::try_catch(scope as *const InjectedScriptScope),
                    {
                        OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                        t.live()
                    },
                    wrap_options.deref(),
                    false,
                    callback.get(),
                );
            }
            return;
        }
        // replMode
        {
            rt::temp!(t, String16);
            InjectedScript::add_promise_callback(
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                (*this).m_session,
                MaybeLocal::<Value>::from_local(MaybeLocal::<Value>::to_local_checked(&raw mut maybe_result_value)),
                {
                    OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                    t.live()
                },
                unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new_move(&raw mut wrap_options),
                false,
                EvaluateCallbackWrapper::<RunScriptCallback>::wrap(unique_ptr::<
                    RunScriptCallback,
                    default_delete<RunScriptCallback>,
                >::new_move(&raw mut callback)),
            );
        }
    }

    pub unsafe fn query_objects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        prototype_object_id: *const String16,
        object_group: *mut OptionalString16,
        objects: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        rt::object!(scope = ObjectScope::construct((*this).m_session, prototype_object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        if !Value::is_object(Local::<Value>::arrow(&ObjectScope::object(scope))) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Prototype should be instance of Object".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let result_array = V8Debugger::query_objects(
            V8InspectorImpl::debugger((*this).m_inspector),
            InjectedScriptScope::context(scope as *const InjectedScriptScope),
            ObjectScope::object(scope).as_(),
        );
        {
            rt::temp!(t, String16);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            InjectedScript::wrap_object(
                ret,
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                Local::<Value>::from_local_array(result_array),
                {
                    OptionalString16::value_or::<*const String16>(
                        t.p(),
                        object_group,
                        ObjectScope::object_group_name(scope),
                    );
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
                objects,
            );
        }
    }

    pub unsafe fn global_lexical_scope_names(
        ret: *mut DispatchResponse,
        this: *mut Self,
        execution_context_id: optional<i32>,
        out_names: *mut UniquePtrString16Vector,
    ) {
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                execution_context_id,
                /* uniqueContextId */ &mut rt::scoped(OptionalString16::new()).0,
                &raw mut context_id
            )
        );
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct((*this).m_session, context_id));
        {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(VectorStringGlobal, names = VectorStringGlobal::new());
        global_lexical_scope_names(InjectedScriptScope::context(scope as *const InjectedScriptScope), &raw mut names);
        UniquePtrString16Vector::assign_move_vector(
            out_names,
            &mut rt::scoped(make_unique::<vector<String16, allocator<String16>>, UniquePtrString16Vector>(vector::<
                String16,
                allocator<String16>,
            >::new(
            )))
            .0,
        );
        let mut i: usize = 0;
        while i < VectorStringGlobal::size(&raw const names) {
            {
                rt::temp!(t, String16);
                vector::<String16, allocator<String16>>::emplace_back_12::<*mut String16>((*out_names).arrow(), {
                    to_protocol_string(
                        t.p(),
                        V8InspectorImpl::isolate((*this).m_inspector),
                        PersistentBase::<String>::get(
                            VectorStringGlobal::index_mut(&raw mut names, i) as *const PersistentBase<String>,
                            V8InspectorImpl::isolate((*this).m_inspector),
                        ),
                    );
                    t.live()
                });
            }
            i += 1;
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_isolate_id(ret: *mut DispatchResponse, this: *mut Self, out_isolate_id: *mut String16) {
        if !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Runtime.getIsolateId is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        rt::local!(buf, [i8; 40]);
        rt::snprintf(
            buf as *mut i8,
            rt::len(buf),
            c"%lx".as_ptr(),
            rt::va!(V8InspectorImpl::isolate_id((*this).m_inspector)),
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), buf as *const i8);
            String16::assign_move(out_isolate_id, t.live());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_heap_usage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_used_size: *mut f64,
        out_total_size: *mut f64,
        out_embedder_heap_used_size: *mut f64,
        out_backing_storage_size: *mut f64,
    ) {
        if !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Runtime.getHeapUsage is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        rt::local!(stats = HeapStatistics::construct());
        Isolate::get_heap_statistics(V8InspectorImpl::isolate((*this).m_inspector), stats);
        *out_used_size = HeapStatistics::used_heap_size(stats) as f64;
        *out_total_size = HeapStatistics::total_heap_size(stats) as f64;
        *out_backing_storage_size = HeapStatistics::external_memory(stats) as f64;
        let cpp_heap = Isolate::get_cpp_heap(V8InspectorImpl::isolate((*this).m_inspector));
        rt::object!(
            heap_statistics::HeapStatistics,
            cpp_stats = CppHeap::collect_statistics(cpp_heap, DetailLevel::Brief)
        );
        *out_embedder_heap_used_size = (*cpp_stats).used_size_bytes as f64;
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate_execution(
        this: *mut Self,
        mut callback: unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !matches!(V8InspectorSessionImpl::client_trust_level((*this).m_session), ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, DispatchResponse);
                TerminateExecutionCallbackImpl::send_failure(
                    callback.arrow() as *mut TerminateExecutionCallbackImpl,
                    {
                        DispatchResponse::server_error(t_2.p(), {
                            *t.p() = string::with_s(
                                c"Runtime.terminateExecution is not allowed for untrusted clients".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                        t_2.live()
                    },
                );
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let default_context = V8InspectorClient::dyn_ensure_default_context_in_group(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        V8Debugger::terminate_execution(
            V8InspectorImpl::debugger((*this).m_inspector),
            default_context,
            unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::new_move(
                &raw mut callback,
            ),
        );
    }
}

pub unsafe fn get_or_create_dictionary(dict: *mut DictionaryValue, key: *const String16) -> *mut DictionaryValue {
    let bindings = DictionaryValue::get_object(dict, key);
    if !bindings.is_null() {
        return bindings;
    }
    DictionaryValue::set_object(dict, key, DictionaryValue::create());
    DictionaryValue::get_object(dict, key)
}

impl V8RuntimeAgentImpl {
    pub unsafe fn add_binding_string16(
        ret: *mut DispatchResponse,
        this: *mut Self,
        name: *const String16,
        mut execution_context_id: optional<i32>,
        execution_context_name: *mut OptionalString16,
    ) {
        if execution_context_id.base.base.base.base.base.has_value()
            && __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &raw const (*execution_context_name).base.base.base.base.base,
            )
        {
            DispatchResponse::invalid_params(
                ret,
                &mut rt::scoped(string::with_s(
                    c"executionContextName is mutually exclusive with executionContextId".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        if execution_context_id.base.base.base.base.base.has_value() {
            let context_id = *optional::<i32>::value_mut(&raw mut execution_context_id);
            rt::scoped!(
                shared_ptr<InspectedContext>,
                context = V8InspectorImpl::get_context_with_context_id(
                    (*this).m_inspector,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                    context_id
                )
            );
            if !context.to_bool() {
                DispatchResponse::invalid_params(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Cannot find execution context with given executionContextId".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            Self::add_binding(this, context.get(), name);
            DispatchResponse::success(ret);
            return;
        }
        // * The persisting of bindings with by context name is required, as a new
        // context with the same name can be created later on, and we need to expose
        // the bindings in that new context.
        // * The persisting of global bindings is required, as global bindings need to
        // be applied for each new context.
        // * There is no need in persisting bindings by context id, as it is
        // guaranteed that a context with the same id will not be created later on, so
        // the bindings will never be applied in that context.
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
            &raw const (*execution_context_name).base.base.base.base.base,
        ) {
            let context_bindings: *mut DictionaryValue = {
                rt::temp!(t, String16);
                get_or_create_dictionary((*this).m_state, {
                    String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                    t.live()
                })
            };
            let bindings =
                get_or_create_dictionary(context_bindings, OptionalString16::value_mut(execution_context_name));
            DictionaryValue::set_boolean(bindings, name, true);
        } else {
            let global_bindings: *mut DictionaryValue = {
                rt::temp!(t, String16);
                get_or_create_dictionary((*this).m_state, {
                    String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                    t.live()
                })
            };
            DictionaryValue::set_boolean(global_bindings, name, true);
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                {
                    function::<*const __policy_storage, *mut InspectedContext>::construct::<AddBindingClosure>(
                        t.p(),
                        AddBindingClosure { name, execution_context_name, this_: this },
                    );
                    t.live()
                },
            );
        }
        DispatchResponse::success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingClosure {
    pub name: *const String16,
    pub execution_context_name: *mut OptionalString16,
    pub this_: *mut V8RuntimeAgentImpl,
}

impl AddBindingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        if {
            rt::temp!(t, String16);
            __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &raw const (*(*this).execution_context_name).base.base.base.base.base,
            ) && String16::ne(OptionalString16::value_mut((*this).execution_context_name), {
                InspectedContext::human_readable_name(t.p(), context);
                t.live()
            })
        } {
            return;
        }
        V8RuntimeAgentImpl::add_binding((*this).this_, context, (*this).name);
    }
}

rt::forward!(AddBindingClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8RuntimeAgentImpl {
    pub unsafe fn binding_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) != 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<49, 49>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid arguments: should be exactly one string.\0"),
            );
            return;
        }
        let inspector = get_inspector(isolate) as *mut V8InspectorImpl;
        let mut context_id = InspectedContext::context_id_with_context(Isolate::get_current_context(isolate));
        let context_group_id = V8InspectorImpl::context_group_id_i32(inspector, context_id);
        rt::object!(
            String16,
            name = to_protocol_string(isolate, FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_string())
        );
        rt::object!(
            String16,
            payload = to_protocol_string(isolate, FunctionCallbackInfo::<Value>::index(info, 0).as_string())
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<BindingCallbackClosure>(
                t.p(),
                BindingCallbackClosure { name, payload, context_id: &raw mut context_id },
            );
            V8InspectorImpl::for_each_session(inspector, context_group_id, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingCallbackClosure {
    pub name: *mut String16,
    pub payload: *mut String16,
    pub context_id: *mut i32,
}

impl BindingCallbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8RuntimeAgentImpl::binding_called(
            V8InspectorSessionImpl::runtime_agent(session),
            (*this).name,
            (*this).payload,
            *(*this).context_id,
        );
    }
}

rt::forward!(BindingCallbackClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8RuntimeAgentImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_binding(this: *mut Self, context: *mut InspectedContext, name: *const String16) {
        let context_id = InspectedContext::context_id(context);
        let it = UnorderedMapI32UnorderedSet::find_mut(&raw mut (*this).m_active_bindings, name);
        if !eq::<String16, UnorderedSetI32EqualTo>(
            it,
            UnorderedMapI32UnorderedSet::end_mut(&raw mut (*this).m_active_bindings),
        ) && UnorderedSetI32EqualTo::count(&raw const (*it.arrow()).second, &raw const context_id) != 0
        {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let local_context = InspectedContext::context(context);
        let global = Context::global(Local::<Context>::arrow(&raw const local_context));
        let v8_name = to_v8_string(V8InspectorImpl::isolate((*this).m_inspector), name);
        let mut function_value = Local::<Value>::new();
        rt::object!(microtasks = MicrotasksScope::construct(local_context, MicrotasksScopeType::DoNotRunMicrotasks));
        if MaybeLocal::<Function>::to_local_2::<Value>(
            &Function::make(
                local_context,
                Some(Self::binding_callback),
                Local::<Data>::from_local(v8_name),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ),
            &raw mut function_value,
        ) {
            Object::set(
                Local::<Object>::arrow(&raw const global),
                local_context,
                Local::<Value>::from_local(v8_name),
                function_value,
            );
            // The context might have been destroyed during the Set() call due to
            // re-entrant JS.
            if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                context_id,
            ))
            .0
            .to_bool()
            {
                return;
            }
            UnorderedSetI32EqualTo::insert_copy(
                UnorderedMapI32UnorderedSet::index_copy(&raw mut (*this).m_active_bindings, name),
                &raw const context_id,
            );
        }
    }

    pub unsafe fn remove_binding(ret: *mut DispatchResponse, this: *mut Self, name: *const String16) {
        let context_bindings: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                t.live()
            })
        };
        if !context_bindings.is_null() {
            let mut i: usize = 0;
            while i < DictionaryValue::size(context_bindings) {
                let bindings_for_context: *mut DictionaryValue = {
                    rt::temp!(t, pair<String16, *mut Protocol::Value>);
                    DictionaryValue::at(t.p(), context_bindings, i);
                    DictionaryValue::cast((*t.live()).second)
                };
                DictionaryValue::remove(bindings_for_context, name);
                i += 1;
            }
        }
        let global_bindings: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                t.live()
            })
        };
        if !global_bindings.is_null() {
            DictionaryValue::remove(global_bindings, name);
        }
        UnorderedMapI32UnorderedSet::erase_k(&raw mut (*this).m_active_bindings, name);
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_exception_details(
        ret: *mut DispatchResponse,
        this: *mut Self,
        error_object_id: *const String16,
        out_exception_details: *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        rt::object!(scope = ObjectScope::construct((*this).m_session, error_object_id));
        rt::object!(DispatchResponse, response = InjectedScriptScope::initialize(scope as *mut InjectedScriptScope));
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        let error = ObjectScope::object(scope);
        if !Value::is_native_error(Local::<Value>::arrow(&raw const error)) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"errorObjectId is not a JS error object".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let message = create_message_from_exception(V8InspectorImpl::isolate((*this).m_inspector), error);
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::create_exception_details_message(
                t.p(),
                InjectedScriptScope::injected_script(scope as *const InjectedScriptScope),
                message,
                error,
                ObjectScope::object_group_name(scope),
                out_exception_details,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::check!((*out_exception_details).to_bool(), v8_fatal, c"*out_exceptionDetails");
        // When an exception object is present, `createExceptionDetails` assumes
        // the exception is uncaught and will overwrite the text field to "Uncaught".
        // Lets use the normal message text instead.
        {
            rt::temp!(t, String16);
            ExceptionDetails::set_text((*out_exception_details).arrow(), {
                to_protocol_string(
                    t.p(),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    Message::get(Local::<Message>::arrow(&raw const message)),
                );
                t.live()
            });
        }
        // Check if the exception has any metadata on the inspector and also attach
        // it.
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, data = V8InspectorImpl::get_associated_exception_data_for_protocol((*this).m_inspector, error));
        if data.to_bool() {
            ExceptionDetails::set_exception_meta_data(
                (*out_exception_details).arrow(),
                unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(&raw mut data),
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn binding_called(
        this: *mut Self,
        name: *const String16,
        payload: *const String16,
        execution_context_id: i32,
    ) {
        if UnorderedMapI32UnorderedSet::count(&raw const (*this).m_active_bindings, name) == 0 {
            return;
        }
        Frontend::binding_called(&raw mut (*this).m_frontend, name, payload, execution_context_id);
        Frontend::flush(&raw mut (*this).m_frontend);
    }

    pub unsafe fn add_bindings(this: *mut Self, context: *mut InspectedContext) {
        let context_group_id = InspectedContext::context_group_id(context);
        let context_id = InspectedContext::context_id(context);
        let mut context_name = rt::room!(String16);
        InspectedContext::human_readable_name(&raw mut context_name, context);
        let _context_name = rt::guard(&raw mut context_name);
        if !(*this).m_enabled {
            return;
        }
        let global_bindings: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                t.live()
            })
        };
        if !global_bindings.is_null() {
            let mut i: usize = 0;
            while i < DictionaryValue::size(global_bindings) {
                {
                    rt::temp!(t, pair<String16, *mut Protocol::Value>);
                    DictionaryValue::at(t.p(), global_bindings, i);
                    Self::add_binding(this, context, &raw const (*t.live()).first);
                }
                if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
                    (*this).m_inspector,
                    context_group_id,
                    context_id,
                ))
                .0
                .to_bool()
                {
                    return;
                }
                i += 1;
            }
        }
        let context_bindings: *mut DictionaryValue = {
            rt::temp!(t, String16);
            DictionaryValue::get_object((*this).m_state, {
                String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                t.live()
            })
        };
        if !context_bindings.is_null() {
            let bindings = DictionaryValue::get_object(context_bindings, &raw const context_name);
            if !bindings.is_null() {
                let mut i: usize = 0;
                while i < DictionaryValue::size(bindings) {
                    {
                        rt::temp!(t, pair<String16, *mut Protocol::Value>);
                        DictionaryValue::at(t.p(), bindings, i);
                        Self::add_binding(this, context, &raw const (*t.live()).first);
                    }
                    if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
                        (*this).m_inspector,
                        context_group_id,
                        context_id,
                    ))
                    .0
                    .to_bool()
                    {
                        return;
                    }
                    i += 1;
                }
            }
        }
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        Frontend::execution_contexts_cleared(&raw mut (*this).m_frontend);
        {
            rt::temp!(t, DispatchResponse);
            Self::enable(t.p(), this);
            t.live();
        }
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CUSTOM_OBJECT_FORMATTER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            V8InspectorSessionImpl::set_custom_object_formatter_enabled((*this).m_session, true);
        }
        let mut size: i32 = 0;
        if {
            rt::temp!(t, String16);
            DictionaryValue::get_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), MAX_CALL_STACK_SIZE_TO_CAPTURE.p() as *const i8);
                    t.live()
                },
                &raw mut size,
            )
        } {
            V8Debugger::set_max_call_stack_size_to_capture(V8InspectorImpl::debugger((*this).m_inspector), this, size);
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                {
                    function::<*const __policy_storage, *mut InspectedContext>::construct::<RestoreClosure>(
                        t.p(),
                        RestoreClosure { this_: this },
                    );
                    t.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestoreClosure {
    pub this_: *mut V8RuntimeAgentImpl,
}

impl RestoreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        V8RuntimeAgentImpl::add_bindings((*this).this_, context);
    }
}

rt::forward!(RestoreClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8RuntimeAgentImpl {
    #[cfg(not(feature = "libv8.so"))]
    /// Part of the protocol.
    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        V8InspectorClient::dyn_begin_ensure_all_contexts_in_group(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        (*this).m_enabled = true;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        V8Debugger::set_max_call_stack_size_to_capture(
            V8InspectorImpl::debugger((*this).m_inspector),
            this,
            V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE,
        );
        V8InspectorSessionImpl::report_all_contexts((*this).m_session, this);
        let storage = V8InspectorImpl::ensure_console_message_storage(
            (*this).m_inspector,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
            V8ConsoleMessageStorage::messages(storage),
        );
        let storage_id = V8ConsoleMessageStorage::id(storage);
        for i in 0..size {
            let inspector_storage = V8InspectorImpl::console_message_storage(
                (*this).m_inspector,
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
            if inspector_storage.is_null() || V8ConsoleMessageStorage::id(inspector_storage) != storage_id {
                break;
            }
            if i >= deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
                V8ConsoleMessageStorage::messages(storage),
            ) {
                break;
            }
            rt::object!(
                message = V8ConsoleMessage::construct_copy(
                    (*deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::index::<64>(
                        V8ConsoleMessageStorage::messages(storage),
                        i
                    ))
                    .deref()
                )
            );
            if !Self::report_message(this, message, false) {
                break;
            }
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        (*this).m_enabled = false;
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), RUNTIME_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), CONTEXT_BINDINGS.p() as *const i8);
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::construct_from_str(t.p(), GLOBAL_BINDINGS.p() as *const i8);
                t.live()
            });
        }
        V8Debugger::set_max_call_stack_size_to_capture(V8InspectorImpl::debugger((*this).m_inspector), this, -1);
        V8InspectorSessionImpl::set_custom_object_formatter_enabled((*this).m_session, false);
        Self::reset(this);
        V8InspectorClient::dyn_end_ensure_all_contexts_in_group(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        if !V8InspectorSessionImpl::debugger_agent((*this).m_session).is_null()
            && !V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debugger_agent((*this).m_session))
        {
            {
                rt::temp!(t, DispatchResponse);
                V8DebuggerAgentImpl::set_async_call_stack_depth(
                    t.p(),
                    V8InspectorSessionImpl::debugger_agent((*this).m_session),
                    0,
                );
                t.live();
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn reset(this: *mut Self) {
        UnorderedMapScript::clear(&raw mut (*this).m_compiled_scripts);
        if (*this).m_enabled {
            let mut session_id = V8InspectorSessionImpl::session_id((*this).m_session);
            {
                rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
                V8InspectorImpl::for_each_context(
                    (*this).m_inspector,
                    V8InspectorSessionImpl::context_group_id((*this).m_session),
                    {
                        function::<*const __policy_storage, *mut InspectedContext>::construct::<ResetClosure>(
                            t.p(),
                            ResetClosure { session_id: &raw mut session_id },
                        );
                        t.live()
                    },
                );
            }
            Frontend::execution_contexts_cleared(&raw mut (*this).m_frontend);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetClosure {
    pub session_id: *mut i32,
}

impl ResetClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        InspectedContext::set_reported(context, *(*this).session_id, false);
    }
}

rt::forward!(ResetClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8RuntimeAgentImpl {
    pub unsafe fn report_execution_context_created(this: *mut Self, context: *mut InspectedContext) {
        if !(*this).m_enabled {
            return;
        }
        InspectedContext::set_reported(context, V8InspectorSessionImpl::session_id((*this).m_session), true);
        rt::scoped!(unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>, description = {
            rt::temp!(t, ExecutionContextDescriptionBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_2, String16);
            let mut t_5 = rt::room!(V8DebuggerId);
            rt::temp!(t_3, String16);
            *t.p() = ExecutionContextDescription::create();
            ExecutionContextDescriptionBuilder::<30>::build(ExecutionContextDescriptionBuilder::<14>::set_unique_id(ExecutionContextDescriptionBuilder::<10>::set_origin(ExecutionContextDescriptionBuilder::<2>::set_name(ExecutionContextDescriptionBuilder::<0>::set_id(t.live(), InspectedContext::context_id(context)), {
                InspectedContext::human_readable_name(t_4.p(), context);
                t_4.live()
            }), {
                InspectedContext::origin(t_2.p(), context);
                t_2.live()
            }), {
                V8DebuggerId::to_string(t_3.p(), {
                    t_5 = InspectedContext::unique_id(context);
                    &raw const t_5
                });
                t_3.live()
            }))
        });
        let mut aux = rt::room!(String16);
        InspectedContext::aux_data(&raw mut aux, context);
        let _aux = rt::guard(&raw mut aux);
        if !String16::is_empty(&raw const aux) {
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor_u16(
                span::<u16, *const u16>::with_first(
                    String16::characters16(&raw const aux),
                    String16::length(&raw const aux),
                ),
                &raw mut cbor,
            );
            ExecutionContextDescription::set_aux_data(
                description.arrow(),
                DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    vector::<u8, allocator<u8>>::data_mut(&raw mut cbor),
                    vector::<u8, allocator<u8>>::size(&raw const cbor),
                )),
            );
        }
        Frontend::execution_context_created(
            &raw mut (*this).m_frontend,
            unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::new_move(
                &raw mut description,
            ),
        );
    }

    pub unsafe fn report_execution_context_destroyed(this: *mut Self, context: *mut InspectedContext) {
        if (*this).m_enabled
            && InspectedContext::is_reported(context, V8InspectorSessionImpl::session_id((*this).m_session))
        {
            InspectedContext::set_reported(context, V8InspectorSessionImpl::session_id((*this).m_session), false);
            {
                let mut t = rt::room!(V8DebuggerId);
                rt::temp!(t_2, String16);
                Frontend::execution_context_destroyed(
                    &raw mut (*this).m_frontend,
                    InspectedContext::context_id(context),
                    {
                        V8DebuggerId::to_string(t_2.p(), {
                            t = InspectedContext::unique_id(context);
                            &raw const t
                        });
                        t_2.live()
                    },
                );
            }
        }
    }

    pub unsafe fn inspect(
        this: *mut Self,
        mut object_to_inspect: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut hints: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        execution_context_id: i32,
    ) {
        let _object_to_inspect = rt::guard(&raw mut object_to_inspect);
        let _hints = rt::guard(&raw mut hints);
        if (*this).m_enabled {
            Frontend::inspect_requested(
                &raw mut (*this).m_frontend,
                unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut object_to_inspect),
                unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(&raw mut hints),
                optional::<i32>::from_v_ref(execution_context_id),
            );
        }
    }

    pub unsafe fn message_added(this: *mut Self, message: *mut V8ConsoleMessage) {
        if (*this).m_enabled {
            Self::report_message(this, message, true);
        }
    }

    pub unsafe fn report_message(this: *mut Self, message: *mut V8ConsoleMessage, generate_preview: bool) -> bool {
        V8ConsoleMessage::report_to_frontend_with_session(
            message,
            &raw mut (*this).m_frontend,
            (*this).m_session,
            generate_preview,
        );
        Frontend::flush(&raw mut (*this).m_frontend);
        V8InspectorImpl::has_console_message_storage(
            (*this).m_inspector,
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_runtime_agent_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
