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

use std::ptr;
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
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_inspector::ClientTrustLevel;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Integer, Name, null};
use crate::include::v8_promise::PromiseState;
use crate::include::v8_script::Script;
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    NewWithMockTaskRunner, UniquePtrScript, UniquePtrString16Vector, __shared_ptr_pointer, allocator, default_delete,
    make_unique, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::{OptionalString16, __optional_destruct_base, __optional_storage_base, optional_2};
use crate::lib::span::span;
use crate::lib::string::{add_str, string};
use crate::lib::unordered_map::{UnorderedMapI32UnorderedSet, UnorderedMapScript, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorCallArgument, VectorInternalPropertyDescriptor, VectorPrivatePropertyDescriptor, VectorPropertyDescriptor,
    VectorStringGlobal, vector,
};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::vector::vector_of;
use crate::src::common::globals::MAX_INT;
use crate::src::copies::lib::memory::make_unique_wrap_options;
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
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::{EvaluateScope, V8InspectorImpl};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::convert_json_to_cbor_u16;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl {
    pub base: Backend,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_state: Ptr<DictionaryValue>,
    pub m_frontend: Frontend,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_debugger_barrier: shared_ptr<V8DebuggerBarrier>,
    pub m_enabled: bool,
    pub m_compiled_scripts: UnorderedMapScript,
    /// Binding name -> executionContextIds mapping.
    pub m_active_bindings: UnorderedMapI32UnorderedSet,
}

rt::derives!(V8RuntimeAgentImpl, base: Backend);

impl V8RuntimeAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8RuntimeAgentImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn enabled(&self) -> bool { self.m_enabled }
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
        optional_2<f64>,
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
        type_info: ptr::null(),
        slots: V8RuntimeAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            await_promise: |p0, p1, p2, p3, p4| unsafe {
                (*p0).await_promise(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            call_function_on: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14| unsafe {
                (*p0).call_function_on(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                    Ptr::new(p10),
                    rt::same_bytes(p11),
                    Ptr::new(p12),
                    rt::same_bytes(p13),
                    rt::same_bytes(p14),
                )
            },
            compile_script: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                (*p1).compile_script(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    Ptr::new(p3),
                    p4,
                    rt::same_bytes(p5),
                    Ptr::new(p6),
                    Ptr::new(p7),
                )
            },
            disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
            discard_console_entries: |p0, p1| unsafe { (*p1).discard_console_entries(Ptr::new(p0)) },
            enable: |p0, p1| unsafe { (*p1).enable(Ptr::new(p0)) },
            evaluate: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, p15, p16, p17| unsafe {
                (*p0).evaluate(
                    Ptr::new(p1),
                    Ptr::new(p2),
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
                    Ptr::new(p15),
                    rt::same_bytes(p16),
                    rt::same_bytes(p17),
                )
            },
            get_isolate_id: |p0, p1, p2| unsafe { (*p1).get_isolate_id(Ptr::new(p0), Ptr::new(p2)) },
            get_heap_usage: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).get_heap_usage(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
            },
            get_properties: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                (*p1).get_properties(
                    Ptr::new(p0),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    Ptr::new(p7),
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                )
            },
            global_lexical_scope_names: |p0, p1, p2, p3| unsafe {
                (*p1).global_lexical_scope_names(Ptr::new(p0), rt::same_bytes(p2), Ptr::new(p3))
            },
            query_objects: |p0, p1, p2, p3, p4| unsafe {
                (*p1).query_objects(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
            release_object: |p0, p1, p2| unsafe { (*p1).release_object(Ptr::new(p0), Ptr::new(p2)) },
            release_object_group: |p0, p1, p2| unsafe { (*p1).release_object_group(Ptr::new(p0), Ptr::new(p2)) },
            run_if_waiting_for_debugger: |p0, p1| unsafe { (*p1).run_if_waiting_for_debugger(Ptr::new(p0)) },
            run_script: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
                (*p0).run_script(
                    Ptr::new(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                    rt::same_bytes(p7),
                    rt::same_bytes(p8),
                    rt::same_bytes(p9),
                )
            },
            set_custom_object_formatter_enabled: |p0, p1, p2| unsafe {
                (*p1).set_custom_object_formatter_enabled(Ptr::new(p0), p2)
            },
            set_max_call_stack_size_to_capture: |p0, p1, p2| unsafe {
                (*p1).set_max_call_stack_size_to_capture(Ptr::new(p0), p2)
            },
            terminate_execution: |p0, p1| unsafe { (*p0).terminate_execution(rt::same_bytes(p1)) },
            add_binding: |p0, p1, p2, p3, p4| unsafe {
                (*p1).add_binding_string16(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3), Ptr::new(p4))
            },
            remove_binding: |p0, p1, p2| unsafe { (*p1).remove_binding(Ptr::new(p0), Ptr::new(p2)) },
            get_exception_details: |p0, p1, p2, p3| unsafe {
                (*p1).get_exception_details(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
        },
    },));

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

rt::derives!([ProtocolCallback: Copy] EvaluateCallbackWrapper<ProtocolCallback>, base: EvaluateCallback);

impl<ProtocolCallback: Copy> EvaluateCallbackWrapper<ProtocolCallback> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<EvaluateCallbackWrapperVtable<ProtocolCallback>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn wrap(
        mut callback: unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>,
    ) -> shared_ptr<EvaluateCallback>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
        unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>: rt::Destroy,
        __shared_ptr_pointer<Ptr<Self>, shared_ptr_shared_ptr_default_delete<EvaluateCallback, Self>, allocator<Self>>:
            NewWithMockTaskRunner<Self, EvaluateCallback>,
        Self: New<ProtocolCallback>,
    {
        let _callback = rt::guard(callback.p());
        <shared_ptr<EvaluateCallback>>::with_ptr_2::<EvaluateCallbackWrapper<ProtocolCallback>>(rt::new_at(
            rt::operator_new(size_of::<Self>()).cast::<Self>(),
            <Self as New<ProtocolCallback>>::new(unique_ptr::new_move(callback.p())),
        ))
    }

    #[inline]
    pub unsafe fn send_success<T: Copy>(
        &self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) where
        T: SendSuccess,
    {
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        self.m_callback
            .arrow()
            .cast::<T>()
            .send_success(unique_ptr::new_move(result.p()), unique_ptr::new_move(exception_details.p()));
    }

    #[inline]
    pub unsafe fn send_failure<T: Copy>(&self, response: Ptr<DispatchResponse>)
    where
        T: SendFailure,
    {
        self.m_callback.arrow().cast::<T>().send_failure(response);
    }
}

impl EvaluateCallbackWrapper<AwaitPromiseCallback> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_AWAIT_PROMISE_CALLBACK_VTABLE));
        self.m_callback.destroy::<(), (), (), ()>();
        EvaluateCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) -> Self {
        let _callback = rt::guard(callback.p());
        let mut this = Self { base: EvaluateCallback::new(), m_callback: unique_ptr::new_move(callback.p()) };
        this.vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_AWAIT_PROMISE_CALLBACK_VTABLE));
        this
    }
}

impl EvaluateCallbackWrapper<CallFunctionOnCallback> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE));
        self.m_callback.destroy::<(), (), (), ()>();
        EvaluateCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
    ) -> Self {
        let _callback = rt::guard(callback.p());
        let mut this = Self { base: EvaluateCallback::new(), m_callback: unique_ptr::new_move(callback.p()) };
        this.vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE));
        this
    }
}

impl EvaluateCallbackWrapper<BackendEvaluateCallback> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE));
        self.m_callback.destroy::<(), (), (), ()>();
        EvaluateCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        mut callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>,
    ) -> Self {
        let _callback = rt::guard(callback.p());
        let mut this = Self { base: EvaluateCallback::new(), m_callback: unique_ptr::new_move(callback.p()) };
        this.vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE));
        this
    }
}

impl EvaluateCallbackWrapper<RunScriptCallback> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE));
        self.m_callback.destroy::<(), (), (), ()>();
        EvaluateCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) -> Self {
        let _callback = rt::guard(callback.p());
        let mut this = Self { base: EvaluateCallback::new(), m_callback: unique_ptr::new_move(callback.p()) };
        this.vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE));
        this
    }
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
    type_info: ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<AwaitPromiseCallback> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_success: |p0, p1, p2| unsafe {
            (*p0).send_success::<AwaitPromiseCallbackImpl>(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        send_failure: |p0, p1| unsafe { (*p0).send_failure::<AwaitPromiseCallbackImpl>(Ptr::new(p1)) },
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<CallFunctionOnCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<CallFunctionOnCallback> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_success: |p0, p1, p2| unsafe {
            (*p0).send_success::<CallFunctionOnCallbackImpl>(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        send_failure: |p0, p1| unsafe { (*p0).send_failure::<CallFunctionOnCallbackImpl>(Ptr::new(p1)) },
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_EVALUATE_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<BackendEvaluateCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<BackendEvaluateCallback> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_success: |p0, p1, p2| unsafe {
            (*p0).send_success::<EvaluateCallbackImpl>(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        send_failure: |p0, p1| unsafe { (*p0).send_failure::<EvaluateCallbackImpl>(Ptr::new(p1)) },
    },
},));

pub static EVALUATE_CALLBACK_WRAPPER_RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapperVtable<RunScriptCallback>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EvaluateCallbackWrapperVtable::<RunScriptCallback> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_success: |p0, p1, p2| unsafe {
            (*p0).send_success::<RunScriptCallbackImpl>(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        send_failure: |p0, p1| unsafe { (*p0).send_failure::<RunScriptCallbackImpl>(Ptr::new(p1)) },
    },
},));

pub trait New<ProtocolCallback>: Sized {
    unsafe fn new(callback: unique_ptr<ProtocolCallback, default_delete<ProtocolCallback>>) -> Self;
}

pub trait SendSuccess: Sized {
    unsafe fn send_success(
        &self,
        result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    );
}

pub trait SendFailure: Sized {
    unsafe fn send_failure(&self, response: Ptr<DispatchResponse>);
}

rt::forward!(EvaluateCallbackWrapper<AwaitPromiseCallback> as New<AwaitPromiseCallback>: new(callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>) -> Self = Self::new);
rt::forward!(EvaluateCallbackWrapper<CallFunctionOnCallback> as New<CallFunctionOnCallback>: new(callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>) -> Self = Self::new);
rt::forward!(EvaluateCallbackWrapper<BackendEvaluateCallback> as New<BackendEvaluateCallback>: new(callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>) -> Self = Self::new);
rt::forward!(EvaluateCallbackWrapper<RunScriptCallback> as New<RunScriptCallback>: new(callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>) -> Self = Self::new);

pub unsafe fn wrap_evaluate_result_async<ProtocolCallback: Copy, T: Copy>(
    injected_script: Ptr<InjectedScript>,
    maybe_result_value: MaybeLocal<Value>,
    try_catch: Ptr<TryCatch>,
    object_group: Ptr<String16>,
    wrap_options: Ptr<WrapOptions>,
    throw_on_side_effect: bool,
    callback: Ptr<ProtocolCallback>,
) -> bool
where
    T: SendSuccess + SendFailure,
{
    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
    rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
    rt::object!(
        DispatchResponse,
        response = injected_script.wrap_evaluate_result(
            maybe_result_value,
            try_catch,
            object_group,
            wrap_options,
            throw_on_side_effect,
            result.p(),
            exception_details.p()
        )
    );
    if response.is_success() {
        callback
            .cast::<T>()
            .send_success(unique_ptr::new_move(result.p()), unique_ptr::new_move(exception_details.p()));
        return true;
    }
    callback.cast::<T>().send_failure(response);
    false
}

/// Side-effect-free evaluation (`throwOnSideEffect`) does not run microtasks,
/// since awaiting a promise or assimilating an arbitrary thenable would run
/// user code outside of the side-effect check. Instead, only unwrap the result
/// if it is an already fulfilled `v8::Promise` (e.g. an `async` function or a
/// REPL mode script that completed synchronously), and report a possible side
/// effect otherwise.
pub unsafe fn unwrap_promise_for_side_effect_free_evaluate(
    scope: Ptr<InjectedScriptScope>,
    maybe_result_value: MaybeLocal<Value>,
    repl_mode: bool,
) -> MaybeLocal<Value> {
    let mut value = Local::<Value>::new();
    if !maybe_result_value.to_local(value.p())
        || !value.is_promise()
        || !matches!(value.as_promise().state(), PromiseState::Fulfilled)
    {
        throw_side_effect_error(scope.context());
        return MaybeLocal::new();
    }
    let mut result = value.as_promise().result();
    if repl_mode {
        let isolate = scope.injected_script().context().isolate();
        rt::object!(side_effect_check_scope = SideEffectCheckScope::construct(isolate));
        let mut object = Local::<Object>::new();
        if !result.to_object(scope.context()).to_local(object.p()) {
            return MaybeLocal::new();
        }
        let dot_repl_result = to_v8_string_internalized_str(isolate, c".repl_result".p());
        if !object.get(scope.context(), Local::from_local(dot_repl_result)).to_local(result.p()) {
            return MaybeLocal::new();
        }
    }
    MaybeLocal::from_local(result)
}

pub unsafe fn inner_call_function_on(
    session: Ptr<V8InspectorSessionImpl>,
    scope: Ptr<InjectedScriptScope>,
    recv: Local<Value>,
    expression: Ptr<String16>,
    mut optional_arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
    silent: bool,
    mut wrap_options: unique_ptr<WrapOptions, default_delete<WrapOptions>>,
    user_gesture: bool,
    await_promise: bool,
    object_group: Ptr<String16>,
    throw_on_side_effect: bool,
    mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
) {
    let _optional_arguments = rt::guard(optional_arguments.p());
    let _wrap_options = rt::guard(wrap_options.p());
    let _callback = rt::guard(callback.p());
    let inspector = session.inspector();
    rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::new(inspector.isolate()));
    if optional_arguments.to_bool() {
        let arguments = optional_arguments.deref();
        let argc = arguments.size() as i32;
        args.resize(argc as usize);
        for i in 0..argc {
            rt::object!(
                DispatchResponse,
                response = scope
                    .injected_script()
                    .resolve_call_argument(arguments.index_mut(i as usize).get(), args.index(i as usize))
            );
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
        }
    }
    if silent {
        scope.ignore_exceptions_and_mute_console();
    }
    if user_gesture {
        scope.pretend_user_gesture();
    }
    // Temporarily enable allow evals for inspector.
    scope.allow_code_generation_from_strings();
    let mut maybe_function_value = MaybeLocal::<Value>::new();
    let mut function_script = Local::<Script>::new();
    if {
        let a = scope.context();
        rt::object!(String16, t = add(c"(".p(), expression));
        rt::temp!(t_2, String16);
        rt::object!(
            String16,
            t_3 = (*t).add({
                t_2.p().construct_from_str(c")".p());
                t_2.live()
            })
        );
        rt::scoped!(String16, t_4 = String16::new());
        inspector.compile_script(a, t_3, t_4.p()).to_local(function_script.p())
    } {
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                scope.context(),
                if throw_on_side_effect {
                    MicrotasksScopeType::DoNotRunMicrotasks
                } else {
                    MicrotasksScopeType::RunMicrotasks
                }
            )
        );
        maybe_function_value = function_script.run(scope.context());
    }
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    rt::object!(DispatchResponse, response = scope.initialize());
    if !response.is_success() {
        callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
        return;
    }
    if scope.try_catch().has_caught() {
        {
            let a = scope.injected_script();
            let a_2 = scope.try_catch();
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
            wrap_evaluate_result_async::<_, CallFunctionOnCallbackImpl>(
                a,
                maybe_function_value,
                a_2,
                object_group,
                t_2,
                throw_on_side_effect,
                callback.get(),
            );
        }
        return;
    }
    let mut function_value = Local::<Value>::new();
    if !maybe_function_value.to_local(function_value.p()) || !function_value.is_function() {
        {
            let a = callback.arrow();
            rt::scoped!(
                string,
                t = string::with_value(
                    c"Given expression does not evaluate to a function".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(t_2 = DispatchResponse::server_error(t.p()));
            a.cast::<CallFunctionOnCallbackImpl>().send_failure(t_2);
        }
        return;
    }
    let mut maybe_result_value: MaybeLocal<Value> = {
        rt::object!(
            microtasks_scope = MicrotasksScope::construct(
                scope.context(),
                if throw_on_side_effect {
                    MicrotasksScopeType::DoNotRunMicrotasks
                } else {
                    MicrotasksScopeType::RunMicrotasks
                }
            )
        );
        call_function_on(scope.context(), function_value.as_function(), recv, vector_of(args.p()), throw_on_side_effect)
    };
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    {
        rt::object!(DispatchResponse, t = scope.initialize());
        response.assign_move(t);
    }
    if !response.is_success() {
        callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
        return;
    }
    if await_promise && throw_on_side_effect && !scope.try_catch().has_caught() {
        // Keep reporting an internal error for an empty result without a caught
        // exception (e.g. when the evaluation timed out).
        if maybe_result_value.is_empty() {
            {
                let a = callback.arrow();
                rt::object!(t = DispatchResponse::internal_error());
                a.cast::<CallFunctionOnCallbackImpl>().send_failure(t);
            }
            return;
        }
        // replMode
        maybe_result_value = unwrap_promise_for_side_effect_free_evaluate(scope, maybe_result_value, false);
        wrap_evaluate_result_async::<_, CallFunctionOnCallbackImpl>(
            scope.injected_script(),
            maybe_result_value,
            scope.try_catch(),
            object_group,
            wrap_options.deref(),
            throw_on_side_effect,
            callback.get(),
        );
        return;
    }
    if !await_promise || scope.try_catch().has_caught() {
        wrap_evaluate_result_async::<_, CallFunctionOnCallbackImpl>(
            scope.injected_script(),
            maybe_result_value,
            scope.try_catch(),
            object_group,
            wrap_options.deref(),
            throw_on_side_effect,
            callback.get(),
        );
        return;
    }
    rt::dcheck!(!throw_on_side_effect);
    // replMode
    scope.injected_script().add_promise_callback(
        session,
        maybe_result_value,
        object_group,
        unique_ptr::new_move(wrap_options.p()),
        false,
        EvaluateCallbackWrapper::wrap(unique_ptr::new_move(callback.p())),
    );
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn ensure_context(
    ret: Ptr<DispatchResponse>,
    inspector: Ptr<V8InspectorImpl>,
    context_group_id: i32,
    execution_context_id: optional_2<i32>,
    unique_context_id: Ptr<OptionalString16>,
    context_id: Ptr<i32>,
) {
    if execution_context_id.has_value() {
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&unique_context_id.base) {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"contextId and uniqueContextId are mutually exclusive".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        *context_id.m() = *execution_context_id.value_mut();
    } else if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
        &unique_context_id.base,
    ) {
        rt::local!(unique_id = V8DebuggerId::construct_from_string16(unique_context_id.value_mut()));
        if !unique_id.is_valid() {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"invalid uniqueContextId".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let id = inspector.resolve_unique_context_id(*unique_id);
        if id == 0 {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"uniqueContextId not found".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        *context_id.m() = id;
    } else {
        let _handles = rt::scoped(HandleScope::new(inspector.isolate()));
        let default_context = inspector.client().dyn_ensure_default_context_in_group(context_group_id);
        if default_context.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot find default execution context".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        *context_id.m() = InspectedContext::context_id_with_context(default_context);
    }
    DispatchResponse::success(ret);
}

pub unsafe fn parse_additional_serialization_parameters(
    ret: Ptr<DispatchResponse>,
    additional_parameters: Ptr<DictionaryValue>,
    isolate: Ptr<Isolate>,
    result: Ptr<Local<Object>>,
) {
    rt::scoped!(LocalVector<Name>, keys = LocalVector::<Name>::new(isolate));
    rt::scoped!(LocalVector<Value>, values = LocalVector::<Value>::new(isolate));
    if !additional_parameters.is_null() {
        let mut i: usize = 0;
        while i < additional_parameters.size() {
            'next: {
                rt::scoped!(
                    String16,
                    key = {
                        rt::object!(pair<String16, Ptr<Protocol::Value>>, t = additional_parameters.at(i));
                        String16::new_move(t.first.p())
                    }
                );
                keys.push_back(Local::<Name>::from_local(to_v8_string(isolate, key.p())));
                let value: Ptr<Protocol::Value> = {
                    rt::object!(pair<String16, Ptr<Protocol::Value>>, t = additional_parameters.at(i));
                    t.second
                };
                rt::scoped!(String16, string_value = String16::new());
                if value.dyn_as_string(string_value.p()) {
                    values.push_back(Local::<Value>::from_local(to_v8_string(isolate, string_value.p())));
                    break 'next;
                }
                let mut int_value: i32 = 0;
                if value.dyn_as_integer(int_value.p()) {
                    values.push_back(Local::<Value>::from_local_integer(Integer::make(isolate, int_value)));
                    break 'next;
                }
                DispatchResponse::invalid_params(ret, Ptr::to(&mut rt::scoped(string::with_value(c"Values of serializationOptions.additionalParameters can be only of type string or integer.".p(), rt::zeroed!(allocator<i8>))).0));
                return;
            }
            i += 1;
        }
    }
    check!(keys.size() == values.size(), c"keys.size() == values.size()");
    *result.m() = Object::make_with_prototype_or_null(
        isolate,
        Local::from_local_primitive(null(isolate)),
        keys.data(),
        values.data(),
        keys.size(),
    );
    DispatchResponse::success(ret);
}

pub unsafe fn get_wrap_options_serialization_options(
    ret: Ptr<DispatchResponse>,
    return_by_value: optional_2<bool>,
    generate_preview: optional_2<bool>,
    mut maybe_serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
    isolate: Ptr<Isolate>,
    result: Ptr<unique_ptr<WrapOptions, default_delete<WrapOptions>>>,
) {
    let _maybe_serialization_options = rt::guard(maybe_serialization_options.p());
    if maybe_serialization_options.to_bool() {
        rt::object!(String16, mut serialization_mode_str = maybe_serialization_options.get_serialization());
        if {
            rt::object!(t = String16::construct_from_str(*SERIALIZATION_ENUM_DEEP.p()));
            serialization_mode_str.eq(t)
        } {
            let mut additional_parameters = Local::<Object>::new();
            rt::object!(
                DispatchResponse,
                response = parse_additional_serialization_parameters(
                    maybe_serialization_options.get_additional_parameters(Ptr::null()),
                    isolate,
                    additional_parameters.p()
                )
            );
            if !response.is_success() {
                *ret.m() = DispatchResponse::new_move(response);
                return;
            }
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_wrap_options(Ptr::to(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::Deep,
                        serialization_options: WrapSerializationOptions {
                            max_depth: maybe_serialization_options.get_max_depth(MAX_INT),
                            additional_parameters: Global::with_isolate(isolate, additional_parameters),
                        },
                    })
                    .0,
                )))
                .0,
            ));
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::object!(t = String16::construct_from_str(*SERIALIZATION_ENUM_JSON.p()));
            serialization_mode_str.eq(t)
        } {
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_wrap_options(Ptr::to(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::Json,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::new(),
                        },
                    })
                    .0,
                )))
                .0,
            ));
            DispatchResponse::success(ret);
            return;
        }
        if {
            rt::object!(t = String16::construct_from_str(*ID_ONLY.p()));
            serialization_mode_str.eq(t)
        } {
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_wrap_options(Ptr::to(
                    &mut rt::scoped(WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::new(),
                        },
                    })
                    .0,
                )))
                .0,
            ));
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::object!(string, t = serialization_mode_str.utf8());
            rt::object!(string, t_2 = add_str(c"Unknown serializationOptions.serialization value ".p(), t));
            DispatchResponse::invalid_params(ret, t_2);
        }
        return;
    }
    if return_by_value.value_or(Ptr::to(&mut false)) {
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_wrap_options(Ptr::to(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Json,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                })
                .0,
            )))
            .0,
        ));
        DispatchResponse::success(ret);
        return;
    }
    if generate_preview.value_or(Ptr::to(&mut false)) {
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_wrap_options(Ptr::to(
                &mut rt::scoped(WrapOptions {
                    mode: WrapMode::Preview,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                })
                .0,
            )))
            .0,
        ));
        DispatchResponse::success(ret);
        return;
    }
    result.assign_move::<(), (), ()>(Ptr::to(
        &mut rt::scoped(make_unique_wrap_options(Ptr::to(
            &mut rt::scoped(WrapOptions {
                mode: WrapMode::IdOnly,
                serialization_options: WrapSerializationOptions {
                    max_depth: MAX_INT,
                    additional_parameters: Global::new(),
                },
            })
            .0,
        )))
        .0,
    ));
    DispatchResponse::success(ret);
}

pub unsafe fn get_wrap_options(
    ret: Ptr<DispatchResponse>,
    return_by_value: optional_2<bool>,
    generate_preview: optional_2<bool>,
    isolate: Ptr<Isolate>,
    result: Ptr<unique_ptr<WrapOptions, default_delete<WrapOptions>>>,
) {
    // empty serialization options
    get_wrap_options_serialization_options(
        ret,
        return_by_value,
        generate_preview,
        unique_ptr::from_ptrrtcvoid(Ptr::null()),
        isolate,
        result,
    );
}

impl V8RuntimeAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
    ) {
        let _debugger_barrier = rt::guard(debugger_barrier.p());
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_RUNTIME_AGENT_IMPL_VTABLE));
        self.m().m_session = session;
        self.m().m_state = state;
        self.m().m_frontend = Frontend::new(frontend_channel);
        self.m().m_inspector = session.inspector();
        self.m().m_debugger_barrier = shared_ptr::new_copy(debugger_barrier);
        self.m().m_enabled = false;
        self.m().m_compiled_scripts = UnorderedMapScript::new();
        self.m().m_active_bindings = UnorderedMapI32UnorderedSet::new();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_RUNTIME_AGENT_IMPL_VTABLE));
        self.m_active_bindings.destroy();
        self.m_compiled_scripts.destroy();
        self.m_debugger_barrier.destroy();
        Backend::destroy(self);
    }

    pub unsafe fn evaluate(
        &self,
        expression: Ptr<String16>,
        object_group: Ptr<OptionalString16>,
        include_command_line_api: optional_2<bool>,
        silent: optional_2<bool>,
        execution_context_id: optional_2<i32>,
        return_by_value: optional_2<bool>,
        generate_preview: optional_2<bool>,
        user_gesture: optional_2<bool>,
        maybe_await_promise: optional_2<bool>,
        throw_on_side_effect: optional_2<bool>,
        timeout: optional_2<f64>,
        disable_breaks: optional_2<bool>,
        maybe_repl_mode: optional_2<bool>,
        allow_unsafe_eval_blocked_by_csp: optional_2<bool>,
        unique_context_id: Ptr<OptionalString16>,
        mut serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
        mut callback: unique_ptr<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>,
    ) {
        let _serialization_options = rt::guard(serialization_options.p());
        let _callback = rt::guard(callback.p());
        let mut context_id: i32 = 0;
        rt::local!(response, DispatchResponse);
        {
            let m_inspector = self.m_inspector;
            let a = self.m_session.context_group_id();
            rt::object!(t = OptionalString16::construct_move(unique_context_id));
            ensure_context(response, m_inspector, a, execution_context_id, t, context_id.p());
        }
        let _response = rt::guard(response);
        if !response.is_success() {
            callback.arrow().cast::<EvaluateCallbackImpl>().send_failure(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(self.m_session, context_id));
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<EvaluateCallbackImpl>().send_failure(response);
            return;
        }
        if silent.value_or(Ptr::to(&mut false)) {
            scope.ignore_exceptions_and_mute_console();
        }
        if user_gesture.value_or(Ptr::to(&mut false)) {
            scope.pretend_user_gesture();
        }
        if include_command_line_api.value_or(Ptr::to(&mut false)) {
            scope.install_command_line_api();
            if scope.try_catch().has_caught() {
                {
                    let a = callback.arrow();
                    rt::scoped!(
                        string,
                        t = string::with_value(c"Failed to install command line API".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                    a.cast::<EvaluateCallbackImpl>().send_failure(t_2);
                }
                return;
            }
        }
        let repl_mode = maybe_repl_mode.value_or(Ptr::to(&mut false));
        if allow_unsafe_eval_blocked_by_csp.value_or(Ptr::to(&mut true)) {
            // Temporarily enable allow evals for inspector.
            scope.allow_code_generation_from_strings();
        }
        let mut maybe_result_value: MaybeLocal<Value> = {
            rt::object!(evaluate_scope = EvaluateScope::construct(scope.cast()));
            if timeout.has_value() {
                {
                    rt::object!(DispatchResponse, t = evaluate_scope.set_timeout(*timeout.value_mut() / 1000.0));
                    response.assign_move(t);
                }
                if !response.is_success() {
                    callback.arrow().cast::<EvaluateCallbackImpl>().send_failure(response);
                    return;
                }
            }
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(
                    scope.context(),
                    if throw_on_side_effect.value_or(Ptr::to(&mut false)) {
                        MicrotasksScopeType::DoNotRunMicrotasks
                    } else {
                        MicrotasksScopeType::RunMicrotasks
                    }
                )
            );
            let mut mode = EvaluateGlobalMode::Default;
            if throw_on_side_effect.value_or(Ptr::to(&mut false)) {
                mode = EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect;
            } else if disable_breaks.value_or(Ptr::to(&mut false)) {
                mode = EvaluateGlobalMode::DisableBreaks;
            }
            let source = to_v8_string(self.m_inspector.isolate(), expression);
            evaluate_global(self.m_inspector.isolate(), source, mode, repl_mode)
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<EvaluateCallbackImpl>().send_failure(response);
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = get_wrap_options_serialization_options(
                    return_by_value,
                    generate_preview,
                    unique_ptr::new_move(serialization_options.p()),
                    self.m_inspector.isolate(),
                    wrap_options.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<EvaluateCallbackImpl>().send_failure(response);
            return;
        }
        // REPL mode always returns a promise that must be awaited.
        let await_ = repl_mode || maybe_await_promise.value_or(Ptr::to(&mut false));
        if await_ && throw_on_side_effect.value_or(Ptr::to(&mut false)) && !scope.try_catch().has_caught() {
            // Keep reporting an internal error for an empty result without a caught
            // exception (e.g. when the evaluation timed out).
            if maybe_result_value.is_empty() {
                {
                    let a = callback.arrow();
                    rt::object!(t = DispatchResponse::internal_error());
                    a.cast::<EvaluateCallbackImpl>().send_failure(t);
                }
                return;
            }
            maybe_result_value =
                unwrap_promise_for_side_effect_free_evaluate(scope.cast(), maybe_result_value, repl_mode);
            // throwOnSideEffect
            {
                let a = scope.injected_script();
                let a_2 = scope.try_catch();
                rt::object!(String16, t = object_group.value_or_i8_array(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1])));
                wrap_evaluate_result_async::<_, EvaluateCallbackImpl>(
                    a,
                    maybe_result_value,
                    a_2,
                    t,
                    wrap_options.deref(),
                    true,
                    callback.get(),
                );
            }
            return;
        }
        if !await_ || scope.try_catch().has_caught() {
            {
                let a = scope.injected_script();
                let a_2 = scope.try_catch();
                rt::object!(String16, t = object_group.value_or_i8_array(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1])));
                wrap_evaluate_result_async::<_, EvaluateCallbackImpl>(
                    a,
                    maybe_result_value,
                    a_2,
                    t,
                    wrap_options.deref(),
                    throw_on_side_effect.value_or(Ptr::to(&mut false)),
                    callback.get(),
                );
            }
            return;
        }
        // DCHECK(!throwOnSideEffect.value_or(false));
        rt::temp!(t, String16);
        scope.injected_script().add_promise_callback(
            self.m_session,
            maybe_result_value,
            {
                object_group.value_or_i8_array(t.p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
                t.live()
            },
            unique_ptr::new_move(wrap_options.p()),
            repl_mode,
            EvaluateCallbackWrapper::wrap(unique_ptr::new_move(callback.p())),
        );
    }

    pub unsafe fn await_promise(
        &self,
        promise_object_id: Ptr<String16>,
        return_by_value: optional_2<bool>,
        generate_preview: optional_2<bool>,
        mut callback: unique_ptr<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        rt::object!(scope = ObjectScope::construct(self.m_session, promise_object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            callback.arrow().cast::<AwaitPromiseCallbackImpl>().send_failure(response);
            return;
        }
        if !scope.object().is_promise() {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(c"Could not find promise with given id".p(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<AwaitPromiseCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = get_wrap_options(return_by_value, generate_preview, self.m_inspector.isolate(), wrap_options.p())
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<AwaitPromiseCallbackImpl>().send_failure(response);
            return;
        }
        // replMode
        scope.injected_script().add_promise_callback(
            self.m_session,
            MaybeLocal::from_local(scope.object()),
            scope.object_group_name(),
            unique_ptr::new_move(wrap_options.p()),
            false,
            EvaluateCallbackWrapper::wrap(unique_ptr::new_move(callback.p())),
        );
    }

    pub unsafe fn call_function_on(
        &self,
        expression: Ptr<String16>,
        object_id: Ptr<OptionalString16>,
        mut optional_arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
        silent: optional_2<bool>,
        return_by_value: optional_2<bool>,
        generate_preview: optional_2<bool>,
        user_gesture: optional_2<bool>,
        await_promise: optional_2<bool>,
        execution_context_id: optional_2<i32>,
        object_group: Ptr<OptionalString16>,
        throw_on_side_effect: optional_2<bool>,
        unique_context_id: Ptr<OptionalString16>,
        mut serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
        mut callback: unique_ptr<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>,
    ) {
        let _optional_arguments = rt::guard(optional_arguments.p());
        let _serialization_options = rt::guard(serialization_options.p());
        let _callback = rt::guard(callback.p());
        let just_count: i32 =
            if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&object_id.base) {
                1
            } else {
                0
            } + if execution_context_id.has_value() { 1 } else { 0 }
                + if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                    &unique_context_id.base,
                ) {
                    1
                } else {
                    0
                };
        if just_count > 1 {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(
                        c"ObjectId, executionContextId and uniqueContextId must mutually exclude each other".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(t_2 = DispatchResponse::invalid_params(t.p()));
                a.cast::<CallFunctionOnCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        if just_count < 1 {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(
                        c"Either objectId or executionContextId or uniqueContextId must be specified".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(t_2 = DispatchResponse::invalid_params(t.p()));
                a.cast::<CallFunctionOnCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(&object_id.base) {
            rt::object!(scope = ObjectScope::construct(self.m_session, object_id.value_mut()));
            rt::object!(DispatchResponse, response = scope.initialize());
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
            rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
            {
                rt::object!(
                    DispatchResponse,
                    t = get_wrap_options_serialization_options(
                        return_by_value,
                        generate_preview,
                        unique_ptr::new_move(serialization_options.p()),
                        self.m_inspector.isolate(),
                        wrap_options.p()
                    )
                );
                response.assign_move(t);
            }
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
            rt::temp!(t, String16);
            inner_call_function_on(
                self.m_session,
                scope.cast(),
                scope.object(),
                expression,
                unique_ptr::new_move(optional_arguments.p()),
                silent.value_or(Ptr::to(&mut false)),
                unique_ptr::new_move(wrap_options.p()),
                user_gesture.value_or(Ptr::to(&mut false)),
                await_promise.value_or(Ptr::to(&mut false)),
                {
                    object_group.value_or_string16(t.p(), scope.object_group_name());
                    t.live()
                },
                throw_on_side_effect.value_or(Ptr::to(&mut false)),
                unique_ptr::new_move(callback.p()),
            );
        } else {
            let mut context_id: i32 = 0;
            rt::local!(response, DispatchResponse);
            {
                let m_inspector = self.m_inspector;
                let a = self.m_session.context_group_id();
                rt::object!(t = OptionalString16::construct_move(unique_context_id));
                ensure_context(response, m_inspector, a, execution_context_id, t, context_id.p());
            }
            let _response = rt::guard(response);
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
            rt::object!(scope = InjectedScriptContextScope::construct(self.m_session, context_id));
            {
                rt::object!(DispatchResponse, t = scope.initialize());
                response.assign_move(t);
            }
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
            rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
            {
                rt::object!(
                    DispatchResponse,
                    t = get_wrap_options_serialization_options(
                        return_by_value,
                        generate_preview,
                        unique_ptr::new_move(serialization_options.p()),
                        self.m_inspector.isolate(),
                        wrap_options.p()
                    )
                );
                response.assign_move(t);
            }
            if !response.is_success() {
                callback.arrow().cast::<CallFunctionOnCallbackImpl>().send_failure(response);
                return;
            }
            rt::temp!(t, String16);
            inner_call_function_on(
                self.m_session,
                scope.cast(),
                Local::from_local_object(scope.context().global()),
                expression,
                unique_ptr::new_move(optional_arguments.p()),
                silent.value_or(Ptr::to(&mut false)),
                unique_ptr::new_move(wrap_options.p()),
                user_gesture.value_or(Ptr::to(&mut false)),
                await_promise.value_or(Ptr::to(&mut false)),
                {
                    object_group.value_or_i8_array(t.p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
                    t.live()
                },
                throw_on_side_effect.value_or(Ptr::to(&mut false)),
                unique_ptr::new_move(callback.p()),
            );
        }
    }

    pub unsafe fn get_properties(
        &self,
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<String16>,
        own_properties: optional_2<bool>,
        accessor_properties_only: optional_2<bool>,
        generate_preview: optional_2<bool>,
        non_indexed_properties_only: optional_2<bool>,
        result: Ptr<unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>>,
        internal_properties: Ptr<
            unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
        >,
        private_properties: Ptr<
            unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
        >,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        rt::object!(scope = ObjectScope::construct(self.m_session, object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        scope.ignore_exceptions_and_mute_console();
        rt::object!(microtasks_scope = MicrotasksScope::construct(scope.context(), MicrotasksScopeType::RunMicrotasks));
        if !scope.object().is_object() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Value with given id is not an object".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let object = scope.object().as_();
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        // returnByValue
        {
            rt::object!(
                DispatchResponse,
                t = get_wrap_options(
                    optional_2::from_value(false),
                    generate_preview,
                    self.m_inspector.isolate(),
                    wrap_options.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        {
            let mut t = false;
            let mut t_3 = false;
            let mut t_4 = false;
            rt::object!(
                DispatchResponse,
                t_2 = scope.injected_script().get_properties(
                    object,
                    scope.object_group_name(),
                    own_properties.value_or(t.p()),
                    accessor_properties_only.value_or(t_3.p()),
                    non_indexed_properties_only.value_or(t_4.p()),
                    wrap_options.deref(),
                    result,
                    exception_details
                )
            );
            response.assign_move(t_2);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if exception_details.to_bool() {
            DispatchResponse::success(ret);
            return;
        }
        rt::scoped!(unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>, internal_properties_protocol_array = unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>, private_properties_protocol_array = unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::new());
        {
            let mut t = false;
            rt::object!(
                DispatchResponse,
                t_2 = scope.injected_script().get_internal_and_private_properties(
                    Local::<Value>::from_local_object(object),
                    scope.object_group_name(),
                    accessor_properties_only.value_or(t.p()),
                    internal_properties_protocol_array.p(),
                    private_properties_protocol_array.p()
                )
            );
            response.assign_move(t_2);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if !internal_properties_protocol_array.empty() {
            internal_properties.assign_move::<(), (), ()>(internal_properties_protocol_array.p());
        }
        if !private_properties_protocol_array.empty() {
            private_properties.assign_move::<(), (), ()>(private_properties_protocol_array.p());
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object(&self, ret: Ptr<DispatchResponse>, object_id: Ptr<String16>) {
        rt::object!(scope = ObjectScope::construct(self.m_session, object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        scope.injected_script().release_object(object_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn release_object_group(&self, ret: Ptr<DispatchResponse>, object_group: Ptr<String16>) {
        self.m_session.release_object_group_string16(object_group);
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_if_waiting_for_debugger(&self, ret: Ptr<DispatchResponse>) {
        if self.m_debugger_barrier.to_bool() {
            self.m_debugger_barrier.reset();
            DispatchResponse::success(ret);
            return;
        }
        // TODO(chromium:1352175): the below is provisional until client-side changes
        // land. The call should come through the barrier only once client properly
        // communicates whether the session is waiting for debugger.
        self.m_inspector.client().dyn_run_if_waiting_for_debugger(self.m_session.context_group_id());
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_custom_object_formatter_enabled(&self, ret: Ptr<DispatchResponse>, enabled: bool) {
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(CUSTOM_OBJECT_FORMATTER_ENABLED.p().cast());
                    t.live()
                },
                enabled,
            );
        }
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime agent is not enabled".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        self.m_session.set_custom_object_formatter_enabled(enabled);
        DispatchResponse::success(ret);
    }

    pub unsafe fn set_max_call_stack_size_to_capture(&self, ret: Ptr<DispatchResponse>, size: i32) {
        if size < 0 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"maxCallStackSizeToCapture should be non-negative".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime agent is not enabled".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(MAX_CALL_STACK_SIZE_TO_CAPTURE.p().cast());
                    t.live()
                },
                size,
            );
        }
        self.m_inspector.debugger().set_max_call_stack_size_to_capture(self.p(), size);
        DispatchResponse::success(ret);
    }

    pub unsafe fn discard_console_entries(&self, ret: Ptr<DispatchResponse>) {
        let storage = self.m_inspector.ensure_console_message_storage(self.m_session.context_group_id());
        storage.clear();
        DispatchResponse::success(ret);
    }

    pub unsafe fn compile_script(
        &self,
        ret: Ptr<DispatchResponse>,
        expression: Ptr<String16>,
        source_url: Ptr<String16>,
        persist_script: bool,
        execution_context_id: optional_2<i32>,
        script_id: Ptr<OptionalString16>,
        exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        if !self.m_enabled {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime agent is not enabled".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                self.m_inspector,
                self.m_session.context_group_id(),
                execution_context_id,
                /* uniqueContextId */ Ptr::to(&mut rt::scoped(OptionalString16::new()).0),
                context_id.p()
            )
        );
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(self.m_session, context_id));
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if !persist_script {
            self.m_inspector.debugger().mute_script_parsed_events();
        }
        let mut script = Local::<Script>::new();
        let is_ok = self.m_inspector.compile_script(scope.context(), expression, source_url).to_local(script.p());
        if !persist_script {
            self.m_inspector.debugger().unmute_script_parsed_events();
        }
        if !is_ok {
            if scope.try_catch().has_caught() {
                {
                    rt::temp!(t, String16);
                    rt::object!(
                        DispatchResponse,
                        t_2 = scope.injected_script().create_exception_details(
                            scope.try_catch(),
                            {
                                *t.p().m() = String16::new();
                                t.live()
                            },
                            exception_details
                        )
                    );
                    response.assign_move(t_2);
                }
                if !response.is_success() {
                    *ret.m() = DispatchResponse::new_move(response);
                    return;
                }
                DispatchResponse::success(ret);
                return;
            } else {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Script compilation failed".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
        }
        if !persist_script {
            DispatchResponse::success(ret);
            return;
        }
        rt::object!(script_value_id = String16::from_integer(script.get_unbound_script().script_id()));
        rt::scoped!(
            UniquePtrScript,
            global = UniquePtrScript::with_ptr(rt::new_at(
                rt::operator_new(size_of::<Global<Script>>()).cast::<Global<Script>>(),
                Global::with_isolate(self.m_inspector.isolate(), script)
            ))
        );
        let global_2 = global.p();
        self.m_compiled_scripts.index_copy(script_value_id).assign_move::<(), (), ()>(global_2);
        script_id.assign_value(script_value_id);
        DispatchResponse::success(ret);
    }

    pub unsafe fn run_script(
        &self,
        script_id: Ptr<String16>,
        execution_context_id: optional_2<i32>,
        object_group: Ptr<OptionalString16>,
        silent: optional_2<bool>,
        include_command_line_api: optional_2<bool>,
        return_by_value: optional_2<bool>,
        generate_preview: optional_2<bool>,
        await_promise: optional_2<bool>,
        mut callback: unique_ptr<RunScriptCallback, default_delete<RunScriptCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        if !self.m_enabled {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(c"Runtime agent is not enabled".p(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<RunScriptCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        let it = self.m_compiled_scripts.find_mut(script_id);
        if eq(it, self.m_compiled_scripts.end_mut()) {
            {
                let a = callback.arrow();
                rt::scoped!(string, t = string::with_value(c"No script with given id".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<RunScriptCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                self.m_inspector,
                self.m_session.context_group_id(),
                execution_context_id,
                /* uniqueContextId */ Ptr::to(&mut rt::scoped(OptionalString16::new()).0),
                context_id.p()
            )
        );
        if !response.is_success() {
            callback.arrow().cast::<RunScriptCallbackImpl>().send_failure(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(self.m_session, context_id));
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<RunScriptCallbackImpl>().send_failure(response);
            return;
        }
        if silent.value_or(Ptr::to(&mut false)) {
            scope.ignore_exceptions_and_mute_console();
        }
        rt::scoped!(UniquePtrScript, script_wrapper = UniquePtrScript::new_move(it.second.p()));
        self.m_compiled_scripts.erase(it);
        let script = PersistentBase::<Script>::get(&script_wrapper, self.m_inspector.isolate());
        if script.base.is_empty() {
            {
                let a = callback.arrow();
                rt::scoped!(string, t = string::with_value(c"Script execution failed".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<RunScriptCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        if include_command_line_api.value_or(Ptr::to(&mut false)) {
            scope.install_command_line_api();
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(scope.context(), MicrotasksScopeType::RunMicrotasks)
            );
            script.run(scope.context())
        };
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<RunScriptCallbackImpl>().send_failure(response);
            return;
        }
        rt::scoped!(unique_ptr<WrapOptions, default_delete<WrapOptions>>, wrap_options = unique_ptr::<WrapOptions, default_delete<WrapOptions>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = get_wrap_options(return_by_value, generate_preview, self.m_inspector.isolate(), wrap_options.p())
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            callback.arrow().cast::<RunScriptCallbackImpl>().send_failure(response);
            return;
        }
        if !await_promise.value_or(Ptr::to(&mut false)) || scope.try_catch().has_caught() {
            // throwOnSideEffect
            {
                let a = scope.injected_script();
                let a_2 = scope.try_catch();
                rt::object!(String16, t = object_group.value_or_i8_array(Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1])));
                wrap_evaluate_result_async::<_, RunScriptCallbackImpl>(
                    a,
                    maybe_result_value,
                    a_2,
                    t,
                    wrap_options.deref(),
                    false,
                    callback.get(),
                );
            }
            return;
        }
        // replMode
        rt::temp!(t, String16);
        scope.injected_script().add_promise_callback(
            self.m_session,
            MaybeLocal::from_local(maybe_result_value.to_local_checked()),
            {
                object_group.value_or_i8_array(t.p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
                t.live()
            },
            unique_ptr::new_move(wrap_options.p()),
            false,
            EvaluateCallbackWrapper::wrap(unique_ptr::new_move(callback.p())),
        );
    }

    pub unsafe fn query_objects(
        &self,
        ret: Ptr<DispatchResponse>,
        prototype_object_id: Ptr<String16>,
        object_group: Ptr<OptionalString16>,
        objects: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        rt::object!(scope = ObjectScope::construct(self.m_session, prototype_object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if !scope.object().is_object() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Prototype should be instance of Object".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let result_array = self.m_inspector.debugger().query_objects(scope.context(), scope.object().as_());
        rt::temp!(t, String16);
        rt::temp!(t_3, WrapOptions);
        rt::temp!(t_2, WrapOptions);
        scope.injected_script().wrap_object(
            ret,
            Local::from_local_array(result_array),
            {
                object_group.value_or_string16(t.p(), scope.object_group_name());
                t.live()
            },
            {
                *t_3.p().m() = WrapOptions {
                    mode: WrapMode::IdOnly,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                };
                t_2.p().construct_move(t_3.live());
                t_2.live()
            },
            objects,
        );
    }

    pub unsafe fn global_lexical_scope_names(
        &self,
        ret: Ptr<DispatchResponse>,
        execution_context_id: optional_2<i32>,
        out_names: Ptr<UniquePtrString16Vector>,
    ) {
        let mut context_id: i32 = 0;
        rt::object!(
            DispatchResponse,
            response = ensure_context(
                self.m_inspector,
                self.m_session.context_group_id(),
                execution_context_id,
                /* uniqueContextId */ Ptr::to(&mut rt::scoped(OptionalString16::new()).0),
                context_id.p()
            )
        );
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::object!(scope = InjectedScriptContextScope::construct(self.m_session, context_id));
        {
            rt::object!(DispatchResponse, t = scope.initialize());
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(VectorStringGlobal, names = VectorStringGlobal::new());
        global_lexical_scope_names(scope.context(), names.p());
        out_names.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, UniquePtrString16Vector>(vector::<String16, allocator<String16>>::new()))
                .0,
        ));
        let mut i: usize = 0;
        while i < names.size() {
            {
                rt::temp!(t, String16);
                out_names.arrow().emplace_back_with_arg_2::<String16, String16>({
                    to_protocol_string(
                        t.p(),
                        self.m_inspector.isolate(),
                        names.index_mut(i).get(self.m_inspector.isolate()),
                    );
                    t.live()
                });
            }
            i += 1;
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_isolate_id(&self, ret: Ptr<DispatchResponse>, out_isolate_id: Ptr<String16>) {
        if !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime.getIsolateId is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::local!(buf, [i8; 40]);
        rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"%lx".p(), rt::va!(self.m_inspector.isolate_id()));
        {
            rt::object!(t = String16::construct_from_str(buf.cast()));
            out_isolate_id.assign_move(t);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_heap_usage(
        &self,
        ret: Ptr<DispatchResponse>,
        out_used_size: Ptr<f64>,
        out_total_size: Ptr<f64>,
        out_embedder_heap_used_size: Ptr<f64>,
        out_backing_storage_size: Ptr<f64>,
    ) {
        if !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Runtime.getHeapUsage is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::local!(stats = HeapStatistics::construct());
        self.m_inspector.isolate().get_heap_statistics(stats);
        *out_used_size.m() = stats.used_heap_size() as f64;
        *out_total_size.m() = stats.total_heap_size() as f64;
        *out_backing_storage_size.m() = stats.external_memory() as f64;
        let cpp_heap = self.m_inspector.isolate().get_cpp_heap();
        rt::object!(heap_statistics::HeapStatistics, cpp_stats = cpp_heap.collect_statistics(DetailLevel::Brief));
        *out_embedder_heap_used_size.m() = cpp_stats.used_size_bytes as f64;
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate_execution(
        &self,
        mut callback: unique_ptr<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        if !matches!(self.m_session.client_trust_level(), ClientTrustLevel::FullyTrusted) {
            {
                let a = callback.arrow();
                rt::scoped!(
                    string,
                    t = string::with_value(
                        c"Runtime.terminateExecution is not allowed for untrusted clients".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(t_2 = DispatchResponse::server_error(t.p()));
                a.cast::<TerminateExecutionCallbackImpl>().send_failure(t_2);
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_inspector.isolate()));
        let default_context =
            self.m_inspector.client().dyn_ensure_default_context_in_group(self.m_session.context_group_id());
        self.m_inspector.debugger().terminate_execution(default_context, unique_ptr::new_move(callback.p()));
    }
}

pub unsafe fn get_or_create_dictionary(dict: Ptr<DictionaryValue>, key: Ptr<String16>) -> Ptr<DictionaryValue> {
    let bindings = dict.get_object(key);
    if !bindings.is_null() {
        return bindings;
    }
    dict.set_object(key, DictionaryValue::create());
    dict.get_object(key)
}

impl V8RuntimeAgentImpl {
    pub unsafe fn add_binding_string16(
        &self,
        ret: Ptr<DispatchResponse>,
        name: Ptr<String16>,
        execution_context_id: optional_2<i32>,
        execution_context_name: Ptr<OptionalString16>,
    ) {
        if execution_context_id.has_value()
            && __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                &execution_context_name.base,
            )
        {
            DispatchResponse::invalid_params(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"executionContextName is mutually exclusive with executionContextId".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if execution_context_id.has_value() {
            let context_id = *execution_context_id.value_mut();
            rt::scoped!(
                shared_ptr<InspectedContext>,
                context = self.m_inspector.get_context_with_context_id(self.m_session.context_group_id(), context_id)
            );
            if !context.to_bool() {
                DispatchResponse::invalid_params(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Cannot find execution context with given executionContextId".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            self.add_binding(context.get(), name);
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
            &execution_context_name.base,
        ) {
            let context_bindings: Ptr<DictionaryValue> = {
                let m_state = self.m_state;
                rt::object!(t = String16::construct_from_str(CONTEXT_BINDINGS.p().cast()));
                get_or_create_dictionary(m_state, t)
            };
            let bindings = get_or_create_dictionary(context_bindings, execution_context_name.value_mut());
            bindings.set_boolean(name, true);
        } else {
            let global_bindings: Ptr<DictionaryValue> = {
                let m_state = self.m_state;
                rt::object!(t = String16::construct_from_str(GLOBAL_BINDINGS.p().cast()));
                get_or_create_dictionary(m_state, t)
            };
            global_bindings.set_boolean(name, true);
        }
        self.m_inspector.for_each_context(
            self.m_session.context_group_id(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        if __optional_storage_base::<String16, __optional_destruct_base<String16>>::has_value(
                            &execution_context_name.base,
                        ) && {
                            rt::temp!(t, String16);
                            (*execution_context_name.value_mut()).ne({
                                context.human_readable_name(t.p());
                                t.live()
                            })
                        } {
                            return;
                        }
                        self.add_binding(context, name);
                    }
                ))
                .0,
            ),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn binding_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() != 1 || !info.index(0).is_string() {
            info.get_isolate()
                .throw_error::<49, 49>(Ptr::new(rt::literal(b"Invalid arguments: should be exactly one string.\0")));
            return;
        }
        let inspector = get_inspector(isolate).cast::<V8InspectorImpl>();
        let context_id = InspectedContext::context_id_with_context(isolate.get_current_context());
        let context_group_id = inspector.context_group_id_i32(context_id);
        rt::object!(String16, name = to_protocol_string(isolate, info.data_v2().as_value().as_string()));
        rt::object!(String16, payload = to_protocol_string(isolate, info.index(0).as_string()));
        inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        session.runtime_agent().binding_called(name, payload, context_id);
                    }
                ))
                .0,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn binding_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::binding_callback(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_binding(&self, context: Ptr<InspectedContext>, name: Ptr<String16>) {
        let context_id = context.context_id();
        let it = self.m_active_bindings.find_mut(name);
        if !eq(it, self.m_active_bindings.end_mut()) && it.second.count(context_id.p()) != 0 {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_inspector.isolate()));
        let local_context = context.context();
        let global = local_context.global();
        let v8_name = to_v8_string(self.m_inspector.isolate(), name);
        let mut function_value = Local::<Value>::new();
        rt::object!(microtasks = MicrotasksScope::construct(local_context, MicrotasksScopeType::DoNotRunMicrotasks));
        if Function::make(
            local_context,
            Some(Self::binding_callback_plain),
            Local::from_local(v8_name),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )
        .to_local_2(function_value.p())
        {
            global.set(local_context, Local::from_local(v8_name), function_value);
            // The context might have been destroyed during the Set() call due to
            // re-entrant JS.
            if !rt::scoped(self.m_inspector.get_context_with_context_id(self.m_session.context_group_id(), context_id))
                .0
                .to_bool()
            {
                return;
            }
            self.m_active_bindings.index_copy(name).insert_copy(context_id.p());
        }
    }

    pub unsafe fn remove_binding(&self, ret: Ptr<DispatchResponse>, name: Ptr<String16>) {
        let context_bindings: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(CONTEXT_BINDINGS.p().cast());
                t.live()
            })
        };
        if !context_bindings.is_null() {
            let mut i: usize = 0;
            while i < context_bindings.size() {
                let bindings_for_context: Ptr<DictionaryValue> = {
                    rt::object!(pair<String16, Ptr<Protocol::Value>>, t = context_bindings.at(i));
                    DictionaryValue::cast(t.second)
                };
                bindings_for_context.remove(name);
                i += 1;
            }
        }
        let global_bindings: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(GLOBAL_BINDINGS.p().cast());
                t.live()
            })
        };
        if !global_bindings.is_null() {
            global_bindings.remove(name);
        }
        self.m_active_bindings.erase_value_3(name);
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_exception_details(
        &self,
        ret: Ptr<DispatchResponse>,
        error_object_id: Ptr<String16>,
        out_exception_details: Ptr<unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>>,
    ) {
        rt::object!(scope = ObjectScope::construct(self.m_session, error_object_id));
        rt::object!(DispatchResponse, response = scope.initialize());
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        let error = scope.object();
        if !error.is_native_error() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"errorObjectId is not a JS error object".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let message = create_message_from_exception(self.m_inspector.isolate(), error);
        {
            rt::object!(
                DispatchResponse,
                t = scope.injected_script().create_exception_details_message(
                    message,
                    error,
                    scope.object_group_name(),
                    out_exception_details
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::check!(out_exception_details.to_bool(), v8_fatal, c"*out_exceptionDetails");
        // When an exception object is present, `createExceptionDetails` assumes
        // the exception is uncaught and will overwrite the text field to "Uncaught".
        // Lets use the normal message text instead.
        {
            rt::temp!(t, String16);
            out_exception_details.set_text({
                to_protocol_string(t.p(), self.m_inspector.isolate(), message.get());
                t.live()
            });
        }
        // Check if the exception has any metadata on the inspector and also attach
        // it.
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, data = self.m_inspector.get_associated_exception_data_for_protocol(error));
        if data.to_bool() {
            out_exception_details.set_exception_meta_data(unique_ptr::new_move(data.p()));
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn binding_called(&self, name: Ptr<String16>, payload: Ptr<String16>, execution_context_id: i32) {
        if self.m_active_bindings.count_string16(name) == 0 {
            return;
        }
        self.m_frontend.binding_called(name, payload, execution_context_id);
        self.m_frontend.flush();
    }

    pub unsafe fn add_bindings(&self, context: Ptr<InspectedContext>) {
        let context_group_id = context.context_group_id();
        let context_id = context.context_id();
        rt::object!(String16, mut context_name = context.human_readable_name());
        if !self.m_enabled {
            return;
        }
        let global_bindings: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(GLOBAL_BINDINGS.p().cast());
                t.live()
            })
        };
        if !global_bindings.is_null() {
            let mut i: usize = 0;
            while i < global_bindings.size() {
                {
                    rt::object!(pair<String16, Ptr<Protocol::Value>>, t = global_bindings.at(i));
                    self.add_binding(context, t.first.p());
                }
                if !rt::scoped(self.m_inspector.get_context_with_context_id(context_group_id, context_id)).0.to_bool() {
                    return;
                }
                i += 1;
            }
        }
        let context_bindings: Ptr<DictionaryValue> = {
            rt::temp!(t, String16);
            self.m_state.get_object({
                t.p().construct_from_str(CONTEXT_BINDINGS.p().cast());
                t.live()
            })
        };
        if !context_bindings.is_null() {
            let bindings = context_bindings.get_object(context_name.p());
            if !bindings.is_null() {
                let mut i: usize = 0;
                while i < bindings.size() {
                    {
                        rt::object!(pair<String16, Ptr<Protocol::Value>>, t = bindings.at(i));
                        self.add_binding(context, t.first.p());
                    }
                    if !rt::scoped(self.m_inspector.get_context_with_context_id(context_group_id, context_id))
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

    pub unsafe fn restore(&self) {
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(RUNTIME_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        self.m_frontend.execution_contexts_cleared();
        {
            rt::temp!(t, DispatchResponse);
            self.enable(t.p());
            t.live();
        }
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(CUSTOM_OBJECT_FORMATTER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            self.m_session.set_custom_object_formatter_enabled(true);
        }
        let mut size: i32 = 0;
        if {
            rt::temp!(t, String16);
            self.m_state.get_integer(
                {
                    t.p().construct_from_str(MAX_CALL_STACK_SIZE_TO_CAPTURE.p().cast());
                    t.live()
                },
                size.p(),
            )
        } {
            self.m_inspector.debugger().set_max_call_stack_size_to_capture(self.p(), size);
        }
        self.m_inspector.for_each_context(
            self.m_session.context_group_id(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        self.add_bindings(context);
                    }
                ))
                .0,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Part of the protocol.
    pub unsafe fn enable(&self, ret: Ptr<DispatchResponse>) {
        if self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        self.m_inspector.client().dyn_begin_ensure_all_contexts_in_group(self.m_session.context_group_id());
        self.m().m_enabled = true;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(RUNTIME_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        self.m_inspector
            .debugger()
            .set_max_call_stack_size_to_capture(self.p(), V8StackTraceImpl::DEFAULT_MAX_CALL_STACK_SIZE_TO_CAPTURE);
        self.m_session.report_all_contexts(self.p());
        let storage = self.m_inspector.ensure_console_message_storage(self.m_session.context_group_id());
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = storage.messages().size();
        let storage_id = storage.id();
        for i in 0..size {
            let inspector_storage = self.m_inspector.console_message_storage(self.m_session.context_group_id());
            if inspector_storage.is_null() || inspector_storage.id() != storage_id {
                break;
            }
            if i >= storage.messages().size() {
                break;
            }
            rt::object!(message = V8ConsoleMessage::construct_copy((*storage.messages().index::<64>(i)).deref()));
            if !self.report_message(message, false) {
                break;
            }
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        if !self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        self.m().m_enabled = false;
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(RUNTIME_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(CONTEXT_BINDINGS.p().cast());
                t.live()
            });
        }
        {
            rt::temp!(t, String16);
            self.m_state.remove({
                t.p().construct_from_str(GLOBAL_BINDINGS.p().cast());
                t.live()
            });
        }
        self.m_inspector.debugger().set_max_call_stack_size_to_capture(self.p(), -1);
        self.m_session.set_custom_object_formatter_enabled(false);
        self.reset();
        self.m_inspector.client().dyn_end_ensure_all_contexts_in_group(self.m_session.context_group_id());
        if !self.m_session.debugger_agent().is_null() && !self.m_session.debugger_agent().enabled() {
            rt::temp!(t, DispatchResponse);
            self.m_session.debugger_agent().set_async_call_stack_depth(t.p(), 0);
            t.live();
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn reset(&self) {
        self.m_compiled_scripts.clear();
        if self.m_enabled {
            let session_id = self.m_session.session_id();
            self.m_inspector.for_each_context(
                self.m_session.context_group_id(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                        move |context: Ptr<InspectedContext>| {
                            context.set_reported(session_id, false);
                        }
                    ))
                    .0,
                ),
            );
            self.m_frontend.execution_contexts_cleared();
        }
    }

    pub unsafe fn report_execution_context_created(&self, context: Ptr<InspectedContext>) {
        if !self.m_enabled {
            return;
        }
        context.set_reported(self.m_session.session_id(), true);
        rt::scoped!(unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>, description = {
            rt::scoped!(ExecutionContextDescriptionBuilder<0>, t = ExecutionContextDescription::create());
            rt::temp!(t_4, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            t.set_id(context.context_id()).set_name({
                context.human_readable_name(t_4.p());
                t_4.live()
            }).set_origin({
                context.origin(t_2.p());
                t_2.live()
            }).set_unique_id({
                context.unique_id().to_string(t_3.p());
                t_3.live()
            }).build()
        });
        rt::object!(String16, mut aux = context.aux_data());
        if !aux.is_empty() {
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor_u16(span::with_first(aux.characters16(), aux.length()), cbor.p());
            description.set_aux_data(DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                cbor.data_mut(),
                cbor.size(),
            )));
        }
        self.m_frontend.execution_context_created(unique_ptr::new_move(description.p()));
    }

    pub unsafe fn report_execution_context_destroyed(&self, context: Ptr<InspectedContext>) {
        if self.m_enabled && context.is_reported(self.m_session.session_id()) {
            context.set_reported(self.m_session.session_id(), false);
            let a = context.context_id();
            rt::object!(String16, t = context.unique_id().to_string());
            self.m_frontend.execution_context_destroyed(a, t);
        }
    }

    pub unsafe fn inspect(
        &self,
        mut object_to_inspect: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut hints: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        execution_context_id: i32,
    ) {
        let _object_to_inspect = rt::guard(object_to_inspect.p());
        let _hints = rt::guard(hints.p());
        if self.m_enabled {
            self.m_frontend.inspect_requested(
                unique_ptr::new_move(object_to_inspect.p()),
                unique_ptr::new_move(hints.p()),
                optional_2::from_value_2(execution_context_id),
            );
        }
    }

    pub unsafe fn message_added(&self, message: Ptr<V8ConsoleMessage>) {
        if self.m_enabled {
            self.report_message(message, true);
        }
    }

    pub unsafe fn report_message(&self, message: Ptr<V8ConsoleMessage>, generate_preview: bool) -> bool {
        message.report_to_frontend_with_session(self.m_frontend.p(), self.m_session, generate_preview);
        self.m_frontend.flush();
        self.m_inspector.has_console_message_storage(self.m_session.context_group_id())
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_runtime_agent_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
