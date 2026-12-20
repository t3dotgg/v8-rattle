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

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value_vtable};
use crate::gen_::src::inspector::protocol::Runtime::{
    AwaitPromiseCallbackImpl, Backend, Backend_CallFunctionOnCallback, Backend_EvaluateCallback,
    Backend_RunScriptCallback, CallFunctionOnCallbackImpl, EvaluateCallbackImpl, ExceptionDetails,
    ExecutionContextDescription, ExecutionContextDescription_ExecutionContextDescriptionBuilder_0,
    ExecutionContextDescription_ExecutionContextDescriptionBuilder_10,
    ExecutionContextDescription_ExecutionContextDescriptionBuilder_14,
    ExecutionContextDescription_ExecutionContextDescriptionBuilder_2,
    ExecutionContextDescription_ExecutionContextDescriptionBuilder_30, Frontend, RunScriptCallbackImpl,
    SerializationOptions, SerializationOptions_SerializationEnum_Deep, SerializationOptions_SerializationEnum_IdOnly,
    SerializationOptions_SerializationEnum_Json, TerminateExecutionCallbackImpl,
};
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_inspector::{V8Inspector, V8InspectorClient_vtable};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, LocalVector_Name, LocalVector_Value, Local_Context, Local_Data, Local_Message, Local_Name,
    Local_Object, Local_Promise, Local_UnboundScript, Local_Value, MaybeLocal_Function, MaybeLocal_Object,
    MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Object, PersistentBase_String_, v8_Global_Script_b5d96, v8_PersistentBase_Script_834a7,
};
use crate::include::v8_primitive::{Integer, Null};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{Script, UnboundScript};
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_template::constructor_behavior;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{shared_ptr_EvaluateCallback, shared_ptr_V8DebuggerBarrier};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::VectorOf_LocalVector_Value_ref;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_0f91b, __Cr_function_fn_313fc};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, make_unique_WrapOptions_WrapOptions_0, make_unique_vector_String16_0,
    unique_ptr_37ce, unique_ptr_51e9, unique_ptr_AwaitPromiseCallback, unique_ptr_CallFunctionOnCallback,
    unique_ptr_DictionaryValue, unique_ptr_EvaluateCallback, unique_ptr_ExceptionDetails,
    unique_ptr_ExecutionContextDescription, unique_ptr_Global_Script, unique_ptr_RunScriptCallback,
    unique_ptr_SerializationOptions, unique_ptr_TerminateExecutionCallback, unique_ptr_WrapOptions, unique_ptr_f3a3,
    unique_ptr_vector_String16, unique_ptr_vector_unique_ptr_CallArgument,
};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_String16, optional_String16, optional_bool, optional_f64,
};
use crate::src::copies::lib::__utility::pair::pair_String16_Value_ptr;
use crate::src::copies::lib::__vector::vector::{
    vector_0004, vector_Global_String_, vector_String16, vector_db6f, vector_u8, vector_unique_ptr_CallArgument,
};
use crate::src::copies::lib::deque::deque_unique_ptr_V8ConsoleMessage;
use crate::src::copies::lib::span::span_const_u16;
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_1028_ref, op_eq___hash_map_iterator_9450_ref, unordered_map_String16_ce82,
    unordered_map_String16_unordered_set_i32,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::debug::debug_interface::{
    CallFunctionOn, CreateMessageFromException, EvaluateGlobal, EvaluateGlobalMode, GetInspector,
    GlobalLexicalScopeNames, SideEffectCheckScope, ThrowSideEffectError, evaluate_global_mode,
};
use crate::src::inspector::injected_script::{
    EvaluateCallback, InjectedScript, InjectedScript_ContextScope, InjectedScript_ObjectScope, InjectedScript_Scope,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, op_add};
use crate::src::inspector::string_util::{toProtocolString, toV8String, toV8StringInternalized};
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::{V8InspectorImpl, V8InspectorImpl_EvaluateScope};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::ConvertJSONToCBOR_span_const_u16;

pub static customObjectFormatterEnabled: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"customObjectFormatterEnabled"));

pub static maxCallStackSizeToCapture: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"maxCallStackSizeToCapture"));

pub static runtimeEnabled: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"runtimeEnabled"));

pub static contextBindings_: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"contextBindings"));

pub static globalBindings_: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"globalBindings"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_AwaitPromiseCallback {
    pub base: EvaluateCallback,
    pub m_callback: unique_ptr_AwaitPromiseCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_AwaitPromiseCallback_vtable {
    pub destroy: unsafe fn(*mut EvaluateCallbackWrapper_AwaitPromiseCallback),
    pub delete: unsafe fn(*mut EvaluateCallbackWrapper_AwaitPromiseCallback),
    pub sendSuccess: unsafe fn(*mut EvaluateCallbackWrapper_AwaitPromiseCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallbackWrapper_AwaitPromiseCallback, *const DispatchResponse),
}

pub static EvaluateCallbackWrapper_AwaitPromiseCallback_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapper_AwaitPromiseCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapper_AwaitPromiseCallback_vtable {
        destroy: EvaluateCallbackWrapper_AwaitPromiseCallback::dtor,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper_AwaitPromiseCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendSuccess: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper_AwaitPromiseCallback::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        sendFailure: EvaluateCallbackWrapper_AwaitPromiseCallback::sendFailure,
    },
},));

impl EvaluateCallbackWrapper_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const EvaluateCallbackWrapper_AwaitPromiseCallback_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_AwaitPromiseCallback::dtor(&raw mut (*this).m_callback);
        EvaluateCallback::dtor(this as *mut EvaluateCallback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_CallFunctionOnCallback {
    pub base: EvaluateCallback,
    pub m_callback: unique_ptr_CallFunctionOnCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_CallFunctionOnCallback_vtable {
    pub destroy: unsafe fn(*mut EvaluateCallbackWrapper_CallFunctionOnCallback),
    pub delete: unsafe fn(*mut EvaluateCallbackWrapper_CallFunctionOnCallback),
    pub sendSuccess: unsafe fn(*mut EvaluateCallbackWrapper_CallFunctionOnCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallbackWrapper_CallFunctionOnCallback, *const DispatchResponse),
}

pub static EvaluateCallbackWrapper_CallFunctionOnCallback_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapper_CallFunctionOnCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapper_CallFunctionOnCallback_vtable {
        destroy: EvaluateCallbackWrapper_CallFunctionOnCallback::dtor,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper_CallFunctionOnCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendSuccess: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper_CallFunctionOnCallback::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        sendFailure: EvaluateCallbackWrapper_CallFunctionOnCallback::sendFailure,
    },
},));

impl EvaluateCallbackWrapper_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const EvaluateCallbackWrapper_CallFunctionOnCallback_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_CallFunctionOnCallback::dtor(&raw mut (*this).m_callback);
        EvaluateCallback::dtor(this as *mut EvaluateCallback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_EvaluateCallback {
    pub base: EvaluateCallback,
    pub m_callback: unique_ptr_EvaluateCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_EvaluateCallback_vtable {
    pub destroy: unsafe fn(*mut EvaluateCallbackWrapper_EvaluateCallback),
    pub delete: unsafe fn(*mut EvaluateCallbackWrapper_EvaluateCallback),
    pub sendSuccess: unsafe fn(*mut EvaluateCallbackWrapper_EvaluateCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallbackWrapper_EvaluateCallback, *const DispatchResponse),
}

pub static EvaluateCallbackWrapper_EvaluateCallback_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapper_EvaluateCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapper_EvaluateCallback_vtable {
        destroy: EvaluateCallbackWrapper_EvaluateCallback::dtor,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper_EvaluateCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendSuccess: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper_EvaluateCallback::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        sendFailure: EvaluateCallbackWrapper_EvaluateCallback::sendFailure,
    },
},));

impl EvaluateCallbackWrapper_EvaluateCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const EvaluateCallbackWrapper_EvaluateCallback_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_EvaluateCallback::dtor(&raw mut (*this).m_callback);
        EvaluateCallback::dtor(this as *mut EvaluateCallback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_RunScriptCallback {
    pub base: EvaluateCallback,
    pub m_callback: unique_ptr_RunScriptCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackWrapper_RunScriptCallback_vtable {
    pub destroy: unsafe fn(*mut EvaluateCallbackWrapper_RunScriptCallback),
    pub delete: unsafe fn(*mut EvaluateCallbackWrapper_RunScriptCallback),
    pub sendSuccess: unsafe fn(*mut EvaluateCallbackWrapper_RunScriptCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallbackWrapper_RunScriptCallback, *const DispatchResponse),
}

pub static EvaluateCallbackWrapper_RunScriptCallback_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackWrapper_RunScriptCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EvaluateCallbackWrapper_RunScriptCallback_vtable {
        destroy: EvaluateCallbackWrapper_RunScriptCallback::dtor,
        delete: |p0| unsafe {
            EvaluateCallbackWrapper_RunScriptCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        sendSuccess: |p0, p1, p2| unsafe {
            EvaluateCallbackWrapper_RunScriptCallback::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        sendFailure: EvaluateCallbackWrapper_RunScriptCallback::sendFailure,
    },
},));

impl EvaluateCallbackWrapper_RunScriptCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const EvaluateCallbackWrapper_RunScriptCallback_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_RunScriptCallback::dtor(&raw mut (*this).m_callback);
        EvaluateCallback::dtor(this as *mut EvaluateCallback);
    }
}

impl EvaluateCallbackWrapper_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn wrap(mut callback: unique_ptr_AwaitPromiseCallback) -> shared_ptr_EvaluateCallback {
        let _callback = rt::guard(&raw mut callback);
        shared_ptr_EvaluateCallback::new_91f4(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(unique_ptr_AwaitPromiseCallback::new(&raw mut callback)),
        ))
    }
}

impl EvaluateCallbackWrapper_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn wrap(mut callback: unique_ptr_CallFunctionOnCallback) -> shared_ptr_EvaluateCallback {
        let _callback = rt::guard(&raw mut callback);
        shared_ptr_EvaluateCallback::new_1f9b(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(unique_ptr_CallFunctionOnCallback::new(&raw mut callback)),
        ))
    }
}

impl EvaluateCallbackWrapper_EvaluateCallback {
    #[inline]
    pub unsafe fn wrap(mut callback: unique_ptr_EvaluateCallback) -> shared_ptr_EvaluateCallback {
        let _callback = rt::guard(&raw mut callback);
        shared_ptr_EvaluateCallback::new_14f7(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(unique_ptr_EvaluateCallback::new(&raw mut callback)),
        ))
    }
}

impl EvaluateCallbackWrapper_RunScriptCallback {
    #[inline]
    pub unsafe fn wrap(mut callback: unique_ptr_RunScriptCallback) -> shared_ptr_EvaluateCallback {
        let _callback = rt::guard(&raw mut callback);
        shared_ptr_EvaluateCallback::new_6420(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(unique_ptr_RunScriptCallback::new(&raw mut callback)),
        ))
    }
}

impl EvaluateCallbackWrapper_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        let this_1 = (*this).m_callback.op_arrow();
        AwaitPromiseCallbackImpl::sendSuccess(
            this_1 as *mut AwaitPromiseCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }
}

impl EvaluateCallbackWrapper_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        let this_1 = (*this).m_callback.op_arrow();
        CallFunctionOnCallbackImpl::sendSuccess(
            this_1 as *mut CallFunctionOnCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }
}

impl EvaluateCallbackWrapper_EvaluateCallback {
    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        let this_1 = (*this).m_callback.op_arrow();
        EvaluateCallbackImpl::sendSuccess(
            this_1 as *mut EvaluateCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }
}

impl EvaluateCallbackWrapper_RunScriptCallback {
    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        let this_1 = (*this).m_callback.op_arrow();
        RunScriptCallbackImpl::sendSuccess(
            this_1 as *mut RunScriptCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
    }
}

impl EvaluateCallbackWrapper_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        let this_1 = (*this).m_callback.op_arrow();
        AwaitPromiseCallbackImpl::sendFailure(this_1 as *mut AwaitPromiseCallbackImpl, response);
    }
}

impl EvaluateCallbackWrapper_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        let this_1 = (*this).m_callback.op_arrow();
        CallFunctionOnCallbackImpl::sendFailure(this_1 as *mut CallFunctionOnCallbackImpl, response);
    }
}

impl EvaluateCallbackWrapper_EvaluateCallback {
    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        let this_1 = (*this).m_callback.op_arrow();
        EvaluateCallbackImpl::sendFailure(this_1 as *mut EvaluateCallbackImpl, response);
    }
}

impl EvaluateCallbackWrapper_RunScriptCallback {
    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        let this_1 = (*this).m_callback.op_arrow();
        RunScriptCallbackImpl::sendFailure(this_1 as *mut RunScriptCallbackImpl, response);
    }
}

impl EvaluateCallbackWrapper_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn new(mut callback: unique_ptr_AwaitPromiseCallback) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this =
            Self { base: EvaluateCallback::new(), m_callback: unique_ptr_AwaitPromiseCallback::new(&raw mut callback) };
        this.base.vptr = &raw const EvaluateCallbackWrapper_AwaitPromiseCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl EvaluateCallbackWrapper_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn new(mut callback: unique_ptr_CallFunctionOnCallback) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: EvaluateCallback::new(),
            m_callback: unique_ptr_CallFunctionOnCallback::new(&raw mut callback),
        };
        this.base.vptr = &raw const EvaluateCallbackWrapper_CallFunctionOnCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl EvaluateCallbackWrapper_EvaluateCallback {
    #[inline]
    pub unsafe fn new(mut callback: unique_ptr_EvaluateCallback) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this =
            Self { base: EvaluateCallback::new(), m_callback: unique_ptr_EvaluateCallback::new(&raw mut callback) };
        this.base.vptr = &raw const EvaluateCallbackWrapper_EvaluateCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl EvaluateCallbackWrapper_RunScriptCallback {
    #[inline]
    pub unsafe fn new(mut callback: unique_ptr_RunScriptCallback) -> Self {
        let _callback = rt::guard(&raw mut callback);
        let mut this =
            Self { base: EvaluateCallback::new(), m_callback: unique_ptr_RunScriptCallback::new(&raw mut callback) };
        this.base.vptr = &raw const EvaluateCallbackWrapper_RunScriptCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub unsafe fn wrapEvaluateResultAsync_CallFunctionOnCallback(
    injectedScript: *mut InjectedScript,
    maybeResultValue: MaybeLocal_Value,
    tryCatch: *const TryCatch,
    objectGroup: *const String16,
    wrapOptions: *const WrapOptions,
    throwOnSideEffect: bool,
    callback: *mut Backend_CallFunctionOnCallback,
) -> bool {
    let mut result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
    let _result = rt::guard(&raw mut result);
    let mut exceptionDetails = unique_ptr_ExceptionDetails::new_bd8e();
    let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
    let mut response = rt::room!(DispatchResponse);
    InjectedScript::wrapEvaluateResult(
        &raw mut response,
        injectedScript,
        maybeResultValue,
        tryCatch,
        objectGroup,
        wrapOptions,
        throwOnSideEffect,
        &raw mut result,
        &raw mut exceptionDetails,
    );
    let _response = rt::guard(&raw mut response);
    if DispatchResponse::IsSuccess(&raw const response) {
        CallFunctionOnCallbackImpl::sendSuccess(
            callback as *mut CallFunctionOnCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
        return true;
    }
    CallFunctionOnCallbackImpl::sendFailure(callback as *mut CallFunctionOnCallbackImpl, &raw const response);
    false
}

pub unsafe fn wrapEvaluateResultAsync_EvaluateCallback(
    injectedScript: *mut InjectedScript,
    maybeResultValue: MaybeLocal_Value,
    tryCatch: *const TryCatch,
    objectGroup: *const String16,
    wrapOptions: *const WrapOptions,
    throwOnSideEffect: bool,
    callback: *mut Backend_EvaluateCallback,
) -> bool {
    let mut result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
    let _result = rt::guard(&raw mut result);
    let mut exceptionDetails = unique_ptr_ExceptionDetails::new_bd8e();
    let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
    let mut response = rt::room!(DispatchResponse);
    InjectedScript::wrapEvaluateResult(
        &raw mut response,
        injectedScript,
        maybeResultValue,
        tryCatch,
        objectGroup,
        wrapOptions,
        throwOnSideEffect,
        &raw mut result,
        &raw mut exceptionDetails,
    );
    let _response = rt::guard(&raw mut response);
    if DispatchResponse::IsSuccess(&raw const response) {
        EvaluateCallbackImpl::sendSuccess(
            callback as *mut EvaluateCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
        return true;
    }
    EvaluateCallbackImpl::sendFailure(callback as *mut EvaluateCallbackImpl, &raw const response);
    false
}

pub unsafe fn wrapEvaluateResultAsync_RunScriptCallback(
    injectedScript: *mut InjectedScript,
    maybeResultValue: MaybeLocal_Value,
    tryCatch: *const TryCatch,
    objectGroup: *const String16,
    wrapOptions: *const WrapOptions,
    throwOnSideEffect: bool,
    callback: *mut Backend_RunScriptCallback,
) -> bool {
    let mut result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
    let _result = rt::guard(&raw mut result);
    let mut exceptionDetails = unique_ptr_ExceptionDetails::new_bd8e();
    let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
    let mut response = rt::room!(DispatchResponse);
    InjectedScript::wrapEvaluateResult(
        &raw mut response,
        injectedScript,
        maybeResultValue,
        tryCatch,
        objectGroup,
        wrapOptions,
        throwOnSideEffect,
        &raw mut result,
        &raw mut exceptionDetails,
    );
    let _response = rt::guard(&raw mut response);
    if DispatchResponse::IsSuccess(&raw const response) {
        RunScriptCallbackImpl::sendSuccess(
            callback as *mut RunScriptCallbackImpl,
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result),
            unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
        );
        return true;
    }
    RunScriptCallbackImpl::sendFailure(callback as *mut RunScriptCallbackImpl, &raw const response);
    false
}

// Side-effect-free evaluation (`throwOnSideEffect`) does not run microtasks,
// since awaiting a promise or assimilating an arbitrary thenable would run
// user code outside of the side-effect check. Instead, only unwrap the result
// if it is an already fulfilled `v8::Promise` (e.g. an `async` function or a
// REPL mode script that completed synchronously), and report a possible side
// effect otherwise.
pub unsafe fn unwrapPromiseForSideEffectFreeEvaluate(
    scope: *mut InjectedScript_Scope,
    maybeResultValue: MaybeLocal_Value,
    replMode: bool,
) -> MaybeLocal_Value {
    let mut value = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(&raw const maybeResultValue, &raw mut value)
        || !Value::IsPromise(Local_Value::op_arrow(&raw const value))
        || Promise::State(Local_Promise::op_arrow(&value.As_Promise())) as i32 != Promise::kFulfilled as i32
    {
        ThrowSideEffectError(InjectedScript_Scope::context(scope));
        return MaybeLocal_Value::new();
    }
    let mut result = Promise::Result_(Local_Promise::op_arrow(&value.As_Promise()));
    if replMode {
        let isolate = InspectedContext::isolate(InjectedScript::context(InjectedScript_Scope::injectedScript(scope)));
        let mut sideEffectCheckScope = rt::room!(SideEffectCheckScope);
        SideEffectCheckScope::ctor(&raw mut sideEffectCheckScope, isolate);
        let _sideEffectCheckScope = rt::guard(&raw mut sideEffectCheckScope);
        let mut object = Local_Object::new();
        if !MaybeLocal_Object::ToLocal_Object(
            &Value::ToObject(Local_Value::op_arrow(&raw const result), InjectedScript_Scope::context(scope)),
            &raw mut object,
        ) {
            return MaybeLocal_Value::new();
        }
        let dotReplResult = toV8StringInternalized(isolate, c".repl_result".as_ptr());
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const object),
                InjectedScript_Scope::context(scope),
                Local_Value::new_String_(dotReplResult),
            ),
            &raw mut result,
        ) {
            return MaybeLocal_Value::new();
        }
    }
    MaybeLocal_Value::new_Value(result)
}

pub unsafe fn innerCallFunctionOn(
    session: *mut V8InspectorSessionImpl,
    scope: *mut InjectedScript_Scope,
    recv: Local_Value,
    expression: *const String16,
    mut optionalArguments: unique_ptr_vector_unique_ptr_CallArgument,
    silent: bool,
    mut wrapOptions: unique_ptr_WrapOptions,
    userGesture: bool,
    awaitPromise: bool,
    objectGroup: *const String16,
    throwOnSideEffect: bool,
    mut callback: unique_ptr_CallFunctionOnCallback,
) {
    let _optionalArguments = rt::guard(&raw mut optionalArguments);
    let _wrapOptions = rt::guard(&raw mut wrapOptions);
    let _callback = rt::guard(&raw mut callback);
    let inspector = V8InspectorSessionImpl::inspector(session);
    let mut args = LocalVector_Value::new(V8InspectorImpl::isolate(inspector));
    let _args = rt::guard(&raw mut args);
    if optionalArguments.to_bool() {
        let arguments: *mut vector_unique_ptr_CallArgument = optionalArguments.op_deref_bcee();
        let argc = vector_unique_ptr_CallArgument::size(arguments) as i32;
        LocalVector_Value::resize(&raw mut args, argc as usize);
        for i in 0..argc {
            let mut response = rt::room!(DispatchResponse);
            InjectedScript::resolveCallArgument(
                &raw mut response,
                InjectedScript_Scope::injectedScript(scope),
                (*vector_unique_ptr_CallArgument::op_index(arguments, i as usize)).get(),
                LocalVector_Value::op_index(&raw mut args, i as usize),
            );
            let _response = rt::guard(&raw mut response);
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_1 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_1 as *mut CallFunctionOnCallbackImpl, &raw const response);
                return;
            }
        }
    }
    if silent {
        InjectedScript_Scope::ignoreExceptionsAndMuteConsole(scope);
    }
    if userGesture {
        InjectedScript_Scope::pretendUserGesture(scope);
    }
    // Temporarily enable allow evals for inspector.
    InjectedScript_Scope::allowCodeGenerationFromStrings(scope);
    let mut maybeFunctionValue = MaybeLocal_Value::new();
    let mut functionScript = v8_Local_Script_c65f6::new();
    if {
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_5, String16);
        v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
            &V8InspectorImpl::compileScript(
                inspector,
                InjectedScript_Scope::context(scope),
                {
                    String16::op_add(
                        t_2.p(),
                        {
                            op_add(t_3.p(), c"(".as_ptr(), expression);
                            t_3.live()
                        },
                        {
                            String16::ctor_i8_ptr(t_4.p(), c")".as_ptr());
                            t_4.live()
                        },
                    );
                    t_2.live()
                },
                {
                    String16::ctor(t_5.p());
                    t_5.live()
                },
            ),
            &raw mut functionScript,
        )
    } {
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(
            &raw mut microtasksScope,
            InjectedScript_Scope::context(scope),
            if throwOnSideEffect { MicrotasksScope::kDoNotRunMicrotasks } else { MicrotasksScope::kRunMicrotasks },
        );
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        maybeFunctionValue = Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const functionScript),
            InjectedScript_Scope::context(scope),
        );
    }
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    let mut response = rt::room!(DispatchResponse);
    InjectedScript_Scope::initialize(&raw mut response, scope);
    let _response_2 = rt::guard(&raw mut response);
    if !DispatchResponse::IsSuccess(&raw const response) {
        let this_6 = callback.op_arrow();
        CallFunctionOnCallbackImpl::sendFailure(this_6 as *mut CallFunctionOnCallbackImpl, &raw const response);
        return;
    }
    if TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope)) {
        {
            rt::temp!(t_8, WrapOptions);
            rt::temp!(t_7, WrapOptions);
            wrapEvaluateResultAsync_CallFunctionOnCallback(
                InjectedScript_Scope::injectedScript(scope),
                maybeFunctionValue,
                InjectedScript_Scope::tryCatch(scope),
                objectGroup,
                {
                    WrapOptions::ctor(t_7.p(), {
                        *t_8.p() = WrapOptions {
                            mode: wrap_mode::kIdOnly,
                            serializationOptions: WrapSerializationOptions {
                                maxDepth: kMaxInt,
                                additionalParameters: Global_Object::new(),
                            },
                        };
                        t_8.live()
                    });
                    t_7.live()
                },
                throwOnSideEffect,
                callback.get(),
            )
        };
        return;
    }
    let mut functionValue = Local_Value::new();
    if !MaybeLocal_Value::ToLocal_Value(&raw const maybeFunctionValue, &raw mut functionValue)
        || !Value::IsFunction(Local_Value::op_arrow(&raw const functionValue))
    {
        {
            rt::temp!(t_11, string);
            rt::temp!(t_10, DispatchResponse);
            let this_9 = callback.op_arrow();
            CallFunctionOnCallbackImpl::sendFailure(this_9 as *mut CallFunctionOnCallbackImpl, {
                DispatchResponse::ServerError(t_10.p(), {
                    string::ctor_0(
                        t_11.p(),
                        c"Given expression does not evaluate to a function".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_11.live()
                });
                t_10.live()
            });
        }
        return;
    }
    let mut maybeResultValue = MaybeLocal_Value::new();
    {
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(
            &raw mut microtasksScope,
            InjectedScript_Scope::context(scope),
            if throwOnSideEffect { MicrotasksScope::kDoNotRunMicrotasks } else { MicrotasksScope::kRunMicrotasks },
        );
        let _microtasksScope_2 = rt::guard(&raw mut microtasksScope);
        maybeResultValue = CallFunctionOn(
            InjectedScript_Scope::context(scope),
            functionValue.As_Function(),
            recv,
            VectorOf_LocalVector_Value_ref(&raw mut args),
            throwOnSideEffect,
        );
    }
    // Re-initialize after running client's code, as it could have destroyed
    // context or session.
    {
        rt::temp!(t_12, DispatchResponse);
        InjectedScript_Scope::initialize(t_12.p(), scope);
        DispatchResponse::op_assign(&raw mut response, t_12.live())
    };
    if !DispatchResponse::IsSuccess(&raw const response) {
        let this_13 = callback.op_arrow();
        CallFunctionOnCallbackImpl::sendFailure(this_13 as *mut CallFunctionOnCallbackImpl, &raw const response);
        return;
    }
    if awaitPromise && throwOnSideEffect && !TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope)) {
        // Keep reporting an internal error for an empty result without a caught
        // exception (e.g. when the evaluation timed out).
        if maybeResultValue.IsEmpty() {
            {
                rt::temp!(t_15, DispatchResponse);
                let this_14 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_14 as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::InternalError(t_15.p());
                    t_15.live()
                });
            }
            return;
        }
        maybeResultValue = unwrapPromiseForSideEffectFreeEvaluate(scope, maybeResultValue, false);
        wrapEvaluateResultAsync_CallFunctionOnCallback(
            InjectedScript_Scope::injectedScript(scope),
            maybeResultValue,
            InjectedScript_Scope::tryCatch(scope),
            objectGroup,
            wrapOptions.op_deref_WrapOptions_ptr_0(),
            throwOnSideEffect,
            callback.get(),
        );
        return;
    }
    if !awaitPromise || TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope)) {
        wrapEvaluateResultAsync_CallFunctionOnCallback(
            InjectedScript_Scope::injectedScript(scope),
            maybeResultValue,
            InjectedScript_Scope::tryCatch(scope),
            objectGroup,
            wrapOptions.op_deref_WrapOptions_ptr_0(),
            throwOnSideEffect,
            callback.get(),
        );
        return;
    }
    InjectedScript::addPromiseCallback(
        InjectedScript_Scope::injectedScript(scope),
        session,
        maybeResultValue,
        objectGroup,
        unique_ptr_WrapOptions::new(&raw mut wrapOptions),
        false,
        EvaluateCallbackWrapper_CallFunctionOnCallback::wrap(unique_ptr_CallFunctionOnCallback::new(&raw mut callback)),
    );
}

pub unsafe fn ensureContext(
    ret: *mut DispatchResponse,
    inspector: *mut V8InspectorImpl,
    contextGroupId: i32,
    mut executionContextId: optional_i32,
    uniqueContextId: *mut optional_String16,
    contextId: *mut i32,
) {
    if executionContextId.base.base.base.base.base.__Cr_has_value_const_aec2f() {
        if __optional_storage_base_String16::has_value(&raw const (*uniqueContextId).base.base.base.base.base) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"contextId and uniqueContextId are mutually exclusive".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::InvalidParams(ret, t_1.live());
            }
            return;
        }
        *contextId = *optional_i32::value(&raw mut executionContextId);
    } else if __optional_storage_base_String16::has_value(&raw const (*uniqueContextId).base.base.base.base.base) {
        let mut uniqueId = rt::room!(V8DebuggerId);
        V8DebuggerId::ctor(&raw mut uniqueId, optional_String16::value(uniqueContextId));
        if !V8DebuggerId::isValid(&raw const uniqueId) {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"invalid uniqueContextId".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::InvalidParams(ret, t_2.live());
            }
            return;
        }
        let id = V8InspectorImpl::resolveUniqueContextId(inspector, uniqueId);
        if id == 0 {
            {
                rt::temp!(t_3, string);
                string::ctor_0(t_3.p(), c"uniqueContextId not found".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::InvalidParams(ret, t_3.live());
            }
            return;
        }
        *contextId = id;
    } else {
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let this_4 = V8InspectorImpl::client(inspector);
        let defaultContext: Local_Context = ((**(this_4 as *const *const V8InspectorClient_vtable))
            .ensureDefaultContextInGroup)(this_4, contextGroupId);
        if defaultContext.base.base.IsEmpty() {
            {
                rt::temp!(t_5, string);
                string::ctor_0(t_5.p(), c"Cannot find default execution context".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        *contextId = InspectedContext::contextId_Local_Context(defaultContext);
    }
    DispatchResponse::Success(ret);
}

pub unsafe fn parseAdditionalSerializationParameters(
    ret: *mut DispatchResponse,
    additionalParameters: *mut DictionaryValue,
    isolate: *mut Isolate,
    result: *mut Local_Object,
) {
    let mut keys = LocalVector_Name::new(isolate);
    let _keys = rt::guard(&raw mut keys);
    let mut values = LocalVector_Value::new(isolate);
    let _values = rt::guard(&raw mut values);
    if !additionalParameters.is_null() {
        let mut i: usize = 0;
        while i < DictionaryValue::size(additionalParameters) {
            'next: {
                let mut key = rt::room!(String16);
                {
                    rt::temp!(t_1, pair_String16_Value_ptr);
                    DictionaryValue::at(t_1.p(), additionalParameters, i);
                    String16::v8_inspector_ctor_String16_ref_63135(&raw mut key, &raw mut (*t_1.live()).first);
                }
                let _key = rt::guard(&raw mut key);
                LocalVector_Name::push_back(
                    &raw mut keys,
                    Local_Name::new_String_(toV8String(isolate, &raw const key)),
                );
                let value: *mut crate::gen_::src::inspector::protocol::Protocol::Value = {
                    rt::temp!(t_2, pair_String16_Value_ptr);
                    DictionaryValue::at(t_2.p(), additionalParameters, i);
                    (*t_2.live()).second
                };
                let mut stringValue = rt::room!(String16);
                String16::ctor(&raw mut stringValue);
                let _stringValue = rt::guard(&raw mut stringValue);
                if ((**(value as *const *const Value_vtable)).asString)(value, &raw mut stringValue) {
                    LocalVector_Value::push_back(
                        &raw mut values,
                        Local_Value::new_String_(toV8String(isolate, &raw const stringValue)),
                    );
                    break 'next;
                }
                let mut intValue: i32 = 0;
                if ((**(value as *const *const Value_vtable)).asInteger)(value, &raw mut intValue) {
                    LocalVector_Value::push_back(
                        &raw mut values,
                        Local_Value::new_Integer(Integer::New(isolate, intValue)),
                    );
                    break 'next;
                }
                {
                    rt::temp!(t_3, string);
                    string::ctor_0(
                        t_3.p(),
                        c"Values of serializationOptions.additionalParameters can be only of type string or integer."
                            .as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::InvalidParams(ret, t_3.live());
                }
                return;
            }
            i = i.wrapping_add(1);
        }
    }
    rt::check!(
        LocalVector_Name::size(&raw const keys) == LocalVector_Value::size(&raw const values),
        V8_Fatal,
        c"keys.size() == values.size()"
    );
    *result = Object::New_Local_Value(
        isolate,
        Local_Value::new_Primitive(Null(isolate)),
        LocalVector_Name::data(&raw mut keys),
        LocalVector_Value::data(&raw mut values),
        LocalVector_Name::size(&raw const keys),
    );
    DispatchResponse::Success(ret);
}

pub unsafe fn getWrapOptions_unique_ptr_SerializationOptions(
    ret: *mut DispatchResponse,
    returnByValue: optional_bool,
    generatePreview: optional_bool,
    mut maybeSerializationOptions: unique_ptr_SerializationOptions,
    isolate: *mut Isolate,
    result: *mut unique_ptr_WrapOptions,
) {
    let _maybeSerializationOptions = rt::guard(&raw mut maybeSerializationOptions);
    if maybeSerializationOptions.to_bool() {
        let mut serializationModeStr = rt::room!(String16);
        SerializationOptions::getSerialization(&raw mut serializationModeStr, maybeSerializationOptions.op_arrow());
        let _serializationModeStr = rt::guard(&raw mut serializationModeStr);
        if {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), *SerializationOptions_SerializationEnum_Deep.p());
            String16::op_eq(&raw const serializationModeStr, t_1.live())
        } {
            let mut additionalParameters = Local_Object::new();
            let mut response = rt::room!(DispatchResponse);
            parseAdditionalSerializationParameters(
                &raw mut response,
                SerializationOptions::getAdditionalParameters(
                    maybeSerializationOptions.op_arrow(),
                    std::ptr::null_mut::<DictionaryValue>(),
                ),
                isolate,
                &raw mut additionalParameters,
            );
            let _response = rt::guard(&raw mut response);
            if !DispatchResponse::IsSuccess(&raw const response) {
                DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
                return;
            }
            unique_ptr_WrapOptions::op_assign(
                result,
                &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
                    &mut rt::scoped(WrapOptions {
                        mode: wrap_mode::kDeep,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: SerializationOptions::getMaxDepth(maybeSerializationOptions.op_arrow(), kMaxInt),
                            additionalParameters: Global_Object::new_Object(isolate, additionalParameters),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::Success(ret);
            return;
        }
        if {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), *SerializationOptions_SerializationEnum_Json.p());
            String16::op_eq(&raw const serializationModeStr, t_2.live())
        } {
            unique_ptr_WrapOptions::op_assign(
                result,
                &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
                    &mut rt::scoped(WrapOptions {
                        mode: wrap_mode::kJson,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global_Object::new(),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::Success(ret);
            return;
        }
        if {
            rt::temp!(t_3, String16);
            String16::ctor_i8_ptr(t_3.p(), *SerializationOptions_SerializationEnum_IdOnly.p());
            String16::op_eq(&raw const serializationModeStr, t_3.live())
        } {
            unique_ptr_WrapOptions::op_assign(
                result,
                &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
                    &mut rt::scoped(WrapOptions {
                        mode: wrap_mode::kIdOnly,
                        serializationOptions: WrapSerializationOptions {
                            maxDepth: kMaxInt,
                            additionalParameters: Global_Object::new(),
                        },
                    })
                    .0,
                ))
                .0,
            );
            DispatchResponse::Success(ret);
            return;
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                t_4.p(),
                c"Unknown serializationOptions.serialization value ".as_ptr(),
                {
                    String16::utf8(t_5.p(), &raw const serializationModeStr);
                    t_5.live()
                },
            );
            DispatchResponse::InvalidParams(ret, t_4.live());
        }
        return;
    }
    if optional_bool::value_or_bool_const(&raw const returnByValue, &mut false) {
        unique_ptr_WrapOptions::op_assign(
            result,
            &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
                &mut rt::scoped(WrapOptions {
                    mode: wrap_mode::kJson,
                    serializationOptions: WrapSerializationOptions {
                        maxDepth: kMaxInt,
                        additionalParameters: Global_Object::new(),
                    },
                })
                .0,
            ))
            .0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    if optional_bool::value_or_bool_const(&raw const generatePreview, &mut false) {
        unique_ptr_WrapOptions::op_assign(
            result,
            &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
                &mut rt::scoped(WrapOptions {
                    mode: wrap_mode::kPreview,
                    serializationOptions: WrapSerializationOptions {
                        maxDepth: kMaxInt,
                        additionalParameters: Global_Object::new(),
                    },
                })
                .0,
            ))
            .0,
        );
        DispatchResponse::Success(ret);
        return;
    }
    unique_ptr_WrapOptions::op_assign(
        result,
        &mut rt::scoped(make_unique_WrapOptions_WrapOptions_0(
            &mut rt::scoped(WrapOptions {
                mode: wrap_mode::kIdOnly,
                serializationOptions: WrapSerializationOptions {
                    maxDepth: kMaxInt,
                    additionalParameters: Global_Object::new(),
                },
            })
            .0,
        ))
        .0,
    );
    DispatchResponse::Success(ret);
}

pub unsafe fn getWrapOptions(
    ret: *mut DispatchResponse,
    returnByValue: optional_bool,
    generatePreview: optional_bool,
    isolate: *mut Isolate,
    result: *mut unique_ptr_WrapOptions,
) {
    getWrapOptions_unique_ptr_SerializationOptions(
        ret,
        returnByValue,
        generatePreview,
        unique_ptr_SerializationOptions::new_0a7a(std::ptr::null_mut::<rt::c_void>()),
        isolate,
        result,
    );
}

impl V8RuntimeAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        FrontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
        mut debuggerBarrier: shared_ptr_V8DebuggerBarrier,
    ) {
        let _debuggerBarrier = rt::guard(&raw mut debuggerBarrier);
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8RuntimeAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(FrontendChannel);
        (*this).m_inspector = V8InspectorSessionImpl::inspector(session);
        (*this).m_debuggerBarrier =
            shared_ptr_V8DebuggerBarrier::__Cr_new_shared_ptr_V8DebuggerBarrier_ref_5f4a4(debuggerBarrier);
        (*this).m_enabled = false;
        (*this).m_compiledScripts = unordered_map_String16_ce82::new();
        (*this).m_activeBindings = unordered_map_String16_unordered_set_i32::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8RuntimeAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_String16_unordered_set_i32::dtor(&raw mut (*this).m_activeBindings);
        unordered_map_String16_ce82::dtor(&raw mut (*this).m_compiledScripts);
        shared_ptr_V8DebuggerBarrier::dtor(&raw mut (*this).m_debuggerBarrier);
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        expression: *const String16,
        objectGroup: *mut optional_String16,
        includeCommandLineAPI: optional_bool,
        silent: optional_bool,
        executionContextId: optional_i32,
        returnByValue: optional_bool,
        generatePreview: optional_bool,
        userGesture: optional_bool,
        maybeAwaitPromise: optional_bool,
        throwOnSideEffect: optional_bool,
        mut timeout: optional_f64,
        disableBreaks: optional_bool,
        maybeReplMode: optional_bool,
        allowUnsafeEvalBlockedByCSP: optional_bool,
        uniqueContextId: *mut optional_String16,
        mut serializationOptions: unique_ptr_SerializationOptions,
        mut callback: unique_ptr_EvaluateCallback,
    ) {
        let _serializationOptions = rt::guard(&raw mut serializationOptions);
        let _callback = rt::guard(&raw mut callback);
        let mut contextId: i32 = 0;
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, optional_String16);
            ensureContext(
                &raw mut response,
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                executionContextId,
                {
                    optional_String16::ctor(t_1.p(), uniqueContextId);
                    t_1.live()
                },
                &raw mut contextId,
            );
        }
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_2 = callback.op_arrow();
            EvaluateCallbackImpl::sendFailure(this_2 as *mut EvaluateCallbackImpl, &raw const response);
            return;
        }
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, (*this).m_session, contextId);
        let _scope = rt::guard(scope);
        {
            rt::temp!(t_3, DispatchResponse);
            InjectedScript_Scope::initialize(t_3.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_3.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_4 = callback.op_arrow();
            EvaluateCallbackImpl::sendFailure(this_4 as *mut EvaluateCallbackImpl, &raw const response);
            return;
        }
        if optional_bool::value_or_bool_const(&raw const silent, &mut false) {
            InjectedScript_Scope::ignoreExceptionsAndMuteConsole(scope as *mut InjectedScript_Scope);
        }
        if optional_bool::value_or_bool_const(&raw const userGesture, &mut false) {
            InjectedScript_Scope::pretendUserGesture(scope as *mut InjectedScript_Scope);
        }
        if optional_bool::value_or_bool_const(&raw const includeCommandLineAPI, &mut false) {
            InjectedScript_Scope::installCommandLineAPI(scope as *mut InjectedScript_Scope);
            if TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)) {
                {
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, DispatchResponse);
                    let this_5 = callback.op_arrow();
                    EvaluateCallbackImpl::sendFailure(this_5 as *mut EvaluateCallbackImpl, {
                        DispatchResponse::ServerError(t_6.p(), {
                            string::ctor_0(
                                t_7.p(),
                                c"Failed to install command line API".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_7.live()
                        });
                        t_6.live()
                    });
                }
                return;
            }
        }
        let replMode = optional_bool::value_or_bool_const(&raw const maybeReplMode, &mut false);
        if optional_bool::value_or_bool_const(&raw const allowUnsafeEvalBlockedByCSP, &mut true) {
            // Temporarily enable allow evals for inspector.
            InjectedScript_Scope::allowCodeGenerationFromStrings(scope as *mut InjectedScript_Scope);
        }
        let mut maybeResultValue = MaybeLocal_Value::new();
        {
            let mut evaluateScope = rt::room!(V8InspectorImpl_EvaluateScope);
            V8InspectorImpl_EvaluateScope::ctor(&raw mut evaluateScope, scope as *const InjectedScript_Scope);
            let _evaluateScope = rt::guard(&raw mut evaluateScope);
            if timeout.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t_8, DispatchResponse);
                    V8InspectorImpl_EvaluateScope::setTimeout(
                        t_8.p(),
                        &raw mut evaluateScope,
                        *optional_f64::__Cr_value_e1b60(&raw mut timeout) / 1000.0,
                    );
                    DispatchResponse::op_assign(&raw mut response, t_8.live())
                };
                if !DispatchResponse::IsSuccess(&raw const response) {
                    let this_9 = callback.op_arrow();
                    EvaluateCallbackImpl::sendFailure(this_9 as *mut EvaluateCallbackImpl, &raw const response);
                    return;
                }
            }
            let mut microtasksScope = rt::room!(MicrotasksScope);
            MicrotasksScope::ctor(
                &raw mut microtasksScope,
                InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
                if optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false) {
                    MicrotasksScope::kDoNotRunMicrotasks
                } else {
                    MicrotasksScope::kRunMicrotasks
                },
            );
            let _microtasksScope = rt::guard(&raw mut microtasksScope);
            let mut mode: EvaluateGlobalMode = evaluate_global_mode::kDefault;
            if optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false) {
                mode = evaluate_global_mode::kDisableBreaksAndThrowOnSideEffect;
            } else if optional_bool::value_or_bool_const(&raw const disableBreaks, &mut false) {
                mode = evaluate_global_mode::kDisableBreaks;
            }
            let source = toV8String(V8InspectorImpl::isolate((*this).m_inspector), expression);
            maybeResultValue = EvaluateGlobal(V8InspectorImpl::isolate((*this).m_inspector), source, mode, replMode);
        }
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t_10, DispatchResponse);
            InjectedScript_Scope::initialize(t_10.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_10.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_11 = callback.op_arrow();
            EvaluateCallbackImpl::sendFailure(this_11 as *mut EvaluateCallbackImpl, &raw const response);
            return;
        }
        let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        {
            rt::temp!(t_12, DispatchResponse);
            getWrapOptions_unique_ptr_SerializationOptions(
                t_12.p(),
                returnByValue,
                generatePreview,
                unique_ptr_SerializationOptions::new(&raw mut serializationOptions),
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrapOptions,
            );
            DispatchResponse::op_assign(&raw mut response, t_12.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_13 = callback.op_arrow();
            EvaluateCallbackImpl::sendFailure(this_13 as *mut EvaluateCallbackImpl, &raw const response);
            return;
        }
        // REPL mode always returns a promise that must be awaited.
        let await_: bool = replMode || optional_bool::value_or_bool_const(&raw const maybeAwaitPromise, &mut false);
        if await_
            && optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false)
            && !TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope))
        {
            // Keep reporting an internal error for an empty result without a caught
            // exception (e.g. when the evaluation timed out).
            if maybeResultValue.IsEmpty() {
                {
                    rt::temp!(t_15, DispatchResponse);
                    let this_14 = callback.op_arrow();
                    EvaluateCallbackImpl::sendFailure(this_14 as *mut EvaluateCallbackImpl, {
                        DispatchResponse::InternalError(t_15.p());
                        t_15.live()
                    });
                }
                return;
            }
            maybeResultValue =
                unwrapPromiseForSideEffectFreeEvaluate(scope as *mut InjectedScript_Scope, maybeResultValue, replMode);
            {
                rt::temp!(t_16, String16);
                wrapEvaluateResultAsync_EvaluateCallback(
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    maybeResultValue,
                    InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                    {
                        optional_String16::value_or_i8_array_ref(
                            t_16.p(),
                            objectGroup,
                            rt::EMPTY.as_ptr() as *const [i8; 1],
                        );
                        t_16.live()
                    },
                    wrapOptions.op_deref_WrapOptions_ptr_0(),
                    true,
                    callback.get(),
                )
            };
            return;
        }
        if !await_ || TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)) {
            {
                rt::temp!(t_17, String16);
                wrapEvaluateResultAsync_EvaluateCallback(
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    maybeResultValue,
                    InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                    {
                        optional_String16::value_or_i8_array_ref(
                            t_17.p(),
                            objectGroup,
                            rt::EMPTY.as_ptr() as *const [i8; 1],
                        );
                        t_17.live()
                    },
                    wrapOptions.op_deref_WrapOptions_ptr_0(),
                    optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false),
                    callback.get(),
                )
            };
            return;
        }
        {
            rt::temp!(t_18, String16);
            InjectedScript::addPromiseCallback(
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                (*this).m_session,
                maybeResultValue,
                {
                    optional_String16::value_or_i8_array_ref(
                        t_18.p(),
                        objectGroup,
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    );
                    t_18.live()
                },
                unique_ptr_WrapOptions::new(&raw mut wrapOptions),
                replMode,
                EvaluateCallbackWrapper_EvaluateCallback::wrap(unique_ptr_EvaluateCallback::new(&raw mut callback)),
            );
        }
    }

    pub unsafe fn awaitPromise(
        this: *mut Self,
        promiseObjectId: *const String16,
        returnByValue: optional_bool,
        generatePreview: optional_bool,
        mut callback: unique_ptr_AwaitPromiseCallback,
    ) {
        let _callback = rt::guard(&raw mut callback);
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, promiseObjectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_1 = callback.op_arrow();
            AwaitPromiseCallbackImpl::sendFailure(this_1 as *mut AwaitPromiseCallbackImpl, &raw const response);
            return;
        }
        if !Value::IsPromise(Local_Value::op_arrow(&InjectedScript_ObjectScope::object(scope))) {
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, DispatchResponse);
                let this_2 = callback.op_arrow();
                AwaitPromiseCallbackImpl::sendFailure(this_2 as *mut AwaitPromiseCallbackImpl, {
                    DispatchResponse::ServerError(t_3.p(), {
                        string::ctor_0(
                            t_4.p(),
                            c"Could not find promise with given id".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_4.live()
                    });
                    t_3.live()
                });
            }
            return;
        }
        let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        {
            rt::temp!(t_5, DispatchResponse);
            getWrapOptions(
                t_5.p(),
                returnByValue,
                generatePreview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrapOptions,
            );
            DispatchResponse::op_assign(&raw mut response, t_5.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_6 = callback.op_arrow();
            AwaitPromiseCallbackImpl::sendFailure(this_6 as *mut AwaitPromiseCallbackImpl, &raw const response);
            return;
        }
        InjectedScript::addPromiseCallback(
            InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
            (*this).m_session,
            MaybeLocal_Value::new_Value(InjectedScript_ObjectScope::object(scope)),
            InjectedScript_ObjectScope::objectGroupName(scope),
            unique_ptr_WrapOptions::new(&raw mut wrapOptions),
            false,
            EvaluateCallbackWrapper_AwaitPromiseCallback::wrap(unique_ptr_AwaitPromiseCallback::new(&raw mut callback)),
        );
    }

    pub unsafe fn callFunctionOn(
        this: *mut Self,
        expression: *const String16,
        objectId: *mut optional_String16,
        mut optionalArguments: unique_ptr_vector_unique_ptr_CallArgument,
        silent: optional_bool,
        returnByValue: optional_bool,
        generatePreview: optional_bool,
        userGesture: optional_bool,
        awaitPromise: optional_bool,
        executionContextId: optional_i32,
        objectGroup: *mut optional_String16,
        throwOnSideEffect: optional_bool,
        uniqueContextId: *mut optional_String16,
        mut serializationOptions: unique_ptr_SerializationOptions,
        mut callback: unique_ptr_CallFunctionOnCallback,
    ) {
        let _optionalArguments = rt::guard(&raw mut optionalArguments);
        let _serializationOptions = rt::guard(&raw mut serializationOptions);
        let _callback = rt::guard(&raw mut callback);
        let justCount: i32 =
            (if __optional_storage_base_String16::has_value(&raw const (*objectId).base.base.base.base.base) {
                1i32
            } else {
                0i32
            })
            .wrapping_add(if executionContextId.base.base.base.base.base.__Cr_has_value_const_aec2f() { 1 } else { 0 })
            .wrapping_add(
                if __optional_storage_base_String16::has_value(&raw const (*uniqueContextId).base.base.base.base.base) {
                    1
                } else {
                    0
                },
            );
        if justCount > 1 {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, DispatchResponse);
                let this_1 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_1 as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::InvalidParams(t_2.p(), {
                        string::ctor_0(
                            t_3.p(),
                            c"ObjectId, executionContextId and uniqueContextId must mutually exclude each other"
                                .as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        if justCount < 1 {
            {
                rt::temp!(t_6, string);
                rt::temp!(t_5, DispatchResponse);
                let this_4 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_4 as *mut CallFunctionOnCallbackImpl, {
                    DispatchResponse::InvalidParams(t_5.p(), {
                        string::ctor_0(
                            t_6.p(),
                            c"Either objectId or executionContextId or uniqueContextId must be specified".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_6.live()
                    });
                    t_5.live()
                });
            }
            return;
        }
        if __optional_storage_base_String16::has_value(&raw const (*objectId).base.base.base.base.base) {
            rt::large!(scope, InjectedScript_ObjectScope);
            InjectedScript_ObjectScope::ctor(scope, (*this).m_session, optional_String16::value(objectId));
            let _scope = rt::guard(scope);
            let mut response = rt::room!(DispatchResponse);
            InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
            let _response = rt::guard(&raw mut response);
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_7 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_7 as *mut CallFunctionOnCallbackImpl, &raw const response);
                return;
            }
            let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
            let _wrapOptions = rt::guard(&raw mut wrapOptions);
            {
                rt::temp!(t_8, DispatchResponse);
                getWrapOptions_unique_ptr_SerializationOptions(
                    t_8.p(),
                    returnByValue,
                    generatePreview,
                    unique_ptr_SerializationOptions::new(&raw mut serializationOptions),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    &raw mut wrapOptions,
                );
                DispatchResponse::op_assign(&raw mut response, t_8.live())
            };
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_9 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(this_9 as *mut CallFunctionOnCallbackImpl, &raw const response);
                return;
            }
            {
                rt::temp!(t_10, String16);
                innerCallFunctionOn(
                    (*this).m_session,
                    scope as *mut InjectedScript_Scope,
                    InjectedScript_ObjectScope::object(scope),
                    expression,
                    unique_ptr_vector_unique_ptr_CallArgument::new(&raw mut optionalArguments),
                    optional_bool::value_or_bool_const(&raw const silent, &mut false),
                    unique_ptr_WrapOptions::new(&raw mut wrapOptions),
                    optional_bool::value_or_bool_const(&raw const userGesture, &mut false),
                    optional_bool::value_or_bool_const(&raw const awaitPromise, &mut false),
                    {
                        optional_String16::value_or_String16_ref(
                            t_10.p(),
                            objectGroup,
                            InjectedScript_ObjectScope::objectGroupName(scope),
                        );
                        t_10.live()
                    },
                    optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false),
                    unique_ptr_CallFunctionOnCallback::new(&raw mut callback),
                );
            }
        } else {
            let mut contextId: i32 = 0;
            let mut response = rt::room!(DispatchResponse);
            {
                rt::temp!(t_11, optional_String16);
                ensureContext(
                    &raw mut response,
                    (*this).m_inspector,
                    V8InspectorSessionImpl::contextGroupId((*this).m_session),
                    executionContextId,
                    {
                        optional_String16::ctor(t_11.p(), uniqueContextId);
                        t_11.live()
                    },
                    &raw mut contextId,
                );
            }
            let _response_2 = rt::guard(&raw mut response);
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_12 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(
                    this_12 as *mut CallFunctionOnCallbackImpl,
                    &raw const response,
                );
                return;
            }
            rt::large!(scope, InjectedScript_ContextScope);
            InjectedScript_ContextScope::ctor(scope, (*this).m_session, contextId);
            let _scope_2 = rt::guard(scope);
            {
                rt::temp!(t_13, DispatchResponse);
                InjectedScript_Scope::initialize(t_13.p(), scope as *mut InjectedScript_Scope);
                DispatchResponse::op_assign(&raw mut response, t_13.live())
            };
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_14 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(
                    this_14 as *mut CallFunctionOnCallbackImpl,
                    &raw const response,
                );
                return;
            }
            let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
            let _wrapOptions_2 = rt::guard(&raw mut wrapOptions);
            {
                rt::temp!(t_15, DispatchResponse);
                getWrapOptions_unique_ptr_SerializationOptions(
                    t_15.p(),
                    returnByValue,
                    generatePreview,
                    unique_ptr_SerializationOptions::new(&raw mut serializationOptions),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    &raw mut wrapOptions,
                );
                DispatchResponse::op_assign(&raw mut response, t_15.live())
            };
            if !DispatchResponse::IsSuccess(&raw const response) {
                let this_16 = callback.op_arrow();
                CallFunctionOnCallbackImpl::sendFailure(
                    this_16 as *mut CallFunctionOnCallbackImpl,
                    &raw const response,
                );
                return;
            }
            {
                rt::temp!(t_17, String16);
                innerCallFunctionOn(
                    (*this).m_session,
                    scope as *mut InjectedScript_Scope,
                    Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&InjectedScript_Scope::context(
                        scope as *const InjectedScript_Scope,
                    )))),
                    expression,
                    unique_ptr_vector_unique_ptr_CallArgument::new(&raw mut optionalArguments),
                    optional_bool::value_or_bool_const(&raw const silent, &mut false),
                    unique_ptr_WrapOptions::new(&raw mut wrapOptions),
                    optional_bool::value_or_bool_const(&raw const userGesture, &mut false),
                    optional_bool::value_or_bool_const(&raw const awaitPromise, &mut false),
                    {
                        optional_String16::value_or_i8_array_ref(
                            t_17.p(),
                            objectGroup,
                            rt::EMPTY.as_ptr() as *const [i8; 1],
                        );
                        t_17.live()
                    },
                    optional_bool::value_or_bool_const(&raw const throwOnSideEffect, &mut false),
                    unique_ptr_CallFunctionOnCallback::new(&raw mut callback),
                );
            }
        }
    }

    pub unsafe fn getProperties(
        ret: *mut DispatchResponse,
        this: *mut Self,
        objectId: *const String16,
        ownProperties: optional_bool,
        accessorPropertiesOnly: optional_bool,
        generatePreview: optional_bool,
        nonIndexedPropertiesOnly: optional_bool,
        result: *mut unique_ptr_37ce,
        internalProperties: *mut unique_ptr_f3a3,
        privateProperties: *mut unique_ptr_51e9,
        exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, objectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        InjectedScript_Scope::ignoreExceptionsAndMuteConsole(scope as *mut InjectedScript_Scope);
        let mut microtasks_scope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(
            &raw mut microtasks_scope,
            InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
            MicrotasksScope::kRunMicrotasks,
        );
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        if !Value::IsObject(Local_Value::op_arrow(&InjectedScript_ObjectScope::object(scope))) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Value with given id is not an object".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let object: Local_Object = InjectedScript_ObjectScope::object(scope).As_Object();
        let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        {
            rt::temp!(t_2, DispatchResponse);
            getWrapOptions(
                t_2.p(),
                optional_bool::new_bool_0(false),
                generatePreview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrapOptions,
            );
            DispatchResponse::op_assign(&raw mut response, t_2.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        {
            let mut t_4: bool = false;
            let mut t_5: bool = false;
            let mut t_6: bool = false;
            rt::temp!(t_3, DispatchResponse);
            InjectedScript::getProperties(
                t_3.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                object,
                InjectedScript_ObjectScope::objectGroupName(scope),
                optional_bool::value_or_bool_const(&raw const ownProperties, &raw mut t_4),
                optional_bool::value_or_bool_const(&raw const accessorPropertiesOnly, &raw mut t_5),
                optional_bool::value_or_bool_const(&raw const nonIndexedPropertiesOnly, &raw mut t_6),
                wrapOptions.op_deref_WrapOptions_ptr_0(),
                result,
                exceptionDetails,
            );
            DispatchResponse::op_assign(&raw mut response, t_3.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if (*exceptionDetails).to_bool() {
            DispatchResponse::Success(ret);
            return;
        }
        let mut internalPropertiesProtocolArray = unique_ptr_f3a3::new_ff5c();
        let _internalPropertiesProtocolArray = rt::guard(&raw mut internalPropertiesProtocolArray);
        let mut privatePropertiesProtocolArray = unique_ptr_51e9::new_8338();
        let _privatePropertiesProtocolArray = rt::guard(&raw mut privatePropertiesProtocolArray);
        {
            let mut t_8: bool = false;
            rt::temp!(t_7, DispatchResponse);
            InjectedScript::getInternalAndPrivateProperties(
                t_7.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                Local_Value::new_Object(object),
                InjectedScript_ObjectScope::objectGroupName(scope),
                optional_bool::value_or_bool_const(&raw const accessorPropertiesOnly, &raw mut t_8),
                &raw mut internalPropertiesProtocolArray,
                &raw mut privatePropertiesProtocolArray,
            );
            DispatchResponse::op_assign(&raw mut response, t_7.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if !vector_db6f::empty(internalPropertiesProtocolArray.op_arrow()) {
            unique_ptr_f3a3::op_assign(internalProperties, &raw mut internalPropertiesProtocolArray);
        }
        if !vector_0004::empty(privatePropertiesProtocolArray.op_arrow()) {
            unique_ptr_51e9::op_assign(privateProperties, &raw mut privatePropertiesProtocolArray);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn releaseObject(ret: *mut DispatchResponse, this: *mut Self, objectId: *const String16) {
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, objectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        InjectedScript::releaseObject(
            InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
            objectId,
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn releaseObjectGroup(ret: *mut DispatchResponse, this: *mut Self, objectGroup: *const String16) {
        V8InspectorSessionImpl::releaseObjectGroup_String16_ref((*this).m_session, objectGroup);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn runIfWaitingForDebugger(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_debuggerBarrier.to_bool() {
            shared_ptr_V8DebuggerBarrier::reset(&raw mut (*this).m_debuggerBarrier);
            DispatchResponse::Success(ret);
            return;
        }
        // TODO(chromium:1352175): the below is provisional until client-side changes
        // land. The call should come through the barrier only once client properly
        // communicates whether the session is waiting for debugger.
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).runIfWaitingForDebugger)(
            this_1,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setCustomObjectFormatterEnabled(ret: *mut DispatchResponse, this: *mut Self, enabled: bool) {
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), customObjectFormatterEnabled.p() as *const i8);
                    t_1.live()
                },
                enabled,
            );
        }
        if !(*this).m_enabled {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        V8InspectorSessionImpl::setCustomObjectFormatterEnabled((*this).m_session, enabled);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn setMaxCallStackSizeToCapture(ret: *mut DispatchResponse, this: *mut Self, size: i32) {
        if size < 0 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"maxCallStackSizeToCapture should be non-negative".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        if !(*this).m_enabled {
            {
                rt::temp!(t_2, string);
                string::ctor_0(t_2.p(), c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), maxCallStackSizeToCapture.p() as *const i8);
                    t_3.live()
                },
                size,
            );
        }
        V8Debugger::setMaxCallStackSizeToCapture(V8InspectorImpl::debugger((*this).m_inspector), this, size);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn discardConsoleEntries(ret: *mut DispatchResponse, this: *mut Self) {
        let storage = V8InspectorImpl::ensureConsoleMessageStorage(
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        V8ConsoleMessageStorage::clear(storage);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn compileScript(
        ret: *mut DispatchResponse,
        this: *mut Self,
        expression: *const String16,
        sourceURL: *const String16,
        persistScript: bool,
        executionContextId: optional_i32,
        scriptId: *mut optional_String16,
        exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        if !(*this).m_enabled {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut contextId: i32 = 0;
        let mut response = rt::room!(DispatchResponse);
        ensureContext(
            &raw mut response,
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            executionContextId,
            &mut rt::scoped(optional_String16::new()).0,
            &raw mut contextId,
        );
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, (*this).m_session, contextId);
        let _scope = rt::guard(scope);
        {
            rt::temp!(t_2, DispatchResponse);
            InjectedScript_Scope::initialize(t_2.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_2.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if !persistScript {
            V8Debugger::muteScriptParsedEvents(V8InspectorImpl::debugger((*this).m_inspector));
        }
        let mut script = v8_Local_Script_c65f6::new();
        let isOk = v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
            &V8InspectorImpl::compileScript(
                (*this).m_inspector,
                InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
                expression,
                sourceURL,
            ),
            &raw mut script,
        );
        if !persistScript {
            V8Debugger::unmuteScriptParsedEvents(V8InspectorImpl::debugger((*this).m_inspector));
        }
        if !isOk {
            if TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)) {
                {
                    rt::temp!(t_4, String16);
                    rt::temp!(t_3, DispatchResponse);
                    InjectedScript::createExceptionDetails(
                        t_3.p(),
                        InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                        InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                        {
                            String16::ctor(t_4.p());
                            t_4.live()
                        },
                        exceptionDetails,
                    );
                    DispatchResponse::op_assign(&raw mut response, t_3.live())
                };
                if !DispatchResponse::IsSuccess(&raw const response) {
                    DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
                    return;
                }
                DispatchResponse::Success(ret);
                return;
            } else {
                {
                    rt::temp!(t_5, string);
                    string::ctor_0(t_5.p(), c"Script compilation failed".as_ptr(), rt::zeroed!(allocator_i8));
                    DispatchResponse::ServerError(ret, t_5.live());
                }
                return;
            }
        }
        if !persistScript {
            DispatchResponse::Success(ret);
            return;
        }
        let mut scriptValueId = rt::room!(String16);
        String16::fromInteger(
            &raw mut scriptValueId,
            UnboundScript::ScriptId(Local_UnboundScript::op_arrow(&Script::GetUnboundScript(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
            ))),
        );
        let _scriptValueId = rt::guard(&raw mut scriptValueId);
        let mut global = unique_ptr_Global_Script::new_default_delete_Global_Script_0_Global_Script_ptr(rt::new_at(
            rt::operator_new(size_of::<v8_Global_Script_b5d96>()) as *mut v8_Global_Script_b5d96,
            v8_Global_Script_b5d96::new_Script(V8InspectorImpl::isolate((*this).m_inspector), script),
        ));
        let _global = rt::guard(&raw mut global);
        unique_ptr_Global_Script::op_assign(
            unordered_map_String16_ce82::op_index(&raw mut (*this).m_compiledScripts, &raw const scriptValueId),
            &raw mut global,
        );
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_0b2b8(scriptId, &raw mut scriptValueId);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn runScript(
        this: *mut Self,
        scriptId: *const String16,
        executionContextId: optional_i32,
        objectGroup: *mut optional_String16,
        silent: optional_bool,
        includeCommandLineAPI: optional_bool,
        returnByValue: optional_bool,
        generatePreview: optional_bool,
        awaitPromise: optional_bool,
        mut callback: unique_ptr_RunScriptCallback,
    ) {
        let _callback = rt::guard(&raw mut callback);
        if !(*this).m_enabled {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, DispatchResponse);
                let this_1 = callback.op_arrow();
                RunScriptCallbackImpl::sendFailure(this_1 as *mut RunScriptCallbackImpl, {
                    DispatchResponse::ServerError(t_2.p(), {
                        string::ctor_0(t_3.p(), c"Runtime agent is not enabled".as_ptr(), rt::zeroed!(allocator_i8));
                        t_3.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        let it = unordered_map_String16_ce82::find(&raw mut (*this).m_compiledScripts, scriptId);
        if op_eq___hash_map_iterator_1028_ref(it, unordered_map_String16_ce82::end(&raw mut (*this).m_compiledScripts))
        {
            {
                rt::temp!(t_6, string);
                rt::temp!(t_5, DispatchResponse);
                let this_4 = callback.op_arrow();
                RunScriptCallbackImpl::sendFailure(this_4 as *mut RunScriptCallbackImpl, {
                    DispatchResponse::ServerError(t_5.p(), {
                        string::ctor_0(t_6.p(), c"No script with given id".as_ptr(), rt::zeroed!(allocator_i8));
                        t_6.live()
                    });
                    t_5.live()
                });
            }
            return;
        }
        let mut contextId: i32 = 0;
        let mut response = rt::room!(DispatchResponse);
        ensureContext(
            &raw mut response,
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            executionContextId,
            &mut rt::scoped(optional_String16::new()).0,
            &raw mut contextId,
        );
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_7 = callback.op_arrow();
            RunScriptCallbackImpl::sendFailure(this_7 as *mut RunScriptCallbackImpl, &raw const response);
            return;
        }
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, (*this).m_session, contextId);
        let _scope = rt::guard(scope);
        {
            rt::temp!(t_8, DispatchResponse);
            InjectedScript_Scope::initialize(t_8.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_8.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_9 = callback.op_arrow();
            RunScriptCallbackImpl::sendFailure(this_9 as *mut RunScriptCallbackImpl, &raw const response);
            return;
        }
        if optional_bool::value_or_bool_const(&raw const silent, &mut false) {
            InjectedScript_Scope::ignoreExceptionsAndMuteConsole(scope as *mut InjectedScript_Scope);
        }
        let mut scriptWrapper = unique_ptr_Global_Script::new(&raw mut (*it.op_arrow()).second);
        let _scriptWrapper = rt::guard(&raw mut scriptWrapper);
        unordered_map_String16_ce82::erase(&raw mut (*this).m_compiledScripts, it);
        let script = v8_PersistentBase_Script_834a7::Get(
            scriptWrapper.op_arrow() as *const v8_PersistentBase_Script_834a7,
            V8InspectorImpl::isolate((*this).m_inspector),
        );
        if script.base.base.IsEmpty() {
            {
                rt::temp!(t_12, string);
                rt::temp!(t_11, DispatchResponse);
                let this_10 = callback.op_arrow();
                RunScriptCallbackImpl::sendFailure(this_10 as *mut RunScriptCallbackImpl, {
                    DispatchResponse::ServerError(t_11.p(), {
                        string::ctor_0(t_12.p(), c"Script execution failed".as_ptr(), rt::zeroed!(allocator_i8));
                        t_12.live()
                    });
                    t_11.live()
                });
            }
            return;
        }
        if optional_bool::value_or_bool_const(&raw const includeCommandLineAPI, &mut false) {
            InjectedScript_Scope::installCommandLineAPI(scope as *mut InjectedScript_Scope);
        }
        let mut maybeResultValue = MaybeLocal_Value::new();
        {
            let mut microtasksScope = rt::room!(MicrotasksScope);
            MicrotasksScope::ctor(
                &raw mut microtasksScope,
                InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
                MicrotasksScope::kRunMicrotasks,
            );
            let _microtasksScope = rt::guard(&raw mut microtasksScope);
            maybeResultValue = Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
            );
        }
        // Re-initialize after running client's code, as it could have destroyed
        // context or session.
        {
            rt::temp!(t_13, DispatchResponse);
            InjectedScript_Scope::initialize(t_13.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_13.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_14 = callback.op_arrow();
            RunScriptCallbackImpl::sendFailure(this_14 as *mut RunScriptCallbackImpl, &raw const response);
            return;
        }
        let mut wrapOptions = unique_ptr_WrapOptions::new_default_delete_WrapOptions_0();
        let _wrapOptions = rt::guard(&raw mut wrapOptions);
        {
            rt::temp!(t_15, DispatchResponse);
            getWrapOptions(
                t_15.p(),
                returnByValue,
                generatePreview,
                V8InspectorImpl::isolate((*this).m_inspector),
                &raw mut wrapOptions,
            );
            DispatchResponse::op_assign(&raw mut response, t_15.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            let this_16 = callback.op_arrow();
            RunScriptCallbackImpl::sendFailure(this_16 as *mut RunScriptCallbackImpl, &raw const response);
            return;
        }
        if !optional_bool::value_or_bool_const(&raw const awaitPromise, &mut false)
            || TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope))
        {
            {
                rt::temp!(t_17, String16);
                wrapEvaluateResultAsync_RunScriptCallback(
                    InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                    maybeResultValue,
                    InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope),
                    {
                        optional_String16::value_or_i8_array_ref(
                            t_17.p(),
                            objectGroup,
                            rt::EMPTY.as_ptr() as *const [i8; 1],
                        );
                        t_17.live()
                    },
                    wrapOptions.op_deref_WrapOptions_ptr_0(),
                    false,
                    callback.get(),
                )
            };
            return;
        }
        {
            rt::temp!(t_18, String16);
            InjectedScript::addPromiseCallback(
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                (*this).m_session,
                MaybeLocal_Value::new_Value(MaybeLocal_Value::ToLocalChecked(&raw mut maybeResultValue)),
                {
                    optional_String16::value_or_i8_array_ref(
                        t_18.p(),
                        objectGroup,
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    );
                    t_18.live()
                },
                unique_ptr_WrapOptions::new(&raw mut wrapOptions),
                false,
                EvaluateCallbackWrapper_RunScriptCallback::wrap(unique_ptr_RunScriptCallback::new(&raw mut callback)),
            );
        }
    }

    pub unsafe fn queryObjects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        prototypeObjectId: *const String16,
        objectGroup: *mut optional_String16,
        objects: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, prototypeObjectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        if !Value::IsObject(Local_Value::op_arrow(&InjectedScript_ObjectScope::object(scope))) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Prototype should be instance of Object".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let resultArray = V8Debugger::queryObjects(
            V8InspectorImpl::debugger((*this).m_inspector),
            InjectedScript_Scope::context(scope as *const InjectedScript_Scope),
            InjectedScript_ObjectScope::object(scope).As_Object(),
        );
        {
            rt::temp!(t_2, String16);
            rt::temp!(t_4, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            InjectedScript::wrapObject(
                ret,
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                Local_Value::new_Array(resultArray),
                {
                    optional_String16::value_or_String16_ref(
                        t_2.p(),
                        objectGroup,
                        InjectedScript_ObjectScope::objectGroupName(scope),
                    );
                    t_2.live()
                },
                {
                    WrapOptions::ctor(t_3.p(), {
                        *t_4.p() = WrapOptions {
                            mode: wrap_mode::kIdOnly,
                            serializationOptions: WrapSerializationOptions {
                                maxDepth: kMaxInt,
                                additionalParameters: Global_Object::new(),
                            },
                        };
                        t_4.live()
                    });
                    t_3.live()
                },
                objects,
            );
        }
    }

    pub unsafe fn globalLexicalScopeNames(
        ret: *mut DispatchResponse,
        this: *mut Self,
        executionContextId: optional_i32,
        outNames: *mut unique_ptr_vector_String16,
    ) {
        let mut contextId: i32 = 0;
        let mut response = rt::room!(DispatchResponse);
        ensureContext(
            &raw mut response,
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            executionContextId,
            &mut rt::scoped(optional_String16::new()).0,
            &raw mut contextId,
        );
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, (*this).m_session, contextId);
        let _scope = rt::guard(scope);
        {
            rt::temp!(t_1, DispatchResponse);
            InjectedScript_Scope::initialize(t_1.p(), scope as *mut InjectedScript_Scope);
            DispatchResponse::op_assign(&raw mut response, t_1.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let mut names = vector_Global_String_::new();
        let _names = rt::guard(&raw mut names);
        GlobalLexicalScopeNames(InjectedScript_Scope::context(scope as *const InjectedScript_Scope), &raw mut names);
        unique_ptr_vector_String16::op_assign(outNames, &mut rt::scoped(make_unique_vector_String16_0()).0);
        let mut i: usize = 0;
        while i < vector_Global_String_::size(&raw const names) {
            {
                rt::temp!(t_2, String16);
                vector_String16::emplace_back_String16((*outNames).op_arrow(), {
                    toProtocolString(
                        t_2.p(),
                        V8InspectorImpl::isolate((*this).m_inspector),
                        PersistentBase_String_::Get(
                            vector_Global_String_::op_index(&raw mut names, i) as *const PersistentBase_String_,
                            V8InspectorImpl::isolate((*this).m_inspector),
                        ),
                    );
                    t_2.live()
                })
            };
            i = i.wrapping_add(1);
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getIsolateId(ret: *mut DispatchResponse, this: *mut Self, outIsolateId: *mut String16) {
        if V8InspectorSessionImpl::clientTrustLevel((*this).m_session) as i32 != V8Inspector::kFullyTrusted as i32 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"Runtime.getIsolateId is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        rt::large!(buf, [i8; 40]);
        rt::snprintf(
            buf as *mut i8,
            size_of::<[i8; 40]>(),
            c"%lx".as_ptr(),
            rt::va!(V8InspectorImpl::isolateId((*this).m_inspector)),
        );
        {
            rt::temp!(t_2, String16);
            String16::ctor_i8_ptr(t_2.p(), buf as *const i8);
            String16::v8_inspector_op_assign_String16_ref_3cee2(outIsolateId, t_2.live())
        };
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getHeapUsage(
        ret: *mut DispatchResponse,
        this: *mut Self,
        out_usedSize: *mut f64,
        out_totalSize: *mut f64,
        out_embedderHeapUsedSize: *mut f64,
        out_backingStorageSize: *mut f64,
    ) {
        if V8InspectorSessionImpl::clientTrustLevel((*this).m_session) as i32 != V8Inspector::kFullyTrusted as i32 {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"Runtime.getHeapUsage is not allowed for untrusted clients".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let mut stats = rt::room!(HeapStatistics);
        HeapStatistics::ctor(&raw mut stats);
        Isolate::GetHeapStatistics(V8InspectorImpl::isolate((*this).m_inspector), &raw mut stats);
        *out_usedSize = HeapStatistics::used_heap_size(&raw mut stats) as f64;
        *out_totalSize = HeapStatistics::total_heap_size(&raw mut stats) as f64;
        *out_backingStorageSize = HeapStatistics::external_memory(&raw mut stats) as f64;
        let cppHeap = Isolate::GetCppHeap(V8InspectorImpl::isolate((*this).m_inspector));
        let mut cppStats = rt::room!(crate::include::cppgc::heap_statistics::HeapStatistics);
        CppHeap::CollectStatistics(
            &raw mut cppStats,
            cppHeap,
            crate::include::cppgc::heap_statistics::HeapStatistics::kBrief,
        );
        let _cppStats = rt::guard(&raw mut cppStats);
        *out_embedderHeapUsedSize = cppStats.used_size_bytes as f64;
        DispatchResponse::Success(ret);
    }

    pub unsafe fn terminateExecution(this: *mut Self, mut callback: unique_ptr_TerminateExecutionCallback) {
        let _callback = rt::guard(&raw mut callback);
        if V8InspectorSessionImpl::clientTrustLevel((*this).m_session) as i32 != V8Inspector::kFullyTrusted as i32 {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, DispatchResponse);
                let this_1 = callback.op_arrow();
                TerminateExecutionCallbackImpl::sendFailure(this_1 as *mut TerminateExecutionCallbackImpl, {
                    DispatchResponse::ServerError(t_2.p(), {
                        string::ctor_0(
                            t_3.p(),
                            c"Runtime.terminateExecution is not allowed for untrusted clients".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    });
                    t_2.live()
                });
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let this_4 = V8InspectorImpl::client((*this).m_inspector);
        let defaultContext: Local_Context = ((**(this_4 as *const *const V8InspectorClient_vtable))
            .ensureDefaultContextInGroup)(
            this_4, V8InspectorSessionImpl::contextGroupId((*this).m_session)
        );
        V8Debugger::terminateExecution(
            V8InspectorImpl::debugger((*this).m_inspector),
            defaultContext,
            unique_ptr_TerminateExecutionCallback::new(&raw mut callback),
        );
    }
}

pub unsafe fn getOrCreateDictionary(dict: *mut DictionaryValue, key: *const String16) -> *mut DictionaryValue {
    let bindings = DictionaryValue::getObject(dict, key);
    if !bindings.is_null() {
        return bindings;
    }
    DictionaryValue::setObject(dict, key, DictionaryValue::create());
    DictionaryValue::getObject(dict, key)
}

impl V8RuntimeAgentImpl {
    pub unsafe fn addBinding_String16_ref(
        ret: *mut DispatchResponse,
        this: *mut Self,
        name: *const String16,
        mut executionContextId: optional_i32,
        executionContextName: *mut optional_String16,
    ) {
        if executionContextId.base.base.base.base.base.__Cr_has_value_const_aec2f()
            && __optional_storage_base_String16::has_value(&raw const (*executionContextName).base.base.base.base.base)
        {
            {
                rt::temp!(t_1, string);
                string::ctor_0(
                    t_1.p(),
                    c"executionContextName is mutually exclusive with executionContextId".as_ptr(),
                    rt::zeroed!(allocator_i8),
                );
                DispatchResponse::InvalidParams(ret, t_1.live());
            }
            return;
        }
        if executionContextId.base.base.base.base.base.__Cr_has_value_const_aec2f() {
            let contextId = *optional_i32::value(&raw mut executionContextId);
            let mut context = V8InspectorImpl::getContext_i32(
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                contextId,
            );
            let _context = rt::guard(&raw mut context);
            if !context.to_bool() {
                {
                    rt::temp!(t_2, string);
                    string::ctor_0(
                        t_2.p(),
                        c"Cannot find execution context with given executionContextId".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    DispatchResponse::InvalidParams(ret, t_2.live());
                }
                return;
            }
            Self::addBinding(this, context.get(), name);
            DispatchResponse::Success(ret);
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
        if __optional_storage_base_String16::has_value(&raw const (*executionContextName).base.base.base.base.base) {
            let contextBindings: *mut DictionaryValue = {
                rt::temp!(t_3, String16);
                getOrCreateDictionary((*this).m_state, {
                    String16::ctor_i8_ptr(t_3.p(), contextBindings_.p() as *const i8);
                    t_3.live()
                })
            };
            let bindings = getOrCreateDictionary(contextBindings, optional_String16::value(executionContextName));
            DictionaryValue::setBoolean(bindings, name, true);
        } else {
            let globalBindings: *mut DictionaryValue = {
                rt::temp!(t_4, String16);
                getOrCreateDictionary((*this).m_state, {
                    String16::ctor_i8_ptr(t_4.p(), globalBindings_.p() as *const i8);
                    t_4.live()
                })
            };
            DictionaryValue::setBoolean(globalBindings, name, true);
        }
        {
            rt::large_temp!(t_5, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext(
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                {
                    __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_6d285(
                        t_5.p(),
                        V8RuntimeAgentImpl_addBinding_Lambda { name, executionContextName, this_: this },
                    );
                    t_5.live()
                },
            );
        }
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl_addBinding_Lambda {
    pub name: *const String16,
    pub executionContextName: *mut optional_String16,
    pub this_: *mut V8RuntimeAgentImpl,
}

impl V8RuntimeAgentImpl_addBinding_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        if {
            rt::temp!(t_1, String16);
            __optional_storage_base_String16::has_value(
                &raw const (*(*this).executionContextName).base.base.base.base.base,
            ) && String16::op_ne(optional_String16::value((*this).executionContextName), {
                InspectedContext::humanReadableName(t_1.p(), context);
                t_1.live()
            })
        } {
            return;
        }
        V8RuntimeAgentImpl::addBinding((*this).this_, context, (*this).name);
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn bindingCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) != 1
            || !Value::IsString(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_49(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid arguments: should be exactly one string.".as_ptr() as *const [i8; 49],
            );
            return;
        }
        let inspector = GetInspector(isolate) as *mut V8InspectorImpl;
        let mut contextId = InspectedContext::contextId_Local_Context(Isolate::GetCurrentContext(isolate));
        let contextGroupId = V8InspectorImpl::contextGroupId(inspector, contextId);
        let mut name = rt::room!(String16);
        toProtocolString(&raw mut name, isolate, FunctionCallbackInfo_Value::DataV2(info).As_Value().As_String_());
        let _name = rt::guard(&raw mut name);
        let mut payload = rt::room!(String16);
        toProtocolString(&raw mut payload, isolate, FunctionCallbackInfo_Value::op_index(info, 0).As_String_());
        let _payload = rt::guard(&raw mut payload);
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_be8f3(
                t_1.p(),
                V8RuntimeAgentImpl_bindingCallback_Lambda {
                    name: &raw mut name,
                    payload: &raw mut payload,
                    contextId: &raw mut contextId,
                },
            );
            V8InspectorImpl::forEachSession(inspector, contextGroupId, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl_bindingCallback_Lambda {
    pub name: *mut String16,
    pub payload: *mut String16,
    pub contextId: *mut i32,
}

impl V8RuntimeAgentImpl_bindingCallback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8RuntimeAgentImpl::bindingCalled(
            V8InspectorSessionImpl::runtimeAgent(session),
            (*this).name,
            (*this).payload,
            *(*this).contextId,
        );
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn addBinding(this: *mut Self, context: *mut InspectedContext, name: *const String16) {
        let contextId = InspectedContext::contextId(context);
        let it = unordered_map_String16_unordered_set_i32::find(&raw mut (*this).m_activeBindings, name);
        if !op_eq___hash_map_iterator_9450_ref(
            it,
            unordered_map_String16_unordered_set_i32::end(&raw mut (*this).m_activeBindings),
        ) && unordered_set_i32::count(&raw const (*it.op_arrow()).second, &raw const contextId) != 0
        {
            return;
        }
        let _handles = rt::scoped(HandleScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
        let localContext = InspectedContext::context(context);
        let global = Context::Global(Local_Context::op_arrow(&raw const localContext));
        let v8Name = toV8String(V8InspectorImpl::isolate((*this).m_inspector), name);
        let mut functionValue = Local_Value::new();
        let mut microtasks = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasks, localContext, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks = rt::guard(&raw mut microtasks);
        if MaybeLocal_Function::ToLocal_Value(
            &Function::New(
                localContext,
                Some(Self::bindingCallback),
                Local_Data::new_String_(v8Name),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ),
            &raw mut functionValue,
        ) {
            let success = Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&raw const global),
                localContext,
                Local_Value::new_String_(v8Name),
                functionValue,
            );
            // The context might have been destroyed during the Set() call due to
            // re-entrant JS.
            if !rt::scoped(V8InspectorImpl::getContext_i32(
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                contextId,
            ))
            .0
            .to_bool()
            {
                return;
            }
            unordered_set_i32::__Cr_insert_i32_ref_e32f5(
                unordered_map_String16_unordered_set_i32::op_index(&raw mut (*this).m_activeBindings, name),
                &raw const contextId,
            );
        }
    }

    pub unsafe fn removeBinding(ret: *mut DispatchResponse, this: *mut Self, name: *const String16) {
        let contextBindings: *mut DictionaryValue = {
            rt::temp!(t_1, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_1.p(), contextBindings_.p() as *const i8);
                t_1.live()
            })
        };
        if !contextBindings.is_null() {
            let mut i: usize = 0;
            while i < DictionaryValue::size(contextBindings) {
                let bindings_for_context: *mut DictionaryValue = {
                    rt::temp!(t_2, pair_String16_Value_ptr);
                    DictionaryValue::at(t_2.p(), contextBindings, i);
                    DictionaryValue::cast((*t_2.live()).second)
                };
                DictionaryValue::remove(bindings_for_context, name);
                i = i.wrapping_add(1);
            }
        }
        let globalBindings: *mut DictionaryValue = {
            rt::temp!(t_3, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_3.p(), globalBindings_.p() as *const i8);
                t_3.live()
            })
        };
        if !globalBindings.is_null() {
            DictionaryValue::remove(globalBindings, name);
        }
        unordered_map_String16_unordered_set_i32::erase(&raw mut (*this).m_activeBindings, name);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getExceptionDetails(
        ret: *mut DispatchResponse,
        this: *mut Self,
        errorObjectId: *const String16,
        out_exceptionDetails: *mut unique_ptr_ExceptionDetails,
    ) {
        rt::large!(scope, InjectedScript_ObjectScope);
        InjectedScript_ObjectScope::ctor(scope, (*this).m_session, errorObjectId);
        let _scope = rt::guard(scope);
        let mut response = rt::room!(DispatchResponse);
        InjectedScript_Scope::initialize(&raw mut response, scope as *mut InjectedScript_Scope);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let error = InjectedScript_ObjectScope::object(scope);
        if !Value::IsNativeError(Local_Value::op_arrow(&raw const error)) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"errorObjectId is not a JS error object".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let message = CreateMessageFromException(V8InspectorImpl::isolate((*this).m_inspector), error);
        {
            rt::temp!(t_2, DispatchResponse);
            InjectedScript::createExceptionDetails_Local_Message(
                t_2.p(),
                InjectedScript_Scope::injectedScript(scope as *const InjectedScript_Scope),
                message,
                error,
                InjectedScript_ObjectScope::objectGroupName(scope),
                out_exceptionDetails,
            );
            DispatchResponse::op_assign(&raw mut response, t_2.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        rt::check!((*out_exceptionDetails).to_bool(), V8_Fatal, c"*out_exceptionDetails");
        // When an exception object is present, `createExceptionDetails` assumes
        // the exception is uncaught and will overwrite the text field to "Uncaught".
        // Lets use the normal message text instead.
        {
            rt::temp!(t_3, String16);
            ExceptionDetails::setText((*out_exceptionDetails).op_arrow(), {
                toProtocolString(
                    t_3.p(),
                    V8InspectorImpl::isolate((*this).m_inspector),
                    Message::Get(Local_Message::op_arrow(&raw const message)),
                );
                t_3.live()
            });
        }
        // Check if the exception has any metadata on the inspector and also attach
        // it.
        let mut data = V8InspectorImpl::getAssociatedExceptionDataForProtocol((*this).m_inspector, error);
        let _data = rt::guard(&raw mut data);
        if data.to_bool() {
            ExceptionDetails::setExceptionMetaData(
                (*out_exceptionDetails).op_arrow(),
                unique_ptr_DictionaryValue::new(&raw mut data),
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn bindingCalled(
        this: *mut Self,
        name: *const String16,
        payload: *const String16,
        executionContextId: i32,
    ) {
        if unordered_map_String16_unordered_set_i32::count(&raw const (*this).m_activeBindings, name) == 0 {
            return;
        }
        Frontend::bindingCalled(&raw mut (*this).m_frontend, name, payload, executionContextId);
        Frontend::flush(&raw mut (*this).m_frontend);
    }

    pub unsafe fn addBindings(this: *mut Self, context: *mut InspectedContext) {
        let contextGroupId = InspectedContext::contextGroupId(context);
        let contextId = InspectedContext::contextId(context);
        let mut contextName = rt::room!(String16);
        InspectedContext::humanReadableName(&raw mut contextName, context);
        let _contextName = rt::guard(&raw mut contextName);
        if !(*this).m_enabled {
            return;
        }
        let globalBindings: *mut DictionaryValue = {
            rt::temp!(t_1, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_1.p(), globalBindings_.p() as *const i8);
                t_1.live()
            })
        };
        if !globalBindings.is_null() {
            let mut i: usize = 0;
            while i < DictionaryValue::size(globalBindings) {
                {
                    rt::temp!(t_2, pair_String16_Value_ptr);
                    DictionaryValue::at(t_2.p(), globalBindings, i);
                    Self::addBinding(this, context, &raw const (*t_2.live()).first);
                }
                if !rt::scoped(V8InspectorImpl::getContext_i32((*this).m_inspector, contextGroupId, contextId))
                    .0
                    .to_bool()
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
        let contextBindings: *mut DictionaryValue = {
            rt::temp!(t_3, String16);
            DictionaryValue::getObject((*this).m_state, {
                String16::ctor_i8_ptr(t_3.p(), contextBindings_.p() as *const i8);
                t_3.live()
            })
        };
        if !contextBindings.is_null() {
            let bindings = DictionaryValue::getObject(contextBindings, &raw const contextName);
            if !bindings.is_null() {
                let mut i: usize = 0;
                while i < DictionaryValue::size(bindings) {
                    {
                        rt::temp!(t_4, pair_String16_Value_ptr);
                        DictionaryValue::at(t_4.p(), bindings, i);
                        Self::addBinding(this, context, &raw const (*t_4.live()).first);
                    }
                    if !rt::scoped(V8InspectorImpl::getContext_i32((*this).m_inspector, contextGroupId, contextId))
                        .0
                        .to_bool()
                    {
                        return;
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), runtimeEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            return;
        }
        Frontend::executionContextsCleared(&raw mut (*this).m_frontend);
        {
            rt::temp!(t_2, DispatchResponse);
            Self::enable(t_2.p(), this);
            t_2.live()
        };
        if {
            rt::temp!(t_3, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), customObjectFormatterEnabled.p() as *const i8);
                    t_3.live()
                },
                false,
            )
        } {
            V8InspectorSessionImpl::setCustomObjectFormatterEnabled((*this).m_session, true);
        }
        let mut size: i32 = 0;
        if {
            rt::temp!(t_4, String16);
            DictionaryValue::getInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), maxCallStackSizeToCapture.p() as *const i8);
                    t_4.live()
                },
                &raw mut size,
            )
        } {
            V8Debugger::setMaxCallStackSizeToCapture(V8InspectorImpl::debugger((*this).m_inspector), this, size);
        }
        {
            rt::large_temp!(t_5, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext(
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
                {
                    __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_abd10(
                        t_5.p(),
                        V8RuntimeAgentImpl_restore_Lambda { this_: this },
                    );
                    t_5.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl_restore_Lambda {
    pub this_: *mut V8RuntimeAgentImpl,
}

impl V8RuntimeAgentImpl_restore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        V8RuntimeAgentImpl::addBindings((*this).this_, context);
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            DispatchResponse::Success(ret);
            return;
        }
        let this_1 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_1 as *const *const V8InspectorClient_vtable)).beginEnsureAllContextsInGroup)(
            this_1,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        (*this).m_enabled = true;
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), runtimeEnabled.p() as *const i8);
                    t_2.live()
                },
                true,
            );
        }
        V8Debugger::setMaxCallStackSizeToCapture(
            V8InspectorImpl::debugger((*this).m_inspector),
            this,
            V8StackTraceImpl::kDefaultMaxCallStackSizeToCapture,
        );
        V8InspectorSessionImpl::reportAllContexts((*this).m_session, this);
        let storage = V8InspectorImpl::ensureConsoleMessageStorage(
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = deque_unique_ptr_V8ConsoleMessage::size(V8ConsoleMessageStorage::messages(storage));
        let storageId = V8ConsoleMessageStorage::id(storage);
        for i in 0..size {
            let inspectorStorage = V8InspectorImpl::consoleMessageStorage(
                (*this).m_inspector,
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
            if inspectorStorage.is_null() || V8ConsoleMessageStorage::id(inspectorStorage) != storageId {
                break;
            }
            if i >= deque_unique_ptr_V8ConsoleMessage::size(V8ConsoleMessageStorage::messages(storage)) {
                break;
            }
            rt::large!(message, V8ConsoleMessage);
            V8ConsoleMessage::ctor(
                message,
                (*deque_unique_ptr_V8ConsoleMessage::op_index_const(V8ConsoleMessageStorage::messages(storage), i))
                    .op_deref_V8ConsoleMessage_ptr_0(),
            );
            let _message = rt::guard(message);
            if !Self::reportMessage(this, message, false) {
                break;
            }
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::Success(ret);
            return;
        }
        (*this).m_enabled = false;
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), runtimeEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_2, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::ctor_i8_ptr(t_2.p(), contextBindings_.p() as *const i8);
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::remove((*this).m_state, {
                String16::ctor_i8_ptr(t_3.p(), globalBindings_.p() as *const i8);
                t_3.live()
            });
        }
        V8Debugger::setMaxCallStackSizeToCapture(V8InspectorImpl::debugger((*this).m_inspector), this, -1);
        V8InspectorSessionImpl::setCustomObjectFormatterEnabled((*this).m_session, false);
        Self::reset(this);
        let this_4 = V8InspectorImpl::client((*this).m_inspector);
        ((**(this_4 as *const *const V8InspectorClient_vtable)).endEnsureAllContextsInGroup)(
            this_4,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        if !V8InspectorSessionImpl::debuggerAgent((*this).m_session).is_null()
            && !V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debuggerAgent((*this).m_session))
        {
            {
                rt::temp!(t_5, DispatchResponse);
                let this_6 = V8InspectorSessionImpl::debuggerAgent((*this).m_session);
                V8DebuggerAgentImpl::setAsyncCallStackDepth(t_5.p(), this_6, 0);
                t_5.live()
            };
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn reset(this: *mut Self) {
        unordered_map_String16_ce82::clear(&raw mut (*this).m_compiledScripts);
        if (*this).m_enabled {
            let mut sessionId = V8InspectorSessionImpl::sessionId((*this).m_session);
            {
                rt::large_temp!(t_1, __Cr_function_fn_0f91b);
                V8InspectorImpl::forEachContext(
                    (*this).m_inspector,
                    V8InspectorSessionImpl::contextGroupId((*this).m_session),
                    {
                        __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_f8c66(
                            t_1.p(),
                            V8RuntimeAgentImpl_reset_Lambda { sessionId: &raw mut sessionId },
                        );
                        t_1.live()
                    },
                );
            }
            Frontend::executionContextsCleared(&raw mut (*this).m_frontend);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl_reset_Lambda {
    pub sessionId: *mut i32,
}

impl V8RuntimeAgentImpl_reset_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        InspectedContext::setReported(context, *(*this).sessionId, false);
    }
}

impl V8RuntimeAgentImpl {
    pub unsafe fn reportExecutionContextCreated(this: *mut Self, context: *mut InspectedContext) {
        if !(*this).m_enabled {
            return;
        }
        InspectedContext::setReported(context, V8InspectorSessionImpl::sessionId((*this).m_session), true);
        let mut description: unique_ptr_ExecutionContextDescription = {
            rt::temp!(t_4, ExecutionContextDescription_ExecutionContextDescriptionBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            let mut t_5 = rt::room!(V8DebuggerId);
            rt::temp!(t_3, String16);
            *t_4.p() = ExecutionContextDescription::create();
            ExecutionContextDescription_ExecutionContextDescriptionBuilder_30::build(
                ExecutionContextDescription_ExecutionContextDescriptionBuilder_14::setUniqueId(
                    ExecutionContextDescription_ExecutionContextDescriptionBuilder_10::setOrigin(
                        ExecutionContextDescription_ExecutionContextDescriptionBuilder_2::setName(
                            ExecutionContextDescription_ExecutionContextDescriptionBuilder_0::setId(
                                t_4.live(),
                                InspectedContext::contextId(context),
                            ),
                            {
                                InspectedContext::humanReadableName(t_1.p(), context);
                                t_1.live()
                            },
                        ),
                        {
                            InspectedContext::origin(t_2.p(), context);
                            t_2.live()
                        },
                    ),
                    {
                        V8DebuggerId::toString(t_3.p(), {
                            t_5 = InspectedContext::uniqueId(context);
                            &raw const t_5
                        });
                        t_3.live()
                    },
                ),
            )
        };
        let _description = rt::guard(&raw mut description);
        let mut aux = rt::room!(String16);
        InspectedContext::auxData(&raw mut aux, context);
        let _aux = rt::guard(&raw mut aux);
        if !String16::isEmpty(&raw const aux) {
            let mut cbor = vector_u8::new();
            let _cbor = rt::guard(&raw mut cbor);
            ConvertJSONToCBOR_span_const_u16(
                span_const_u16::new_const_u16_ptr(
                    String16::characters16(&raw const aux),
                    String16::length(&raw const aux),
                ),
                &raw mut cbor,
            );
            ExecutionContextDescription::setAuxData(
                description.op_arrow(),
                DictionaryValue::cast_unique_ptr_Value(
                    crate::gen_::src::inspector::protocol::Protocol::Value::parseBinary(
                        vector_u8::data(&raw mut cbor),
                        vector_u8::size(&raw const cbor),
                    ),
                ),
            );
        }
        Frontend::executionContextCreated(
            &raw mut (*this).m_frontend,
            unique_ptr_ExecutionContextDescription::new(&raw mut description),
        );
    }

    pub unsafe fn reportExecutionContextDestroyed(this: *mut Self, context: *mut InspectedContext) {
        if (*this).m_enabled
            && InspectedContext::isReported(context, V8InspectorSessionImpl::sessionId((*this).m_session))
        {
            InspectedContext::setReported(context, V8InspectorSessionImpl::sessionId((*this).m_session), false);
            {
                let mut t_2 = rt::room!(V8DebuggerId);
                rt::temp!(t_1, String16);
                Frontend::executionContextDestroyed(
                    &raw mut (*this).m_frontend,
                    InspectedContext::contextId(context),
                    {
                        V8DebuggerId::toString(t_1.p(), {
                            t_2 = InspectedContext::uniqueId(context);
                            &raw const t_2
                        });
                        t_1.live()
                    },
                );
            }
        }
    }

    pub unsafe fn inspect(
        this: *mut Self,
        mut objectToInspect: __Cr_unique_ptr_RemoteObject_46b3c,
        mut hints: unique_ptr_DictionaryValue,
        executionContextId: i32,
    ) {
        let _objectToInspect = rt::guard(&raw mut objectToInspect);
        let _hints = rt::guard(&raw mut hints);
        if (*this).m_enabled {
            Frontend::inspectRequested(
                &raw mut (*this).m_frontend,
                __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut objectToInspect),
                unique_ptr_DictionaryValue::new(&raw mut hints),
                optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(executionContextId),
            );
        }
    }

    pub unsafe fn messageAdded(this: *mut Self, message: *mut V8ConsoleMessage) {
        if (*this).m_enabled {
            Self::reportMessage(this, message, true);
        }
    }

    pub unsafe fn reportMessage(this: *mut Self, message: *mut V8ConsoleMessage, generatePreview: bool) -> bool {
        V8ConsoleMessage::reportToFrontend_V8InspectorSessionImpl_ptr(
            message,
            &raw mut (*this).m_frontend,
            (*this).m_session,
            generatePreview,
        );
        Frontend::flush(&raw mut (*this).m_frontend);
        V8InspectorImpl::hasConsoleMessageStorage(
            (*this).m_inspector,
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_debuggerBarrier: shared_ptr_V8DebuggerBarrier,
    pub m_enabled: bool,
    pub m_compiledScripts: unordered_map_String16_ce82,
    // Binding name -> executionContextIds mapping.
    pub m_activeBindings: unordered_map_String16_unordered_set_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8RuntimeAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8RuntimeAgentImpl),
    pub delete: unsafe fn(*mut V8RuntimeAgentImpl),
    pub awaitPromise: unsafe fn(*mut V8RuntimeAgentImpl, *const String16, u16, u16, usize),
    pub callFunctionOn: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut optional_String16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
        *mut optional_String16,
        u16,
        *mut optional_String16,
        usize,
        usize,
    ),
    pub compileScript: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        *const String16,
        bool,
        usize,
        *mut optional_String16,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub discardConsoleEntries: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub evaluate: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut optional_String16,
        u16,
        u16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional_f64,
        u16,
        u16,
        u16,
        *mut optional_String16,
        usize,
        usize,
    ),
    pub getIsolateId: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *mut String16),
    pub getHeapUsage: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *mut f64, *mut f64, *mut f64, *mut f64),
    pub getProperties: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        u16,
        u16,
        u16,
        u16,
        *mut unique_ptr_37ce,
        *mut unique_ptr_f3a3,
        *mut unique_ptr_51e9,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub globalLexicalScopeNames:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, usize, *mut unique_ptr_vector_String16),
    pub queryObjects: unsafe fn(
        *mut DispatchResponse,
        *mut V8RuntimeAgentImpl,
        *const String16,
        *mut optional_String16,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub releaseObject: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub releaseObjectGroup: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub runIfWaitingForDebugger: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl),
    pub runScript: unsafe fn(
        *mut V8RuntimeAgentImpl,
        *const String16,
        usize,
        *mut optional_String16,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
    ),
    pub setCustomObjectFormatterEnabled: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, bool),
    pub setMaxCallStackSizeToCapture: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, i32),
    pub terminateExecution: unsafe fn(*mut V8RuntimeAgentImpl, usize),
    pub addBinding:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16, usize, *mut optional_String16),
    pub removeBinding: unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16),
    pub getExceptionDetails:
        unsafe fn(*mut DispatchResponse, *mut V8RuntimeAgentImpl, *const String16, *mut unique_ptr_ExceptionDetails),
}

pub static V8RuntimeAgentImpl_VTABLE: rt::Const<(rt::VTable<V8RuntimeAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8RuntimeAgentImpl_vtable {
            destroy: V8RuntimeAgentImpl::dtor,
            delete: |p0| unsafe {
                V8RuntimeAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            awaitPromise: |p0, p1, p2, p3, p4| unsafe {
                V8RuntimeAgentImpl::awaitPromise(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            callFunctionOn: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14| unsafe {
                V8RuntimeAgentImpl::callFunctionOn(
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
            compileScript: |p0, p1, p2, p3, p4, p5, p6, p7| unsafe {
                V8RuntimeAgentImpl::compileScript(p0, p1, p2, p3, p4, rt::same_bytes(p5), p6, p7)
            },
            disable: V8RuntimeAgentImpl::disable,
            discardConsoleEntries: V8RuntimeAgentImpl::discardConsoleEntries,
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
            getIsolateId: V8RuntimeAgentImpl::getIsolateId,
            getHeapUsage: V8RuntimeAgentImpl::getHeapUsage,
            getProperties: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| unsafe {
                V8RuntimeAgentImpl::getProperties(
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
            globalLexicalScopeNames: |p0, p1, p2, p3| unsafe {
                V8RuntimeAgentImpl::globalLexicalScopeNames(p0, p1, rt::same_bytes(p2), p3)
            },
            queryObjects: V8RuntimeAgentImpl::queryObjects,
            releaseObject: V8RuntimeAgentImpl::releaseObject,
            releaseObjectGroup: V8RuntimeAgentImpl::releaseObjectGroup,
            runIfWaitingForDebugger: V8RuntimeAgentImpl::runIfWaitingForDebugger,
            runScript: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
                V8RuntimeAgentImpl::runScript(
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
            setCustomObjectFormatterEnabled: V8RuntimeAgentImpl::setCustomObjectFormatterEnabled,
            setMaxCallStackSizeToCapture: V8RuntimeAgentImpl::setMaxCallStackSizeToCapture,
            terminateExecution: |p0, p1| unsafe { V8RuntimeAgentImpl::terminateExecution(p0, rt::same_bytes(p1)) },
            addBinding: |p0, p1, p2, p3, p4| unsafe {
                V8RuntimeAgentImpl::addBinding_String16_ref(p0, p1, p2, rt::same_bytes(p3), p4)
            },
            removeBinding: V8RuntimeAgentImpl::removeBinding,
            getExceptionDetails: V8RuntimeAgentImpl::getExceptionDetails,
        },
    },));

impl V8RuntimeAgentImpl {
    #[inline]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).m_enabled }
}
