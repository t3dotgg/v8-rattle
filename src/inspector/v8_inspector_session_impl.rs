// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-inspector-session-impl.cc, src/inspector/v8-inspector-session-impl.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{
    Backend, Dispatcher, Metainfo_commandPrefix, Metainfo_domainName, Metainfo_version,
};
use crate::gen_::src::inspector::protocol::Schema::{
    Domain, Domain_DomainBuilder_0, Domain_DomainBuilder_2, Domain_DomainBuilder_6,
};
use crate::include::cppgc::persistent::BasicPersistent_ManagedChannel_c866;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    StringView, V8ContextInfo, V8EmbedderState, V8Inspector, V8InspectorSession, V8InspectorSession_EvaluateResult,
    V8InspectorSession_Inspectable, V8Inspector_ClientTrustLevel, V8Inspector_ManagedChannel,
    V8Inspector_ManagedChannel_vtable, v8_inspector_session_evaluate_result_result_type,
};
use crate::include::v8_isolate::{Isolate_AllowJavascriptExecutionScope, Isolate_Scope};
use crate::include::v8_local_handle::{
    EscapableHandleScope, Local_Context, Local_Object, Local_Value, MaybeLocal_Array, MaybeLocal_Value,
};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_persistent_handle::Global_Object;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    shared_ptr_InjectedScript, shared_ptr_InspectedContext, shared_ptr_V8DebuggerBarrier,
    shared_ptr_V8InspectorSessionImpl, weak_ptr_V8InspectorSessionImpl,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_c0f8d, source_location};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kMaxInt;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_0f91b, __Cr_function_fn_90cbb};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_unique_ptr_Inspectable_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_Domain_c2cac, __Cr_unique_ptr_RemoteObject_1e809,
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3, unique_ptr_DictionaryValue,
    unique_ptr_Inspectable, unique_ptr_RemoteObjectId, unique_ptr_Serializable, unique_ptr_StringBuffer,
    unique_ptr_V8ConsoleAgentImpl, unique_ptr_V8DebuggerAgentImpl, unique_ptr_V8HeapProfilerAgentImpl,
    unique_ptr_V8ProfilerAgentImpl, unique_ptr_V8RuntimeAgentImpl, unique_ptr_V8SchemaAgentImpl, unique_ptr_Value,
    unique_ptr_vector_unique_ptr_LocationRange,
};
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_unique_ptr_Domain_6497c, __Cr_vector_unique_ptr_Domain_d7375, __Cr_vector_unique_ptr_SearchMatch_93a89,
    __Cr_vector_unique_ptr_SearchMatch_c7530, vector_V8URLBreakpoint, vector_u8, vector_unique_ptr_Inspectable,
};
use crate::src::copies::lib::span::{span_const_u16, span_const_u8};
use crate::src::debug::debug_interface::{EvaluateGlobal, evaluate_global_mode};
use crate::src::inspector::injected_script::{
    InjectedScript, InjectedScript_ContextScope, InjectedScript_Scope, PromiseHandlerTracker,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteObjectId, RemoteObjectIdBase};
use crate::src::inspector::search_util::searchInTextByLinesImpl;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    StringBufferFrom, StringBufferFrom_vector_u8, stringViewStartsWith, toString16, toV8String_StringView_ref,
};
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_debugger::{WrapOptions, WrapSerializationOptions, wrap_mode};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateErrorNotification, CreateErrorResponse, DispatchResponse, Dispatchable, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::json::{
    ConvertCBORToJSON_vector_u8_ptr, ConvertJSONToCBOR, ConvertJSONToCBOR_span_const_u16,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::SpanFrom_vector_u8_void;
use crate::third_party::inspector_protocol::crdtp::status::Status;

pub unsafe fn IsCBORMessage(msg: StringView) -> bool {
    if !StringView::is8Bit(&raw const msg) || StringView::length(&raw const msg) < 3 {
        return false;
    }
    let bytes = StringView::characters8(&raw const msg);
    *bytes.add(0) == 0xd8 && (*bytes.add(1) == 0x5a || (*bytes.add(1) == 0x18 && *bytes.add(2) == 0x5a))
}

pub unsafe fn ConvertToCBOR(state: StringView, cbor: *mut vector_u8) -> Status {
    if StringView::is8Bit(&raw const state) {
        ConvertJSONToCBOR(
            span_const_u8::new_const_u8_ptr(
                StringView::characters8(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    } else {
        ConvertJSONToCBOR_span_const_u16(
            span_const_u16::new_const_u16_ptr(
                StringView::characters16(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    }
}

pub unsafe fn ParseState(state: StringView) -> unique_ptr_DictionaryValue {
    let mut converted = vector_u8::new();
    let _converted = rt::guard(&raw mut converted);
    let mut cbor = span_const_u8::new();
    if IsCBORMessage(state) {
        cbor = span_const_u8::new_const_u8_ptr(
            StringView::characters8(&raw const state),
            StringView::length(&raw const state),
        );
    } else if ConvertToCBOR(state, &raw mut converted).ok() {
        cbor = SpanFrom_vector_u8_void(&raw const converted);
    }
    if !cbor.empty() {
        let mut value = Value::parseBinary(cbor.data(), cbor.size());
        let _value = rt::guard(&raw mut value);
        let mut dictionaryValue = DictionaryValue::cast_unique_ptr_Value(unique_ptr_Value::new(&raw mut value));
        let _dictionaryValue = rt::guard(&raw mut dictionaryValue);
        if dictionaryValue.to_bool() {
            _dictionaryValue.forget();
            return dictionaryValue;
        }
    }
    DictionaryValue::create()
}

impl V8InspectorSession {
    // static
    pub unsafe fn canDispatchMethod(method: StringView) -> bool {
        stringViewStartsWith(&raw const method, Metainfo_commandPrefix.p() as *const i8)
            || stringViewStartsWith(
                &raw const method,
                crate::gen_::src::inspector::protocol::Debugger::Metainfo_commandPrefix.p() as *const i8,
            )
            || stringViewStartsWith(
                &raw const method,
                crate::gen_::src::inspector::protocol::Profiler::Metainfo_commandPrefix.p() as *const i8,
            )
            || stringViewStartsWith(
                &raw const method,
                crate::gen_::src::inspector::protocol::HeapProfiler::Metainfo_commandPrefix.p() as *const i8,
            )
            || stringViewStartsWith(
                &raw const method,
                crate::gen_::src::inspector::protocol::Console::Metainfo_commandPrefix.p() as *const i8,
            )
            || stringViewStartsWith(
                &raw const method,
                crate::gen_::src::inspector::protocol::Schema::Metainfo_commandPrefix.p() as *const i8,
            )
    }
}

impl V8ContextInfo {
    // static
    pub unsafe fn executionContextId(context: Local_Context) -> i32 {
        InspectedContext::contextId_Local_Context(context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn create(
        inspector: *mut V8InspectorImpl,
        contextGroupId: i32,
        sessionId: i32,
        channel: *mut V8Inspector_ManagedChannel,
        state: StringView,
        clientTrustLevel: V8Inspector_ClientTrustLevel,
        mut debuggerBarrier: shared_ptr_V8DebuggerBarrier,
        embedderState: *mut V8EmbedderState,
    ) -> *mut Self {
        let _debuggerBarrier = rt::guard(&raw mut debuggerBarrier);
        {
            rt::temp!(t_2, V8EmbedderState);
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(
                p_1,
                inspector,
                contextGroupId,
                sessionId,
                channel,
                state,
                clientTrustLevel,
                shared_ptr_V8DebuggerBarrier::__Cr_new_shared_ptr_V8DebuggerBarrier_ref_41c47(&raw mut debuggerBarrier),
                {
                    *t_2.p() = V8EmbedderState::new_V8EmbedderState_ref(embedderState);
                    t_2.live()
                },
            );
            p_1
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        contextGroupId: i32,
        sessionId: i32,
        channel: *mut V8Inspector_ManagedChannel,
        savedState: StringView,
        clientTrustLevel: V8Inspector_ClientTrustLevel,
        mut debuggerBarrier: shared_ptr_V8DebuggerBarrier,
        embedderState: *mut V8EmbedderState,
    ) {
        let _debuggerBarrier = rt::guard(&raw mut debuggerBarrier);
        *(this as *mut V8InspectorSession) = V8InspectorSession::new();
        (*this).base_FrontendChannel = FrontendChannel::new();
        (*this).base_V8InspectorSession.vptr = &raw const V8InspectorSessionImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_FrontendChannel.vptr = &raw const V8InspectorSessionImpl_VTABLE.0.1.slots as *const rt::Table;
        (*this).m_contextGroupId = contextGroupId;
        (*this).m_sessionId = sessionId;
        (*this).m_inspector = inspector;
        BasicPersistent_ManagedChannel_c866::ctor(
            &raw mut (*this).m_channel,
            channel,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0f8d.p() }),
        );
        (*this).m_customObjectFormatterEnabled = false;
        UberDispatcher::ctor(&raw mut (*this).m_dispatcher, &raw mut (*this).base_FrontendChannel);
        (*this).m_state = ParseState(savedState);
        (*this).m_runtimeAgent = unique_ptr_V8RuntimeAgentImpl::new_7be6(std::ptr::null_mut::<rt::c_void>());
        (*this).m_debuggerAgent = unique_ptr_V8DebuggerAgentImpl::new_385f(std::ptr::null_mut::<rt::c_void>());
        (*this).m_heapProfilerAgent = unique_ptr_V8HeapProfilerAgentImpl::new_b607(std::ptr::null_mut::<rt::c_void>());
        (*this).m_profilerAgent = unique_ptr_V8ProfilerAgentImpl::new_5e9a(std::ptr::null_mut::<rt::c_void>());
        (*this).m_consoleAgent = unique_ptr_V8ConsoleAgentImpl::new_19cb(std::ptr::null_mut::<rt::c_void>());
        (*this).m_schemaAgent = unique_ptr_V8SchemaAgentImpl::new_6718(std::ptr::null_mut::<rt::c_void>());
        (*this).m_inspectedObjects = vector_unique_ptr_Inspectable::new();
        (*this).use_binary_protocol_ = false;
        (*this).m_clientTrustLevel = clientTrustLevel;
        (*this).m_weakThis = weak_ptr_V8InspectorSessionImpl::new();
        {
            rt::temp!(t_1, String16);
            DictionaryValue::getBoolean(
                (*this).m_state.op_arrow(),
                {
                    String16::ctor_i8_ptr(t_1.p(), c"use_binary_protocol".as_ptr());
                    t_1.live()
                },
                &raw mut (*this).use_binary_protocol_,
            )
        };
        {
            rt::temp!(t_3, String16);
            let p_2 = rt::operator_new(size_of::<V8RuntimeAgentImpl>()) as *mut V8RuntimeAgentImpl;
            String16::ctor_i8_ptr(t_3.p(), Metainfo_domainName.p() as *const i8);
            V8RuntimeAgentImpl::ctor(
                p_2,
                this,
                &raw mut (*this).base_FrontendChannel,
                Self::agentState(this, t_3.live()),
                shared_ptr_V8DebuggerBarrier::__Cr_new_shared_ptr_V8DebuggerBarrier_ref_41c47(&raw mut debuggerBarrier),
            );
            unique_ptr_V8RuntimeAgentImpl::reset(&raw mut (*this).m_runtimeAgent, p_2);
        }
        Dispatcher::wire(&raw mut (*this).m_dispatcher, (*this).m_runtimeAgent.get() as *mut Backend);
        {
            rt::temp!(t_5, String16);
            rt::temp!(t_6, vector_V8URLBreakpoint);
            let p_4 = rt::operator_new(size_of::<V8DebuggerAgentImpl>()) as *mut V8DebuggerAgentImpl;
            String16::ctor_i8_ptr(
                t_5.p(),
                crate::gen_::src::inspector::protocol::Debugger::Metainfo_domainName.p() as *const i8,
            );
            V8DebuggerAgentImpl::ctor(
                p_4,
                this,
                &raw mut (*this).base_FrontendChannel,
                Self::agentState(this, t_5.live()),
                {
                    *t_6.p() = vector_V8URLBreakpoint::new_vector_V8URLBreakpoint_ref(
                        &raw mut (*embedderState).urlBreakpoints,
                    );
                    t_6.live()
                },
            );
            unique_ptr_V8DebuggerAgentImpl::reset(&raw mut (*this).m_debuggerAgent, p_4);
        }
        crate::gen_::src::inspector::protocol::Debugger::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_debuggerAgent.get() as *mut crate::gen_::src::inspector::protocol::Debugger::Backend,
        );
        {
            rt::temp!(t_8, String16);
            let p_7 = rt::operator_new(size_of::<V8ConsoleAgentImpl>()) as *mut V8ConsoleAgentImpl;
            String16::ctor_i8_ptr(
                t_8.p(),
                crate::gen_::src::inspector::protocol::Console::Metainfo_domainName.p() as *const i8,
            );
            V8ConsoleAgentImpl::ctor(
                p_7,
                this,
                &raw mut (*this).base_FrontendChannel,
                Self::agentState(this, t_8.live()),
            );
            unique_ptr_V8ConsoleAgentImpl::reset(&raw mut (*this).m_consoleAgent, p_7);
        }
        crate::gen_::src::inspector::protocol::Console::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_consoleAgent.get() as *mut crate::gen_::src::inspector::protocol::Console::Backend,
        );
        if (*this).m_clientTrustLevel as i32 == V8Inspector::kFullyTrusted as i32 {
            {
                rt::temp!(t_10, String16);
                let p_9 = rt::operator_new(size_of::<V8ProfilerAgentImpl>()) as *mut V8ProfilerAgentImpl;
                String16::ctor_i8_ptr(
                    t_10.p(),
                    crate::gen_::src::inspector::protocol::Profiler::Metainfo_domainName.p() as *const i8,
                );
                V8ProfilerAgentImpl::ctor(
                    p_9,
                    this,
                    &raw mut (*this).base_FrontendChannel,
                    Self::agentState(this, t_10.live()),
                );
                unique_ptr_V8ProfilerAgentImpl::reset(&raw mut (*this).m_profilerAgent, p_9);
            }
            crate::gen_::src::inspector::protocol::Profiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_profilerAgent.get() as *mut crate::gen_::src::inspector::protocol::Profiler::Backend,
            );
            {
                rt::temp!(t_12, String16);
                let p_11 = rt::operator_new(size_of::<V8HeapProfilerAgentImpl>()) as *mut V8HeapProfilerAgentImpl;
                String16::ctor_i8_ptr(
                    t_12.p(),
                    crate::gen_::src::inspector::protocol::HeapProfiler::Metainfo_domainName.p() as *const i8,
                );
                V8HeapProfilerAgentImpl::ctor(
                    p_11,
                    this,
                    &raw mut (*this).base_FrontendChannel,
                    Self::agentState(this, t_12.live()),
                );
                unique_ptr_V8HeapProfilerAgentImpl::reset(&raw mut (*this).m_heapProfilerAgent, p_11);
            }
            crate::gen_::src::inspector::protocol::HeapProfiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_heapProfilerAgent.get() as *mut crate::gen_::src::inspector::protocol::HeapProfiler::Backend,
            );
            {
                rt::temp!(t_14, String16);
                let p_13 = rt::operator_new(size_of::<V8SchemaAgentImpl>()) as *mut V8SchemaAgentImpl;
                String16::ctor_i8_ptr(
                    t_14.p(),
                    crate::gen_::src::inspector::protocol::Schema::Metainfo_domainName.p() as *const i8,
                );
                V8SchemaAgentImpl::ctor(
                    p_13,
                    this,
                    &raw mut (*this).base_FrontendChannel,
                    Self::agentState(this, t_14.live()),
                );
                unique_ptr_V8SchemaAgentImpl::reset(&raw mut (*this).m_schemaAgent, p_13);
            }
            crate::gen_::src::inspector::protocol::Schema::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_schemaAgent.get() as *mut crate::gen_::src::inspector::protocol::Schema::Backend,
            );
        }
    }

    pub unsafe fn restore(this: *mut Self, savedState: StringView) {
        if StringView::length(&raw const savedState) != 0 {
            V8RuntimeAgentImpl::restore((*this).m_runtimeAgent.op_arrow());
            V8DebuggerAgentImpl::restore((*this).m_debuggerAgent.op_arrow());
            if (*this).m_heapProfilerAgent.to_bool() {
                V8HeapProfilerAgentImpl::restore((*this).m_heapProfilerAgent.op_arrow());
            }
            if (*this).m_profilerAgent.to_bool() {
                V8ProfilerAgentImpl::restore((*this).m_profilerAgent.op_arrow());
            }
            V8ConsoleAgentImpl::restore((*this).m_consoleAgent.op_arrow());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_V8InspectorSession.vptr = &raw const V8InspectorSessionImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_FrontendChannel.vptr = &raw const V8InspectorSessionImpl_VTABLE.0.1.slots as *const rt::Table;
        {
            let _scope = rt::scoped(Isolate_Scope::new(V8InspectorImpl::isolate((*this).m_inspector)));
            Self::discardInjectedScripts(this);
            {
                rt::temp!(t_1, DispatchResponse);
                let this_2 = (*this).m_consoleAgent.op_arrow();
                V8ConsoleAgentImpl::disable(t_1.p(), this_2);
                t_1.live()
            };
            if (*this).m_profilerAgent.to_bool() {
                {
                    rt::temp!(t_3, DispatchResponse);
                    let this_4 = (*this).m_profilerAgent.op_arrow();
                    V8ProfilerAgentImpl::disable(t_3.p(), this_4);
                    t_3.live()
                };
            }
            if (*this).m_heapProfilerAgent.to_bool() {
                {
                    rt::temp!(t_5, DispatchResponse);
                    let this_6 = (*this).m_heapProfilerAgent.op_arrow();
                    V8HeapProfilerAgentImpl::disable(t_5.p(), this_6);
                    t_5.live()
                };
            }
            {
                rt::temp!(t_7, DispatchResponse);
                let this_8 = (*this).m_debuggerAgent.op_arrow();
                V8DebuggerAgentImpl::disable(t_7.p(), this_8);
                t_7.live()
            };
            {
                rt::temp!(t_9, DispatchResponse);
                let this_10 = (*this).m_runtimeAgent.op_arrow();
                V8RuntimeAgentImpl::disable(t_9.p(), this_10);
                t_9.live()
            };
            V8InspectorImpl::disconnect((*this).m_inspector, this);
        }
        weak_ptr_V8InspectorSessionImpl::dtor(&raw mut (*this).m_weakThis);
        vector_unique_ptr_Inspectable::dtor(&raw mut (*this).m_inspectedObjects);
        unique_ptr_V8SchemaAgentImpl::dtor(&raw mut (*this).m_schemaAgent);
        unique_ptr_V8ConsoleAgentImpl::dtor(&raw mut (*this).m_consoleAgent);
        unique_ptr_V8ProfilerAgentImpl::dtor(&raw mut (*this).m_profilerAgent);
        unique_ptr_V8HeapProfilerAgentImpl::dtor(&raw mut (*this).m_heapProfilerAgent);
        unique_ptr_V8DebuggerAgentImpl::dtor(&raw mut (*this).m_debuggerAgent);
        unique_ptr_V8RuntimeAgentImpl::dtor(&raw mut (*this).m_runtimeAgent);
        unique_ptr_DictionaryValue::dtor(&raw mut (*this).m_state);
        UberDispatcher::dtor(&raw mut (*this).m_dispatcher);
        BasicPersistent_ManagedChannel_c866::dtor(&raw mut (*this).m_channel);
        FrontendChannel::dtor(&raw mut (*this).base_FrontendChannel);
        V8InspectorSession::dtor(this as *mut V8InspectorSession);
    }

    pub unsafe fn agentState(this: *mut Self, name: *const String16) -> *mut DictionaryValue {
        let mut state = DictionaryValue::getObject((*this).m_state.op_arrow(), name);
        if state.is_null() {
            let mut newState = DictionaryValue::create();
            let _newState = rt::guard(&raw mut newState);
            state = newState.get();
            DictionaryValue::setObject(
                (*this).m_state.op_arrow(),
                name,
                unique_ptr_DictionaryValue::new(&raw mut newState),
            );
        }
        state
    }

    pub unsafe fn serializeForFrontend(
        this: *mut Self,
        mut message: unique_ptr_Serializable,
    ) -> unique_ptr_StringBuffer {
        let _message = rt::guard(&raw mut message);
        let mut cbor = rt::room!(vector_u8);
        Serializable::Serialize(&raw mut cbor, message.op_arrow());
        let _cbor = rt::guard(&raw mut cbor);
        if (*this).use_binary_protocol_ {
            return StringBufferFrom_vector_u8(&mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut cbor)).0);
        }
        let mut json = vector_u8::new();
        let _json = rt::guard(&raw mut json);
        rt::check!(
            ConvertCBORToJSON_vector_u8_ptr(SpanFrom_vector_u8_void(&raw const cbor), &raw mut json).ok(),
            V8_Fatal,
            c"ConvertCBORToJSON(SpanFrom(cbor), &json).ok()"
        );
        StringBufferFrom_vector_u8(&mut rt::scoped(vector_u8::new_vector_u8_ref(&raw mut json)).0)
    }

    pub unsafe fn SendProtocolResponse(this: *mut Self, callId: i32, mut message: unique_ptr_Serializable) {
        let _message = rt::guard(&raw mut message);
        let this_1 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
        ((**(this_1 as *const *const V8Inspector_ManagedChannel_vtable)).sendResponse)(
            this_1,
            callId,
            rt::same_bytes(Self::serializeForFrontend(this, unique_ptr_Serializable::new(&raw mut message))),
        );
    }

    pub unsafe fn SendProtocolNotification(this: *mut Self, mut message: unique_ptr_Serializable) {
        let _message = rt::guard(&raw mut message);
        let this_1 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
        ((**(this_1 as *const *const V8Inspector_ManagedChannel_vtable)).sendNotification)(
            this_1,
            rt::same_bytes(Self::serializeForFrontend(this, unique_ptr_Serializable::new(&raw mut message))),
        );
    }

    pub unsafe fn FlushProtocolNotifications(this: *mut Self) {
        let this_1 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
        ((**(this_1 as *const *const V8Inspector_ManagedChannel_vtable)).flushProtocolNotifications)(this_1);
    }

    pub unsafe fn reset(this: *mut Self) {
        V8DebuggerAgentImpl::reset((*this).m_debuggerAgent.op_arrow());
        V8RuntimeAgentImpl::reset((*this).m_runtimeAgent.op_arrow());
        Self::discardInjectedScripts(this);
    }

    pub unsafe fn discardInjectedScripts(this: *mut Self) {
        vector_unique_ptr_Inspectable::clear(&raw mut (*this).m_inspectedObjects);
        let mut sessionId = (*this).m_sessionId;
        {
            rt::large_temp!(t_1, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext((*this).m_inspector, (*this).m_contextGroupId, {
                __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_6b378(
                    t_1.p(),
                    V8InspectorSessionImpl_discardInjectedScripts_Lambda { sessionId: &raw mut sessionId },
                );
                t_1.live()
            });
        }
        PromiseHandlerTracker::makeWeakForSession(
            V8InspectorImpl::promiseHandlerTracker((*this).m_inspector),
            sessionId,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_discardInjectedScripts_Lambda {
    pub sessionId: *mut i32,
}

impl V8InspectorSessionImpl_discardInjectedScripts_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        InspectedContext::discardInjectedScript(context, *(*this).sessionId);
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn findInjectedScript(
        ret: *mut DispatchResponse,
        this: *mut Self,
        contextId: i32,
        injectedScript: *mut shared_ptr_InjectedScript,
        inspectedContext: *mut shared_ptr_InspectedContext,
    ) {
        shared_ptr_InjectedScript::__Cr_op_assign_shared_ptr_InjectedScript_ref_510aa(
            injectedScript,
            &mut rt::scoped(shared_ptr_InjectedScript::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        let mut context = V8InspectorImpl::getContext_i32((*this).m_inspector, (*this).m_contextGroupId, contextId);
        let _context = rt::guard(&raw mut context);
        if !context.to_bool() {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Cannot find context with specified id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        shared_ptr_InjectedScript::__Cr_op_assign_shared_ptr_InjectedScript_ref_510aa(
            injectedScript,
            &mut rt::scoped(InspectedContext::getInjectedScript(context.op_arrow(), (*this).m_sessionId)).0,
        );
        if !(*injectedScript).to_bool() {
            shared_ptr_InjectedScript::__Cr_op_assign_shared_ptr_InjectedScript_ref_510aa(
                injectedScript,
                &mut rt::scoped(InspectedContext::createInjectedScript(context.op_arrow(), (*this).m_sessionId)).0,
            );
            if (*this).m_customObjectFormatterEnabled {
                InjectedScript::setCustomObjectFormatterEnabled((*injectedScript).op_arrow(), true);
            }
        }
        if !inspectedContext.is_null() {
            shared_ptr_InspectedContext::__Cr_op_assign_shared_ptr_InspectedContext_ref_ca792(
                inspectedContext,
                context,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn isolateId(this: *const Self) -> usize {
        if (*this).m_clientTrustLevel as i32 == V8Inspector::kFullyTrusted as i32 {
            V8InspectorImpl::isolateId((*this).m_inspector)
        } else {
            0
        }
    }

    pub unsafe fn findInjectedScript_RemoteObjectIdBase_ptr(
        ret: *mut DispatchResponse,
        this: *mut Self,
        objectId: *mut RemoteObjectIdBase,
        injectedScript: *mut shared_ptr_InjectedScript,
        inspectedContext: *mut shared_ptr_InspectedContext,
    ) {
        if (*objectId).isolateId() != Self::isolateId(this) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Cannot find context with specified id".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        Self::findInjectedScript(ret, this, (*objectId).contextId(), injectedScript, inspectedContext);
    }

    pub unsafe fn releaseObjectGroup(this: *mut Self, objectGroup: StringView) {
        {
            rt::temp!(t_1, String16);
            toString16(t_1.p(), &raw const objectGroup);
            Self::releaseObjectGroup_String16_ref(this, t_1.live());
        }
    }

    pub unsafe fn releaseObjectGroup_String16_ref(this: *mut Self, objectGroup: *const String16) {
        let mut sessionId = (*this).m_sessionId;
        {
            rt::large_temp!(t_1, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext((*this).m_inspector, (*this).m_contextGroupId, {
                __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_0c03d(
                    t_1.p(),
                    V8InspectorSessionImpl_releaseObjectGroup_Lambda { objectGroup, sessionId: &raw mut sessionId },
                );
                t_1.live()
            });
        }
        if !String16::isEmpty(objectGroup) {
            PromiseHandlerTracker::makeWeakForObjectGroup(
                V8InspectorImpl::promiseHandlerTracker((*this).m_inspector),
                (*this).m_sessionId,
                objectGroup,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_releaseObjectGroup_Lambda {
    pub objectGroup: *const String16,
    pub sessionId: *mut i32,
}

impl V8InspectorSessionImpl_releaseObjectGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        let mut injectedScript = InspectedContext::getInjectedScript(context, *(*this).sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        if injectedScript.to_bool() {
            InjectedScript::releaseObjectGroup(injectedScript.op_arrow(), (*this).objectGroup);
        }
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn unwrapObject_unique_ptr_StringBuffer_ptr(
        this: *mut Self,
        error: *mut unique_ptr_StringBuffer,
        objectId: StringView,
        object: *mut Local_Value,
        context: *mut Local_Context,
        objectGroup: *mut unique_ptr_StringBuffer,
    ) -> bool {
        let mut objectGroupString = rt::room!(String16);
        String16::ctor(&raw mut objectGroupString);
        let _objectGroupString = rt::guard(&raw mut objectGroupString);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_1, String16);
            toString16(t_1.p(), &raw const objectId);
            Self::unwrapObject(
                &raw mut response,
                this,
                t_1.live(),
                object,
                context,
                if !objectGroup.is_null() { &raw mut objectGroupString } else { std::ptr::null_mut::<String16>() },
            );
        }
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsError(&raw const response) {
            if !error.is_null() {
                let msg: *const string = DispatchResponse::Message(&raw const response);
                {
                    rt::temp!(t_2, String16);
                    rt::temp!(t_3, unique_ptr_StringBuffer);
                    String16::fromUTF8(t_2.p(), string::data_const(msg), string::size(msg));
                    *t_3.p() = StringBufferFrom(t_2.live());
                    unique_ptr_StringBuffer::op_assign(error, t_3.live())
                };
            }
            return false;
        }
        if !objectGroup.is_null() {
            {
                rt::temp!(t_4, String16);
                rt::temp!(t_5, unique_ptr_StringBuffer);
                String16::v8_inspector_ctor_String16_ref_63135(t_4.p(), &raw mut objectGroupString);
                *t_5.p() = StringBufferFrom(t_4.live());
                unique_ptr_StringBuffer::op_assign(objectGroup, t_5.live())
            };
        }
        true
    }

    pub unsafe fn unwrapObject(
        ret: *mut DispatchResponse,
        this: *mut Self,
        objectId: *const String16,
        object: *mut Local_Value,
        context: *mut Local_Context,
        objectGroup: *mut String16,
    ) {
        let mut remoteId = unique_ptr_RemoteObjectId::new_default_delete_RemoteObjectId_0();
        let _remoteId = rt::guard(&raw mut remoteId);
        let mut response = rt::room!(DispatchResponse);
        RemoteObjectId::parse(&raw mut response, objectId, &raw mut remoteId);
        let _response = rt::guard(&raw mut response);
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        let mut injectedScript = shared_ptr_InjectedScript::new();
        let _injectedScript = rt::guard(&raw mut injectedScript);
        let mut inspectedContext = shared_ptr_InspectedContext::new();
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        {
            rt::temp!(t_1, DispatchResponse);
            Self::findInjectedScript_RemoteObjectIdBase_ptr(
                t_1.p(),
                this,
                remoteId.get() as *mut RemoteObjectIdBase,
                &raw mut injectedScript,
                &raw mut inspectedContext,
            );
            DispatchResponse::op_assign(&raw mut response, t_1.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        {
            rt::temp!(t_2, DispatchResponse);
            InjectedScript::findObject(
                t_2.p(),
                injectedScript.op_arrow(),
                remoteId.op_deref_RemoteObjectId_ptr_0(),
                object,
            );
            DispatchResponse::op_assign(&raw mut response, t_2.live())
        };
        if !DispatchResponse::IsSuccess(&raw const response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, &raw mut response);
            return;
        }
        *context = InspectedContext::context(InjectedScript::context(injectedScript.op_arrow()));
        if !objectGroup.is_null() {
            {
                rt::temp!(t_3, String16);
                InjectedScript::objectGroupName(
                    t_3.p(),
                    injectedScript.op_arrow(),
                    remoteId.op_deref_RemoteObjectId_ptr_0(),
                );
                String16::v8_inspector_op_assign_String16_ref_3cee2(objectGroup, t_3.live())
            };
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn wrapObject(
        this: *mut Self,
        context: Local_Context,
        value: Local_Value,
        groupName: StringView,
        generatePreview: bool,
    ) -> __Cr_unique_ptr_RemoteObject_1e809 {
        rt::temp!(t_1, String16);
        rt::temp!(t_2, __Cr_unique_ptr_RemoteObject_46b3c);
        toString16(t_1.p(), &raw const groupName);
        *t_2.p() = Self::wrapObject_String16_ref(this, context, value, t_1.live(), generatePreview);
        __Cr_unique_ptr_RemoteObject_1e809::new_RemoteObject_ee0e(t_2.live())
    }

    pub unsafe fn wrapObject_String16_ref(
        this: *mut Self,
        context: Local_Context,
        value: Local_Value,
        groupName: *const String16,
        generatePreview: bool,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let mut injectedScript = shared_ptr_InjectedScript::new();
        let _injectedScript = rt::guard(&raw mut injectedScript);
        let mut inspectedContext = shared_ptr_InspectedContext::new();
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        {
            rt::temp!(t_1, DispatchResponse);
            Self::findInjectedScript(
                t_1.p(),
                this,
                InspectedContext::contextId_Local_Context(context),
                &raw mut injectedScript,
                &raw mut inspectedContext,
            );
            t_1.live()
        };
        if !injectedScript.to_bool() {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let mut result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        let _result = rt::guard(&raw mut result);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_4, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            InjectedScript::wrapObject(
                &raw mut response,
                injectedScript.op_arrow(),
                value,
                groupName,
                {
                    if generatePreview {
                        WrapOptions::ctor(t_2.p(), {
                            *t_3.p() = WrapOptions {
                                mode: wrap_mode::kPreview,
                                serializationOptions: WrapSerializationOptions {
                                    maxDepth: kMaxInt,
                                    additionalParameters: Global_Object::new(),
                                },
                            };
                            t_3.live()
                        });
                    } else {
                        WrapOptions::ctor(t_2.p(), {
                            *t_4.p() = WrapOptions {
                                mode: wrap_mode::kIdOnly,
                                serializationOptions: WrapSerializationOptions {
                                    maxDepth: kMaxInt,
                                    additionalParameters: Global_Object::new(),
                                },
                            };
                            t_4.live()
                        });
                    }
                    t_2.live()
                },
                &raw mut result,
            );
        }
        let _response = rt::guard(&raw mut response);
        // Wrapping can fail after the remote object was partially built, e.g. when a
        // custom formatter terminated execution. Don't return the partial result in
        // that case, so that callers don't continue to call into V8.
        if !DispatchResponse::IsSuccess(&raw const response) {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut result)
    }

    pub unsafe fn wrapTable(
        this: *mut Self,
        context: Local_Context,
        table: Local_Object,
        columns: MaybeLocal_Array,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        let mut injectedScript = shared_ptr_InjectedScript::new();
        let _injectedScript = rt::guard(&raw mut injectedScript);
        let mut inspectedContext = shared_ptr_InspectedContext::new();
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        {
            rt::temp!(t_1, DispatchResponse);
            Self::findInjectedScript(
                t_1.p(),
                this,
                InspectedContext::contextId_Local_Context(context),
                &raw mut injectedScript,
                &raw mut inspectedContext,
            );
            t_1.live()
        };
        if !injectedScript.to_bool() {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        InjectedScript::wrapTable(injectedScript.op_arrow(), table, columns)
    }

    pub unsafe fn setCustomObjectFormatterEnabled(this: *mut Self, mut enabled: bool) {
        (*this).m_customObjectFormatterEnabled = enabled;
        let mut sessionId = (*this).m_sessionId;
        {
            rt::large_temp!(t_1, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext((*this).m_inspector, (*this).m_contextGroupId, {
                __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_1ac3b(
                    t_1.p(),
                    V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda {
                        enabled: &raw mut enabled,
                        sessionId: &raw mut sessionId,
                    },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda {
    pub enabled: *mut bool,
    pub sessionId: *mut i32,
}

impl V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        let mut injectedScript = InspectedContext::getInjectedScript(context, *(*this).sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        if injectedScript.to_bool() {
            InjectedScript::setCustomObjectFormatterEnabled(injectedScript.op_arrow(), *(*this).enabled);
        }
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn reportAllContexts(this: *mut Self, mut agent: *mut V8RuntimeAgentImpl) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_0f91b);
            V8InspectorImpl::forEachContext((*this).m_inspector, (*this).m_contextGroupId, {
                __Cr_function_fn_0f91b::__Cr_ctor_Lambda_void_Lambda_647_beff5(
                    t_1.p(),
                    V8InspectorSessionImpl_reportAllContexts_Lambda { agent: &raw mut agent },
                );
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_reportAllContexts_Lambda {
    pub agent: *mut *mut V8RuntimeAgentImpl,
}

impl V8InspectorSessionImpl_reportAllContexts_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        V8RuntimeAgentImpl::reportExecutionContextCreated(*(*this).agent, context);
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn dispatchProtocolMessage(this: *mut Self, message: StringView, associated_data: StringView) {
        let mut allow_script = rt::room!(Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(
            &raw mut allow_script,
            V8InspectorImpl::isolate((*this).m_inspector),
        );
        let _allow_script = rt::guard(&raw mut allow_script);
        let _keepAlive = rt::scoped(V8InspectorSessionImpl_KeepSessionAliveScope::new(this));
        let mut cbor = span_const_u8::new();
        let mut converted_cbor = vector_u8::new();
        let _converted_cbor = rt::guard(&raw mut converted_cbor);
        if IsCBORMessage(message) {
            (*this).use_binary_protocol_ = true;
            {
                rt::temp!(t_1, String16);
                DictionaryValue::setBoolean(
                    (*this).m_state.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_1.p(), c"use_binary_protocol".as_ptr());
                        t_1.live()
                    },
                    true,
                );
            }
            cbor = span_const_u8::new_const_u8_ptr(
                StringView::characters8(&raw const message),
                StringView::length(&raw const message),
            );
        } else {
            // We're ignoring the return value of the conversion function
            // intentionally. It means the |parsed_message| below will be nullptr.
            let status = ConvertToCBOR(message, &raw mut converted_cbor);
            if !status.ok() {
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, DispatchResponse);
                    let this_2 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
                    ((**(this_2 as *const *const V8Inspector_ManagedChannel_vtable)).sendNotification)(
                        this_2,
                        rt::same_bytes(Self::serializeForFrontend(
                            this,
                            CreateErrorNotification({
                                DispatchResponse::ParseError(t_3.p(), {
                                    Status::ToASCIIString(t_4.p(), &raw const status);
                                    t_4.live()
                                });
                                t_3.live()
                            }),
                        )),
                    );
                }
                return;
            }
            cbor = SpanFrom_vector_u8_void(&raw const converted_cbor);
        }
        let mut associated_data_copy = rt::room!(string);
        string::ctor(&raw mut associated_data_copy);
        let _associated_data_copy = rt::guard(&raw mut associated_data_copy);
        let mut associated_data_view = string_view::__Cr_new_41bb1();
        if StringView::is8Bit(&raw const associated_data) {
            associated_data_view = string_view::new_i8_ptr_usize(
                StringView::characters8(&raw const associated_data) as *const i8,
                StringView::length(&raw const associated_data),
            );
        } else {
            {
                rt::temp!(t_6, String16);
                rt::temp!(t_5, string);
                String16::utf8(t_5.p(), {
                    toString16(t_6.p(), &raw const associated_data);
                    t_6.live()
                });
                string::__Cr_op_assign_string_ref_7549b(&raw mut associated_data_copy, t_5.live())
            };
            associated_data_view = string::to_string_view(&raw const associated_data_copy);
        }
        rt::large!(dispatchable, Dispatchable);
        Dispatchable::ctor(dispatchable, cbor, associated_data_view, &mut rt::scoped(__Cr_function_fn_90cbb::new()).0);
        let _dispatchable = rt::guard(dispatchable);
        if !Dispatchable::ok(dispatchable) {
            if !Dispatchable::HasCallId(dispatchable) {
                {
                    rt::temp!(t_8, DispatchResponse);
                    let this_7 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
                    ((**(this_7 as *const *const V8Inspector_ManagedChannel_vtable)).sendNotification)(
                        this_7,
                        rt::same_bytes(Self::serializeForFrontend(
                            this,
                            CreateErrorNotification({
                                Dispatchable::DispatchError(t_8.p(), dispatchable);
                                t_8.live()
                            }),
                        )),
                    );
                }
            } else {
                {
                    rt::temp!(t_10, DispatchResponse);
                    let this_9 = BasicPersistent_ManagedChannel_c866::op_arrow(&raw const (*this).m_channel);
                    ((**(this_9 as *const *const V8Inspector_ManagedChannel_vtable)).sendResponse)(
                        this_9,
                        Dispatchable::CallId(dispatchable),
                        rt::same_bytes(Self::serializeForFrontend(
                            this,
                            CreateErrorResponse(Dispatchable::CallId(dispatchable), {
                                Dispatchable::DispatchError(t_10.p(), dispatchable);
                                t_10.live()
                            }),
                        )),
                    );
                }
            }
            return;
        }
        UberDispatcher::Dispatch(&raw mut (*this).m_dispatcher, dispatchable);
    }

    pub unsafe fn state(ret: *mut vector_u8, this: *mut Self) {
        Serializable::Serialize(ret, (*this).m_state.op_arrow() as *const Serializable);
    }

    pub unsafe fn supportedDomains(ret: *mut __Cr_vector_unique_ptr_Domain_6497c, this: *mut Self) {
        let mut domains = rt::room!(__Cr_vector_unique_ptr_Domain_d7375);
        Self::supportedDomainsImpl(&raw mut domains, this);
        let _domains = rt::guard(&raw mut domains);
        *ret = __Cr_vector_unique_ptr_Domain_6497c::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < __Cr_vector_unique_ptr_Domain_d7375::size(&raw const domains) {
            __Cr_vector_unique_ptr_Domain_6497c::push_back(
                ret,
                &mut rt::scoped(__Cr_unique_ptr_Domain_c2cac::new_Domain_e1be(
                    __Cr_vector_unique_ptr_Domain_d7375::op_index(&raw mut domains, i),
                ))
                .0,
            );
            i = i.wrapping_add(1);
        }
        _result.forget();
    }

    pub unsafe fn supportedDomainsImpl(ret: *mut __Cr_vector_unique_ptr_Domain_d7375, this: *mut Self) {
        *ret = __Cr_vector_unique_ptr_Domain_d7375::new();
        let _result = rt::guard(ret);
        {
            rt::temp!(t_3, Domain_DomainBuilder_0);
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, __Cr_unique_ptr_Domain_886c1);
            *t_3.p() = Domain::create();
            *t_4.p() = Domain_DomainBuilder_6::build(Domain_DomainBuilder_2::setVersion(
                Domain_DomainBuilder_0::setName(t_3.live(), {
                    String16::ctor_i8_ptr(t_1.p(), Metainfo_domainName.p() as *const i8);
                    t_1.live()
                }),
                {
                    String16::ctor_i8_ptr(t_2.p(), Metainfo_version.p() as *const i8);
                    t_2.live()
                },
            ));
            __Cr_vector_unique_ptr_Domain_d7375::push_back(ret, t_4.live());
        }
        {
            rt::temp!(t_7, Domain_DomainBuilder_0);
            rt::temp!(t_5, String16);
            rt::temp!(t_6, String16);
            rt::temp!(t_8, __Cr_unique_ptr_Domain_886c1);
            *t_7.p() = Domain::create();
            *t_8.p() = Domain_DomainBuilder_6::build(Domain_DomainBuilder_2::setVersion(
                Domain_DomainBuilder_0::setName(t_7.live(), {
                    String16::ctor_i8_ptr(
                        t_5.p(),
                        crate::gen_::src::inspector::protocol::Debugger::Metainfo_domainName.p() as *const i8,
                    );
                    t_5.live()
                }),
                {
                    String16::ctor_i8_ptr(
                        t_6.p(),
                        crate::gen_::src::inspector::protocol::Debugger::Metainfo_version.p() as *const i8,
                    );
                    t_6.live()
                },
            ));
            __Cr_vector_unique_ptr_Domain_d7375::push_back(ret, t_8.live());
        }
        if (*this).m_clientTrustLevel as i32 == V8Inspector::kFullyTrusted as i32 {
            {
                rt::temp!(t_11, Domain_DomainBuilder_0);
                rt::temp!(t_9, String16);
                rt::temp!(t_10, String16);
                rt::temp!(t_12, __Cr_unique_ptr_Domain_886c1);
                *t_11.p() = Domain::create();
                *t_12.p() = Domain_DomainBuilder_6::build(Domain_DomainBuilder_2::setVersion(
                    Domain_DomainBuilder_0::setName(t_11.live(), {
                        String16::ctor_i8_ptr(
                            t_9.p(),
                            crate::gen_::src::inspector::protocol::Profiler::Metainfo_domainName.p() as *const i8,
                        );
                        t_9.live()
                    }),
                    {
                        String16::ctor_i8_ptr(
                            t_10.p(),
                            crate::gen_::src::inspector::protocol::Profiler::Metainfo_version.p() as *const i8,
                        );
                        t_10.live()
                    },
                ));
                __Cr_vector_unique_ptr_Domain_d7375::push_back(ret, t_12.live());
            }
            {
                rt::temp!(t_15, Domain_DomainBuilder_0);
                rt::temp!(t_13, String16);
                rt::temp!(t_14, String16);
                rt::temp!(t_16, __Cr_unique_ptr_Domain_886c1);
                *t_15.p() = Domain::create();
                *t_16.p() = Domain_DomainBuilder_6::build(Domain_DomainBuilder_2::setVersion(
                    Domain_DomainBuilder_0::setName(t_15.live(), {
                        String16::ctor_i8_ptr(
                            t_13.p(),
                            crate::gen_::src::inspector::protocol::HeapProfiler::Metainfo_domainName.p() as *const i8,
                        );
                        t_13.live()
                    }),
                    {
                        String16::ctor_i8_ptr(
                            t_14.p(),
                            crate::gen_::src::inspector::protocol::HeapProfiler::Metainfo_version.p() as *const i8,
                        );
                        t_14.live()
                    },
                ));
                __Cr_vector_unique_ptr_Domain_d7375::push_back(ret, t_16.live());
            }
            {
                rt::temp!(t_19, Domain_DomainBuilder_0);
                rt::temp!(t_17, String16);
                rt::temp!(t_18, String16);
                rt::temp!(t_20, __Cr_unique_ptr_Domain_886c1);
                *t_19.p() = Domain::create();
                *t_20.p() = Domain_DomainBuilder_6::build(Domain_DomainBuilder_2::setVersion(
                    Domain_DomainBuilder_0::setName(t_19.live(), {
                        String16::ctor_i8_ptr(
                            t_17.p(),
                            crate::gen_::src::inspector::protocol::Schema::Metainfo_domainName.p() as *const i8,
                        );
                        t_17.live()
                    }),
                    {
                        String16::ctor_i8_ptr(
                            t_18.p(),
                            crate::gen_::src::inspector::protocol::Schema::Metainfo_version.p() as *const i8,
                        );
                        t_18.live()
                    },
                ));
                __Cr_vector_unique_ptr_Domain_d7375::push_back(ret, t_20.live());
            }
        }
        _result.forget();
    }

    pub unsafe fn addInspectedObject(this: *mut Self, mut inspectable: unique_ptr_Inspectable) {
        let _inspectable = rt::guard(&raw mut inspectable);
        vector_unique_ptr_Inspectable::insert(
            &raw mut (*this).m_inspectedObjects,
            __wrap_iter_const_unique_ptr_Inspectable_ptr::new_unique_ptr_Inspectable_ptr_0(
                vector_unique_ptr_Inspectable::begin(&raw mut (*this).m_inspectedObjects),
            ),
            &raw mut inspectable,
        );
        if vector_unique_ptr_Inspectable::size(&raw const (*this).m_inspectedObjects)
            > Self::kInspectedObjectBufferSize as usize
        {
            vector_unique_ptr_Inspectable::resize(
                &raw mut (*this).m_inspectedObjects,
                Self::kInspectedObjectBufferSize as usize,
            );
        }
    }

    pub unsafe fn inspectedObject(this: *mut Self, num: u32) -> *mut V8InspectorSession_Inspectable {
        if num as usize >= vector_unique_ptr_Inspectable::size(&raw const (*this).m_inspectedObjects) {
            return std::ptr::null_mut::<V8InspectorSession_Inspectable>();
        }
        (*vector_unique_ptr_Inspectable::op_index(&raw mut (*this).m_inspectedObjects, num as usize)).get()
    }

    pub unsafe fn schedulePauseOnNextStatement(this: *mut Self, breakReason: StringView, breakDetails: StringView) {
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        ConvertToCBOR(breakDetails, &raw mut cbor);
        {
            rt::temp!(t_1, String16);
            V8DebuggerAgentImpl::schedulePauseOnNextStatement(
                (*this).m_debuggerAgent.op_arrow(),
                {
                    toString16(t_1.p(), &raw const breakReason);
                    t_1.live()
                },
                DictionaryValue::cast_unique_ptr_Value(Value::parseBinary(
                    vector_u8::data(&raw mut cbor),
                    vector_u8::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn cancelPauseOnNextStatement(this: *mut Self) {
        V8DebuggerAgentImpl::cancelPauseOnNextStatement((*this).m_debuggerAgent.op_arrow());
    }

    pub unsafe fn breakProgram(this: *mut Self, breakReason: StringView, breakDetails: StringView) {
        let mut cbor = vector_u8::new();
        let _cbor = rt::guard(&raw mut cbor);
        ConvertToCBOR(breakDetails, &raw mut cbor);
        {
            rt::temp!(t_1, String16);
            V8DebuggerAgentImpl::breakProgram(
                (*this).m_debuggerAgent.op_arrow(),
                {
                    toString16(t_1.p(), &raw const breakReason);
                    t_1.live()
                },
                DictionaryValue::cast_unique_ptr_Value(Value::parseBinary(
                    vector_u8::data(&raw mut cbor),
                    vector_u8::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn setSkipAllPauses(this: *mut Self, skip: bool) {
        {
            rt::temp!(t_1, DispatchResponse);
            let this_2 = (*this).m_debuggerAgent.op_arrow();
            V8DebuggerAgentImpl::setSkipAllPauses(t_1.p(), this_2, skip);
            t_1.live()
        };
    }

    pub unsafe fn setSkipAllPausesForInternalUse(this: *mut Self, skip: bool) {
        V8DebuggerAgentImpl::setSkipAllPausesForInternalUse((*this).m_debuggerAgent.op_arrow(), skip);
    }

    pub unsafe fn resume(this: *mut Self, terminateOnResume: bool) {
        {
            rt::temp!(t_1, DispatchResponse);
            let this_2 = (*this).m_debuggerAgent.op_arrow();
            V8DebuggerAgentImpl::resume(
                t_1.p(),
                this_2,
                optional_bool::__Cr_new_bool_ref_0_bool_ref_389_2c49b(terminateOnResume),
            );
            t_1.live()
        };
    }

    pub unsafe fn stepOver(this: *mut Self) {
        {
            rt::temp!(t_1, DispatchResponse);
            let this_2 = (*this).m_debuggerAgent.op_arrow();
            V8DebuggerAgentImpl::stepOver(
                t_1.p(),
                this_2,
                unique_ptr_vector_unique_ptr_LocationRange::new_d921(),
                unique_ptr_vector_unique_ptr_LocationRange::new_d921(),
            );
            t_1.live()
        };
    }

    pub unsafe fn searchInTextByLines(
        ret: *mut __Cr_vector_unique_ptr_SearchMatch_93a89,
        this: *mut Self,
        text: StringView,
        query: StringView,
        caseSensitive: bool,
        isRegex: bool,
    ) {
        // TODO(dgozman): search may operate on StringView and avoid copying |text|.
        let mut matches = rt::room!(__Cr_vector_unique_ptr_SearchMatch_c7530);
        {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            searchInTextByLinesImpl(
                &raw mut matches,
                (*this).m_inspector,
                {
                    toString16(t_1.p(), &raw const text);
                    t_1.live()
                },
                {
                    toString16(t_2.p(), &raw const query);
                    t_2.live()
                },
                caseSensitive,
                isRegex,
            );
        }
        let _matches = rt::guard(&raw mut matches);
        *ret = __Cr_vector_unique_ptr_SearchMatch_93a89::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < __Cr_vector_unique_ptr_SearchMatch_c7530::size(&raw const matches) {
            __Cr_vector_unique_ptr_SearchMatch_93a89::push_back(
                ret,
                &mut rt::scoped(__Cr_unique_ptr_SearchMatch_25ae3::new_SearchMatch_5850(
                    __Cr_vector_unique_ptr_SearchMatch_c7530::op_index(&raw mut matches, i),
                ))
                .0,
            );
            i = i.wrapping_add(1);
        }
        _result.forget();
    }

    pub unsafe fn triggerPreciseCoverageDeltaUpdate(this: *mut Self, occasion: StringView) {
        if (*this).m_profilerAgent.to_bool() {
            {
                rt::temp!(t_1, String16);
                V8ProfilerAgentImpl::triggerPreciseCoverageDeltaUpdate((*this).m_profilerAgent.op_arrow(), {
                    toString16(t_1.p(), &raw const occasion);
                    t_1.live()
                });
            }
        }
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        context: Local_Context,
        expression: StringView,
        includeCommandLineAPI: bool,
    ) -> V8InspectorSession_EvaluateResult {
        let mut handleScope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handleScope, V8InspectorImpl::isolate((*this).m_inspector));
        let _handleScope = rt::guard(&raw mut handleScope);
        rt::large!(scope, InjectedScript_ContextScope);
        InjectedScript_ContextScope::ctor(scope, this, InspectedContext::contextId_Local_Context(context));
        let _scope = rt::guard(scope);
        if {
            rt::temp!(t_1, DispatchResponse);
            InjectedScript_Scope::initialize(t_1.p(), scope as *mut InjectedScript_Scope);
            !DispatchResponse::IsSuccess(t_1.live())
        } {
            return V8InspectorSession_EvaluateResult {
                type_: v8_inspector_session_evaluate_result_result_type::kNotRun,
                value: Local_Value::new(),
            };
        }
        // Temporarily allow eval.
        InjectedScript_Scope::allowCodeGenerationFromStrings(scope as *mut InjectedScript_Scope);
        InjectedScript_Scope::setTryCatchVerbose(scope as *mut InjectedScript_Scope);
        if includeCommandLineAPI {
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
            let source =
                toV8String_StringView_ref(V8InspectorImpl::isolate((*this).m_inspector), &raw const expression);
            maybeResultValue = EvaluateGlobal(
                V8InspectorImpl::isolate((*this).m_inspector),
                source,
                evaluate_global_mode::kDefault,
                false,
            );
        }
        if TryCatch::HasCaught(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)) {
            return V8InspectorSession_EvaluateResult {
                type_: v8_inspector_session_evaluate_result_result_type::kException,
                value: EscapableHandleScope::Escape_Value(
                    &raw mut handleScope,
                    TryCatch::Exception(InjectedScript_Scope::tryCatch(scope as *const InjectedScript_Scope)),
                ),
            };
        }
        let mut result = Local_Value::new();
        rt::check!(
            MaybeLocal_Value::ToLocal_Value(&raw const maybeResultValue, &raw mut result),
            V8_Fatal,
            c"maybeResultValue.ToLocal(&result)"
        );
        V8InspectorSession_EvaluateResult {
            type_: v8_inspector_session_evaluate_result_result_type::kSuccess,
            value: EscapableHandleScope::Escape_Value(&raw mut handleScope, result),
        }
    }

    pub unsafe fn stop(this: *mut Self) { V8DebuggerAgentImpl::stop((*this).m_debuggerAgent.op_arrow()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl {
    pub base_V8InspectorSession: V8InspectorSession,
    pub base_FrontendChannel: FrontendChannel,
    pub m_contextGroupId: i32,
    pub m_sessionId: i32,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_channel: BasicPersistent_ManagedChannel_c866,
    pub m_customObjectFormatterEnabled: bool,
    pub m_dispatcher: UberDispatcher,
    pub m_state: unique_ptr_DictionaryValue,
    pub m_runtimeAgent: unique_ptr_V8RuntimeAgentImpl,
    pub m_debuggerAgent: unique_ptr_V8DebuggerAgentImpl,
    pub m_heapProfilerAgent: unique_ptr_V8HeapProfilerAgentImpl,
    pub m_profilerAgent: unique_ptr_V8ProfilerAgentImpl,
    pub m_consoleAgent: unique_ptr_V8ConsoleAgentImpl,
    pub m_schemaAgent: unique_ptr_V8SchemaAgentImpl,
    pub m_inspectedObjects: vector_unique_ptr_Inspectable,
    pub use_binary_protocol_: bool,
    pub m_clientTrustLevel: V8Inspector_ClientTrustLevel,
    pub m_weakThis: weak_ptr_V8InspectorSessionImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_vtable {
    pub destroy: unsafe fn(*mut V8InspectorSessionImpl),
    pub delete: unsafe fn(*mut V8InspectorSessionImpl),
    pub addInspectedObject: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub dispatchProtocolMessage: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub state: unsafe fn(*mut vector_u8, *mut V8InspectorSessionImpl),
    pub supportedDomains: unsafe fn(*mut __Cr_vector_unique_ptr_Domain_6497c, *mut V8InspectorSessionImpl),
    pub schedulePauseOnNextStatement: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub cancelPauseOnNextStatement: unsafe fn(*mut V8InspectorSessionImpl),
    pub breakProgram: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub setSkipAllPauses: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub setSkipAllPausesForInternalUse: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub resume: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub stepOver: unsafe fn(*mut V8InspectorSessionImpl),
    pub searchInTextByLines: unsafe fn(
        *mut __Cr_vector_unique_ptr_SearchMatch_93a89,
        *mut V8InspectorSessionImpl,
        StringView,
        StringView,
        bool,
        bool,
    ),
    pub wrapObject:
        unsafe fn(*mut V8InspectorSessionImpl, usize, usize, StringView, bool) -> __Cr_unique_ptr_RemoteObject_1e809,
    pub unwrapObject: unsafe fn(
        *mut V8InspectorSessionImpl,
        *mut unique_ptr_StringBuffer,
        StringView,
        *mut Local_Value,
        *mut Local_Context,
        *mut unique_ptr_StringBuffer,
    ) -> bool,
    pub releaseObjectGroup: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub triggerPreciseCoverageDeltaUpdate: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub evaluate: unsafe fn(*mut V8InspectorSessionImpl, usize, StringView, bool) -> V8InspectorSession_EvaluateResult,
    pub stop: unsafe fn(*mut V8InspectorSessionImpl),
    pub SendProtocolResponse: unsafe fn(*mut V8InspectorSessionImpl, i32, usize),
    pub SendProtocolNotification: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub FlushProtocolNotifications: unsafe fn(*mut V8InspectorSessionImpl),
}

pub static V8InspectorSessionImpl_VTABLE: rt::Const<(
    rt::VTable<V8InspectorSessionImpl_vtable>,
    rt::VTable<FrontendChannel_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionImpl_vtable {
            destroy: V8InspectorSessionImpl::dtor,
            delete: |p0| unsafe {
                V8InspectorSessionImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            addInspectedObject: |p0, p1| unsafe { V8InspectorSessionImpl::addInspectedObject(p0, rt::same_bytes(p1)) },
            dispatchProtocolMessage: V8InspectorSessionImpl::dispatchProtocolMessage,
            state: V8InspectorSessionImpl::state,
            supportedDomains: V8InspectorSessionImpl::supportedDomains,
            schedulePauseOnNextStatement: V8InspectorSessionImpl::schedulePauseOnNextStatement,
            cancelPauseOnNextStatement: V8InspectorSessionImpl::cancelPauseOnNextStatement,
            breakProgram: V8InspectorSessionImpl::breakProgram,
            setSkipAllPauses: V8InspectorSessionImpl::setSkipAllPauses,
            setSkipAllPausesForInternalUse: V8InspectorSessionImpl::setSkipAllPausesForInternalUse,
            resume: V8InspectorSessionImpl::resume,
            stepOver: V8InspectorSessionImpl::stepOver,
            searchInTextByLines: V8InspectorSessionImpl::searchInTextByLines,
            wrapObject: |p0, p1, p2, p3, p4| unsafe {
                V8InspectorSessionImpl::wrapObject(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
            },
            unwrapObject: V8InspectorSessionImpl::unwrapObject_unique_ptr_StringBuffer_ptr,
            releaseObjectGroup: V8InspectorSessionImpl::releaseObjectGroup,
            triggerPreciseCoverageDeltaUpdate: V8InspectorSessionImpl::triggerPreciseCoverageDeltaUpdate,
            evaluate: |p0, p1, p2, p3| unsafe { V8InspectorSessionImpl::evaluate(p0, rt::same_bytes(p1), p2, p3) },
            stop: V8InspectorSessionImpl::stop,
            SendProtocolResponse: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::SendProtocolResponse(p0, p1, rt::same_bytes(p2))
            },
            SendProtocolNotification: |p0, p1| unsafe {
                V8InspectorSessionImpl::SendProtocolNotification(p0, rt::same_bytes(p1))
            },
            FlushProtocolNotifications: V8InspectorSessionImpl::FlushProtocolNotifications,
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: FrontendChannel_vtable {
            destroy: |p0| unsafe {
                V8InspectorSessionImpl::dtor((p0 as *mut u8).sub(8) as *mut V8InspectorSessionImpl)
            },
            delete: |p0| unsafe {
                V8InspectorSessionImpl::dtor((p0 as *mut u8).sub(8) as *mut V8InspectorSessionImpl);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            SendProtocolResponse: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::SendProtocolResponse(
                    (p0 as *mut u8).sub(8) as *mut V8InspectorSessionImpl,
                    p1,
                    rt::same_bytes(p2),
                )
            },
            SendProtocolNotification: |p0, p1| unsafe {
                V8InspectorSessionImpl::SendProtocolNotification(
                    (p0 as *mut u8).sub(8) as *mut V8InspectorSessionImpl,
                    rt::same_bytes(p1),
                )
            },
            FlushProtocolNotifications: |p0| unsafe {
                V8InspectorSessionImpl::FlushProtocolNotifications((p0 as *mut u8).sub(8) as *mut V8InspectorSessionImpl)
            },
        },
    },
));

impl V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }

    #[inline]
    pub unsafe fn consoleAgent(this: *mut Self) -> *mut V8ConsoleAgentImpl { (*this).m_consoleAgent.get() }

    #[inline]
    pub unsafe fn debuggerAgent(this: *mut Self) -> *mut V8DebuggerAgentImpl { (*this).m_debuggerAgent.get() }

    #[inline]
    pub unsafe fn profilerAgent(this: *mut Self) -> *mut V8ProfilerAgentImpl { (*this).m_profilerAgent.get() }

    #[inline]
    pub unsafe fn runtimeAgent(this: *mut Self) -> *mut V8RuntimeAgentImpl { (*this).m_runtimeAgent.get() }

    #[inline]
    pub unsafe fn heapProfilerAgent(this: *mut Self) -> *mut V8HeapProfilerAgentImpl {
        (*this).m_heapProfilerAgent.get()
    }

    #[inline]
    pub unsafe fn contextGroupId(this: *const Self) -> i32 { (*this).m_contextGroupId }

    #[inline]
    pub unsafe fn sessionId(this: *const Self) -> i32 { (*this).m_sessionId }
}

// Turns the weakThis reference into a strong one so nested run loops or
// synchronous session detachment (e.g., during JS re-entrancy) cannot fully
// deconstruct the V8 session until any active call (such as
// dispatchProtocolMessage or forEachSession) fully unwinds from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl_KeepSessionAliveScope {
    pub m_this: shared_ptr_V8InspectorSessionImpl,
}

impl rt::Destroy for V8InspectorSessionImpl_KeepSessionAliveScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8InspectorSessionImpl_KeepSessionAliveScope) {
        V8InspectorSessionImpl_KeepSessionAliveScope::dtor(this)
    }
}

impl V8InspectorSessionImpl_KeepSessionAliveScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_V8InspectorSessionImpl::dtor(&raw mut (*this).m_this); }

    #[inline]
    pub unsafe fn new(session: *const V8InspectorSessionImpl) -> Self {
        Self { m_this: weak_ptr_V8InspectorSessionImpl::lock(&raw const (*session).m_weakThis) }
    }
}

impl V8InspectorSessionImpl {
    pub const kInspectedObjectBufferSize: u32 = 5;

    #[inline]
    pub unsafe fn clientTrustLevel(this: *const Self) -> V8Inspector_ClientTrustLevel { (*this).m_clientTrustLevel }

    #[inline]
    pub unsafe fn setWeakThis(this: *mut Self, mut weakThis: weak_ptr_V8InspectorSessionImpl) {
        let _weakThis = rt::guard(&raw mut weakThis);
        weak_ptr_V8InspectorSessionImpl::op_assign(&raw mut (*this).m_weakThis, &raw mut weakThis);
    }
}
