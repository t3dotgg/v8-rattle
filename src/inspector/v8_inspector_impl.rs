//
// Copyright (c) 2010-2011 Google Inc. All rights reserved.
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
//
// Copyright (c) 2010, Google Inc. All rights reserved.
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
// From src/inspector/v8-inspector-impl.cc, src/inspector/v8-inspector-impl.h

use crate::include::cppgc::allocation::{
    MakeGarbageCollected_ChannelWrapper_Channel_ptr_ref, MakeGarbageCollected_V8Console_V8InspectorImpl_ptr,
};
use crate::include::cppgc::garbage_collected::GarbageCollected_ManagedChannel;
use crate::include::cppgc::persistent::BasicPersistent_V8Console_StrongPersistentPolicy;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    StringView, V8ContextInfo, V8EmbedderState, V8Inspector, V8InspectorClient, V8InspectorClient_vtable,
    V8InspectorSession, V8Inspector_Channel, V8Inspector_Channel_vtable, V8Inspector_ClientTrustLevel,
    V8Inspector_ManagedChannel, V8Inspector_SessionPauseState, V8StackTraceId,
};
use crate::include::v8_isolate::{Isolate, Isolate_AllowJavascriptExecutionScope};
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, Local_Context, Local_Data, Local_EphemeronTable, Local_Name, Local_Object,
    Local_StackTrace, Local_String_, Local_UnboundScript, Local_Value, MaybeLocal_Context, MaybeLocal_Object,
    MaybeLocal_ObjectTemplate, MaybeLocal_UnboundScript, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_Context, Global_EphemeronTable, PersistentBase_Context, PersistentBase_EphemeronTable,
};
use crate::include::v8_platform::{Platform, Task, task_priority};
use crate::include::v8_primitive::Null;
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
    UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::{
    make_shared_9805, shared_ptr_CancelToken, shared_ptr_InspectedContext, shared_ptr_V8DebuggerBarrier,
    shared_ptr_V8InspectorSession, shared_ptr_V8InspectorSessionImpl, weak_ptr_V8DebuggerBarrier,
    weak_ptr_V8InspectorSessionImpl,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_2daee, __Cr_source_location___impl_value_60f21, source_location,
};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_0f91b, __Cr_function_fn_313fc};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_TerminateTask_eea2, unique_ptr_DictionaryValue, unique_ptr_StringBuffer,
    unique_ptr_V8ConsoleMessage, unique_ptr_V8ConsoleMessageStorage, unique_ptr_V8Debugger, unique_ptr_V8Inspector,
    unique_ptr_V8InspectorSession, unique_ptr_V8StackTrace, unique_ptr_V8StackTraceImpl, unique_ptr_b4f2,
};
use crate::src::copies::lib::__utility::pair::{
    make_pair_i32_ref_c32c, make_pair_i32_ref_d2f0, make_pair_pair_isize_isize_i32_ref, pair_const_i32_534b,
    pair_const_i32_6dc7, pair_const_i32_cd36, pair_i32_4fab, pair_i32_7c1b,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::map::{
    __map_const_iterator_8184, __map_iterator_f789, map_i32_V8InspectorSessionImpl_ptr, map_pair_isize_isize_i32,
    op_eq___map_const_iterator_8184_ref, op_eq___map_iterator_f789_ref, op_ne___map_iterator_f789_ref,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_d106, __hash_map_iterator_3ee7, op_eq___hash_map_const_iterator_2a0f_ref,
    op_eq___hash_map_const_iterator_d820_ref, op_eq___hash_map_iterator_0ce7_ref, op_eq___hash_map_iterator_2c2b_ref,
    op_eq___hash_map_iterator_3ee7_ref, op_eq___hash_map_iterator_652a_ref, op_eq___hash_map_iterator_e6ec_ref,
    unordered_map_i32_8315, unordered_map_i32_8649, unordered_map_i32_e97c, unordered_map_i32_i32,
    unordered_map_i32_shared_ptr_InspectedContext, unordered_map_i32_weak_ptr_V8DebuggerBarrier,
};
use crate::src::debug::debug_interface::{
    CompileInspectorScript, EphemeronTable, GetCurrentPlatform, GetIsolateId, GetNextRandomInt64, SetConsoleDelegate,
    SetInspector, SetIsolateId,
};
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::inspector::injected_script::{InjectedScript_Scope, PromiseHandlerTracker};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{toString16, toV8String};
use crate::src::inspector::v8_console::V8Console;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_session_impl::{
    V8InspectorSessionImpl, V8InspectorSessionImpl_KeepSessionAliveScope,
};
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::objectToProtocolValue;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;

impl V8Inspector {
    pub unsafe fn create(isolate: *mut Isolate, client: *mut V8InspectorClient) -> unique_ptr_V8Inspector {
        let p_1 = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::ctor(p_1, isolate, client);
        unique_ptr_V8Inspector::new_default_delete_V8Inspector_0_V8Inspector_ptr(p_1 as *mut Self)
    }
}

impl V8InspectorImpl {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, client: *mut V8InspectorClient) {
        *(this as *mut V8Inspector) = V8Inspector::new();
        (*this).base.vptr = &raw const V8InspectorImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_isolate = isolate;
        (*this).m_client = client;
        let p_1 = rt::operator_new(size_of::<V8Debugger>()) as *mut V8Debugger;
        V8Debugger::ctor(p_1, isolate, this);
        (*this).m_debugger = unique_ptr_V8Debugger::new_default_delete_V8Debugger_0(p_1);
        (*this).m_regexContext = Global_Context::new();
        (*this).m_exceptionMetaDataContext = Global_Context::new();
        (*this).m_exceptionMetaData = Global_EphemeronTable::new();
        (*this).m_lastExceptionId = 0;
        (*this).m_lastContextId = 0;
        (*this).m_lastSessionId = 0;
        (*this).m_muteExceptionsMap = unordered_map_i32_i32::new();
        (*this).m_contexts = unordered_map_i32_e97c::new();
        (*this).m_sessions = unordered_map_i32_8315::new();
        (*this).m_debuggerBarriers = unordered_map_i32_weak_ptr_V8DebuggerBarrier::new();
        (*this).m_consoleStorageMap = unordered_map_i32_8649::new();
        (*this).m_nextConsoleStorageId = 1;
        (*this).m_contextIdToGroupIdMap = unordered_map_i32_i32::new();
        map_pair_isize_isize_i32::ctor(&raw mut (*this).m_uniqueIdToContextId);
        (*this).m_console =
            BasicPersistent_V8Console_StrongPersistentPolicy::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_60f21.p(),
            }));
        PromiseHandlerTracker::ctor(&raw mut (*this).m_promiseHandlerTracker);
        SetInspector((*this).m_isolate, this as *mut V8Inspector);
        SetConsoleDelegate((*this).m_isolate, Self::console(this) as *mut ConsoleDelegate);
        SetIsolateId((*this).m_isolate, Self::generateUniqueId(this) as usize);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8InspectorImpl_VTABLE.0.0.slots as *const rt::Table;
        SetInspector((*this).m_isolate, std::ptr::null_mut::<V8Inspector>());
        SetConsoleDelegate((*this).m_isolate, std::ptr::null_mut::<ConsoleDelegate>());
        if BasicPersistent_V8Console_StrongPersistentPolicy::to_bool(&raw const (*this).m_console) {
            V8Console::clearInspector(BasicPersistent_V8Console_StrongPersistentPolicy::op_arrow(
                &raw const (*this).m_console,
            ));
        }
        PromiseHandlerTracker::dtor(&raw mut (*this).m_promiseHandlerTracker);
        BasicPersistent_V8Console_StrongPersistentPolicy::dtor(&raw mut (*this).m_console);
        map_pair_isize_isize_i32::dtor(&raw mut (*this).m_uniqueIdToContextId);
        unordered_map_i32_i32::dtor(&raw mut (*this).m_contextIdToGroupIdMap);
        unordered_map_i32_8649::dtor(&raw mut (*this).m_consoleStorageMap);
        unordered_map_i32_weak_ptr_V8DebuggerBarrier::dtor(&raw mut (*this).m_debuggerBarriers);
        unordered_map_i32_8315::dtor(&raw mut (*this).m_sessions);
        unordered_map_i32_e97c::dtor(&raw mut (*this).m_contexts);
        unordered_map_i32_i32::dtor(&raw mut (*this).m_muteExceptionsMap);
        Global_EphemeronTable::dtor(&raw mut (*this).m_exceptionMetaData);
        Global_Context::dtor(&raw mut (*this).m_exceptionMetaDataContext);
        Global_Context::dtor(&raw mut (*this).m_regexContext);
        unique_ptr_V8Debugger::dtor(&raw mut (*this).m_debugger);
        V8Inspector::dtor(this as *mut V8Inspector);
    }

    pub unsafe fn contextGroupId_Local_Context(this: *const Self, context: Local_Context) -> i32 {
        Self::contextGroupId(this, InspectedContext::contextId_Local_Context(context))
    }

    pub unsafe fn contextGroupId(this: *const Self, contextId: i32) -> i32 {
        let it = unordered_map_i32_i32::find_const(&raw const (*this).m_contextIdToGroupIdMap, &raw const contextId);
        if !op_eq___hash_map_const_iterator_d820_ref(
            it,
            unordered_map_i32_i32::end_const(&raw const (*this).m_contextIdToGroupIdMap),
        ) {
            (*it.op_arrow()).second
        } else {
            0
        }
    }

    pub unsafe fn resolveUniqueContextId(this: *const Self, uniqueId: V8DebuggerId) -> i32 {
        let it = map_pair_isize_isize_i32::find(
            &raw const (*this).m_uniqueIdToContextId,
            &V8DebuggerId::pair(&raw const uniqueId),
        );
        if op_eq___map_const_iterator_8184_ref(
            it,
            map_pair_isize_isize_i32::end(&raw const (*this).m_uniqueIdToContextId),
        ) {
            0
        } else {
            (*__map_const_iterator_8184::op_arrow(&raw const it)).second
        }
    }

    pub unsafe fn compileAndRunInternalScript(
        this: *mut Self,
        context: Local_Context,
        source: Local_String_,
    ) -> MaybeLocal_Value {
        let mut allow_script = rt::room!(Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(&raw mut allow_script, (*this).m_isolate);
        let _allow_script = rt::guard(&raw mut allow_script);
        let mut unboundScript = Local_UnboundScript::new();
        if !MaybeLocal_UnboundScript::ToLocal_UnboundScript(
            &CompileInspectorScript((*this).m_isolate, source),
            &raw mut unboundScript,
        ) {
            return MaybeLocal_Value::new();
        }
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let mut contextScope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut contextScope, context);
        let _contextScope = rt::guard(&raw mut contextScope);
        Script::Run(
            v8_Local_Script_c65f6::op_arrow(&UnboundScript::BindToCurrentContext(Local_UnboundScript::op_arrow(
                &raw const unboundScript,
            ))),
            context,
        )
    }

    pub unsafe fn compileScript(
        this: *mut Self,
        context: Local_Context,
        code: *const String16,
        fileName: *const String16,
    ) -> v8_MaybeLocal_Script_d6e5f {
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(toV8String((*this).m_isolate, fileName)),
            0,
            0,
            false,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            toV8String((*this).m_isolate, code),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        ScriptCompiler::Compile(
            context,
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        )
    }

    pub unsafe fn muteExceptions(this: *mut Self, contextGroupId: i32) {
        let p_1 = unordered_map_i32_i32::op_index(&raw mut (*this).m_muteExceptionsMap, &raw const contextGroupId);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn unmuteExceptions(this: *mut Self, contextGroupId: i32) {
        let p_1 = unordered_map_i32_i32::op_index(&raw mut (*this).m_muteExceptionsMap, &raw const contextGroupId);
        *p_1 = (*p_1).wrapping_sub(1);
    }

    pub unsafe fn ensureConsoleMessageStorage(this: *mut Self, contextGroupId: i32) -> *mut V8ConsoleMessageStorage {
        let mut storageIt =
            unordered_map_i32_8649::find(&raw mut (*this).m_consoleStorageMap, &raw const contextGroupId);
        if op_eq___hash_map_iterator_652a_ref(
            storageIt,
            unordered_map_i32_8649::end(&raw mut (*this).m_consoleStorageMap),
        ) {
            {
                rt::temp!(t_5, unique_ptr_V8ConsoleMessageStorage);
                rt::temp!(t_6, pair_i32_4fab);
                let p_2 = rt::operator_new(size_of::<V8ConsoleMessageStorage>()) as *mut V8ConsoleMessageStorage;
                V8ConsoleMessageStorage::ctor(p_2, this, contextGroupId, {
                    let v_3 = (*this).m_nextConsoleStorageId;
                    (*this).m_nextConsoleStorageId = v_3.wrapping_add(1);
                    v_3
                });
                *t_5.p() = unique_ptr_V8ConsoleMessageStorage::new_d466(p_2);
                let a_4 = t_5.live();
                *t_6.p() = make_pair_i32_ref_c32c(contextGroupId, a_4);
                storageIt = unordered_map_i32_8649::insert_32ba(&raw mut (*this).m_consoleStorageMap, t_6.live()).first;
            }
        }
        (*storageIt.op_arrow()).second.get()
    }

    pub unsafe fn consoleMessageStorage(this: *mut Self, contextGroupId: i32) -> *mut V8ConsoleMessageStorage {
        let storageIt = unordered_map_i32_8649::find(&raw mut (*this).m_consoleStorageMap, &raw const contextGroupId);
        if op_eq___hash_map_iterator_652a_ref(
            storageIt,
            unordered_map_i32_8649::end(&raw mut (*this).m_consoleStorageMap),
        ) {
            return std::ptr::null_mut::<V8ConsoleMessageStorage>();
        }
        (*storageIt.op_arrow()).second.get()
    }

    pub unsafe fn hasConsoleMessageStorage(this: *mut Self, contextGroupId: i32) -> bool {
        let storageIt = unordered_map_i32_8649::find(&raw mut (*this).m_consoleStorageMap, &raw const contextGroupId);
        !op_eq___hash_map_iterator_652a_ref(
            storageIt,
            unordered_map_i32_8649::end(&raw mut (*this).m_consoleStorageMap),
        )
    }

    pub unsafe fn createStackTrace(this: *mut Self, stackTrace: Local_StackTrace) -> unique_ptr_V8StackTrace {
        unique_ptr_V8StackTrace::new_V8StackTraceImpl_7ff3(
            &mut rt::scoped(V8Debugger::createStackTrace((*this).m_debugger.op_arrow(), stackTrace)).0,
        )
    }
}

// Wrapper to make Channel look like a ManagedChannel so we can just use
// ManagedChannel in V8InspectorSessionImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapper {
    pub base: V8Inspector_ManagedChannel,
    pub channel_: *mut V8Inspector_Channel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapper_vtable {
    pub destroy: unsafe fn(*mut ChannelWrapper),
    pub delete: unsafe fn(*mut ChannelWrapper),
    pub sendResponse: unsafe fn(*mut ChannelWrapper, i32, usize),
    pub sendNotification: unsafe fn(*mut ChannelWrapper, usize),
    pub flushProtocolNotifications: unsafe fn(*mut ChannelWrapper),
    pub Trace: unsafe fn(*const ChannelWrapper, *mut Visitor),
}

pub static ChannelWrapper_VTABLE: rt::Const<(rt::VTable<ChannelWrapper_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChannelWrapper_vtable {
        destroy: ChannelWrapper::dtor,
        delete: |p0| unsafe {
            ChannelWrapper::dtor(p0);
            GarbageCollected_ManagedChannel::op_delete(p0 as *mut rt::c_void);
        },
        sendResponse: |p0, p1, p2| unsafe { ChannelWrapper::sendResponse(p0, p1, rt::same_bytes(p2)) },
        sendNotification: |p0, p1| unsafe { ChannelWrapper::sendNotification(p0, rt::same_bytes(p1)) },
        flushProtocolNotifications: ChannelWrapper::flushProtocolNotifications,
        Trace: |p0, p1| unsafe { V8Inspector_ManagedChannel::Trace(p0 as *const V8Inspector_ManagedChannel, p1) },
    },
},));

impl ChannelWrapper {
    #[inline]
    pub unsafe fn new(channel: *mut V8Inspector_Channel) -> Self {
        let mut this = Self { base: V8Inspector_ManagedChannel::new(), channel_: channel };
        this.base.vptr = &raw const ChannelWrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { V8Inspector_ManagedChannel::dtor(this as *mut V8Inspector_ManagedChannel); }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        ((**((*this).channel_ as *const *const V8Inspector_Channel_vtable)).sendResponse)(
            (*this).channel_,
            callId,
            rt::same_bytes(unique_ptr_StringBuffer::new(&raw mut message)),
        );
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        ((**((*this).channel_ as *const *const V8Inspector_Channel_vtable)).sendNotification)(
            (*this).channel_,
            rt::same_bytes(unique_ptr_StringBuffer::new(&raw mut message)),
        );
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {
        ((**((*this).channel_ as *const *const V8Inspector_Channel_vtable)).flushProtocolNotifications)(
            (*this).channel_,
        );
    }
}

impl V8InspectorImpl {
    pub unsafe fn connect(
        this: *mut Self,
        contextGroupId: i32,
        mut channel: *mut V8Inspector_Channel,
        state: StringView,
        client_trust_level: V8Inspector_ClientTrustLevel,
        pause_state: V8Inspector_SessionPauseState,
    ) -> unique_ptr_V8InspectorSession {
        let wrappedChannel = MakeGarbageCollected_ChannelWrapper_Channel_ptr_ref(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap((*this).m_isolate)),
            &raw mut channel,
        );
        unique_ptr_V8InspectorSession::new_c37f(Self::connectImpl(
            this,
            contextGroupId,
            wrappedChannel as *mut V8Inspector_ManagedChannel,
            state,
            client_trust_level,
            pause_state,
            &mut rt::scoped(V8EmbedderState::new()).0,
        ) as *mut V8InspectorSession)
    }

    pub unsafe fn connectShared(
        this: *mut Self,
        contextGroupId: i32,
        mut channel: *mut V8Inspector_Channel,
        state: StringView,
        client_trust_level: V8Inspector_ClientTrustLevel,
        pause_state: V8Inspector_SessionPauseState,
    ) -> shared_ptr_V8InspectorSession {
        let wrappedChannel = MakeGarbageCollected_ChannelWrapper_Channel_ptr_ref(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap((*this).m_isolate)),
            &raw mut channel,
        );
        Self::connectShared_ManagedChannel_ptr(
            this,
            contextGroupId,
            wrappedChannel as *mut V8Inspector_ManagedChannel,
            state,
            client_trust_level,
            pause_state,
            &mut rt::scoped(V8EmbedderState::new()).0,
        )
    }

    pub unsafe fn connectShared_ManagedChannel_ptr(
        this: *mut Self,
        contextGroupId: i32,
        channel: *mut V8Inspector_ManagedChannel,
        state: StringView,
        client_trust_level: V8Inspector_ClientTrustLevel,
        pause_state: V8Inspector_SessionPauseState,
        embedder_state: *mut V8EmbedderState,
    ) -> shared_ptr_V8InspectorSession {
        let mut session = shared_ptr_V8InspectorSessionImpl::new_V8InspectorSessionImpl_0(Self::connectImpl(
            this,
            contextGroupId,
            channel,
            state,
            client_trust_level,
            pause_state,
            &mut rt::scoped(V8EmbedderState::new_V8EmbedderState_ref(embedder_state)).0,
        ));
        let _session = rt::guard(&raw mut session);
        // TODO(crbug.com/40071155): Move to V8InspectorSessionImpl::create once the
        // unique_ptr version is no longer required.
        V8InspectorSessionImpl::setWeakThis(
            session.op_arrow(),
            weak_ptr_V8InspectorSessionImpl::new_V8InspectorSessionImpl_0(session),
        );
        shared_ptr_V8InspectorSession::new_V8InspectorSessionImpl_0(&raw mut session)
    }

    pub unsafe fn connectImpl(
        this: *mut Self,
        mut contextGroupId: i32,
        channel: *mut V8Inspector_ManagedChannel,
        state: StringView,
        client_trust_level: V8Inspector_ClientTrustLevel,
        pause_state: V8Inspector_SessionPauseState,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut V8InspectorSessionImpl {
        (*this).m_lastSessionId = (*this).m_lastSessionId.wrapping_add(1);
        let sessionId: i32 = (*this).m_lastSessionId;
        let mut debuggerBarrier = shared_ptr_V8DebuggerBarrier::new();
        let _debuggerBarrier = rt::guard(&raw mut debuggerBarrier);
        if pause_state as i32 == V8Inspector::kWaitingForDebugger as i32 {
            let it = unordered_map_i32_weak_ptr_V8DebuggerBarrier::find(
                &raw mut (*this).m_debuggerBarriers,
                &raw const contextGroupId,
            );
            if !op_eq___hash_map_iterator_0ce7_ref(
                it,
                unordered_map_i32_weak_ptr_V8DebuggerBarrier::end(&raw mut (*this).m_debuggerBarriers),
            ) {
                // Note this will be empty in case a pre-existent barrier is already
                // released. This is by design, as a released throttle is no longer
                // efficient.
                shared_ptr_V8DebuggerBarrier::op_assign(
                    &raw mut debuggerBarrier,
                    &mut rt::scoped(weak_ptr_V8DebuggerBarrier::lock(&raw const (*it.op_arrow()).second)).0,
                );
            } else {
                shared_ptr_V8DebuggerBarrier::op_assign(
                    &raw mut debuggerBarrier,
                    &mut rt::scoped(make_shared_9805(&raw mut (*this).m_client, &raw mut contextGroupId)).0,
                );
                unordered_map_i32_weak_ptr_V8DebuggerBarrier::insert(
                    &raw mut (*this).m_debuggerBarriers,
                    __hash_map_const_iterator_d106::new(it),
                    &mut rt::scoped(pair_const_i32_534b::new_i32_ref_29e5(contextGroupId, debuggerBarrier)).0,
                );
            }
        }
        let session = V8InspectorSessionImpl::create(
            this,
            contextGroupId,
            sessionId,
            channel,
            state,
            client_trust_level,
            shared_ptr_V8DebuggerBarrier::__Cr_new_shared_ptr_V8DebuggerBarrier_ref_41c47(&raw mut debuggerBarrier),
            &mut rt::scoped(V8EmbedderState::new_V8EmbedderState_ref(embedder_state)).0,
        );
        *map_i32_V8InspectorSessionImpl_ptr::op_index(
            unordered_map_i32_8315::__Cr_op_index_i32_ref_f5630(&raw mut (*this).m_sessions, &raw const contextGroupId),
            &raw const sessionId,
        ) = session;
        V8InspectorSessionImpl::restore(session, state);
        session
    }

    pub unsafe fn disconnect(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        let map: *mut map_i32_V8InspectorSessionImpl_ptr = unordered_map_i32_8315::__Cr_op_index_i32_ref_c22ff(
            &raw mut (*this).m_sessions,
            &mut V8InspectorSessionImpl::contextGroupId(session),
        );
        map_i32_V8InspectorSessionImpl_ptr::erase(map, &V8InspectorSessionImpl::sessionId(session));
        if map_i32_V8InspectorSessionImpl_ptr::empty(map) {
            unordered_map_i32_8315::erase(
                &raw mut (*this).m_sessions,
                &V8InspectorSessionImpl::contextGroupId(session),
            );
            unordered_map_i32_weak_ptr_V8DebuggerBarrier::erase(
                &raw mut (*this).m_debuggerBarriers,
                &V8InspectorSessionImpl::contextGroupId(session),
            );
        }
    }

    pub unsafe fn getContext_i32(this: *const Self, groupId: i32, contextId: i32) -> shared_ptr_InspectedContext {
        if groupId == 0 || contextId == 0 {
            return shared_ptr_InspectedContext::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let contextGroupIt = unordered_map_i32_e97c::find_const(&raw const (*this).m_contexts, &raw const groupId);
        if op_eq___hash_map_const_iterator_2a0f_ref(
            contextGroupIt,
            unordered_map_i32_e97c::end_const(&raw const (*this).m_contexts),
        ) {
            return shared_ptr_InspectedContext::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let contextIt = unordered_map_i32_shared_ptr_InspectedContext::find(
            (*contextGroupIt.op_arrow()).second.op_arrow(),
            &raw const contextId,
        );
        if op_eq___hash_map_iterator_3ee7_ref(
            contextIt,
            unordered_map_i32_shared_ptr_InspectedContext::end((*contextGroupIt.op_arrow()).second.op_arrow()),
        ) {
            return shared_ptr_InspectedContext::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        shared_ptr_InspectedContext::__Cr_new_shared_ptr_InspectedContext_ref_a6850((*contextIt.op_arrow()).second)
    }

    pub unsafe fn getContext(this: *const Self, contextId: i32) -> shared_ptr_InspectedContext {
        Self::getContext_i32(this, Self::contextGroupId(this, contextId), contextId)
    }

    pub unsafe fn contextById(this: *mut Self, contextId: i32) -> MaybeLocal_Context {
        let mut context = Self::getContext(this, contextId);
        let _context = rt::guard(&raw mut context);
        if context.to_bool() {
            MaybeLocal_Context::new_Context(InspectedContext::context(context.op_arrow()))
        } else {
            MaybeLocal_Context::new()
        }
    }

    pub unsafe fn uniqueDebuggerId(this: *mut Self, contextId: i32) -> crate::include::v8_inspector::V8DebuggerId {
        let mut context = Self::getContext(this, contextId);
        let _context = rt::guard(&raw mut context);
        let mut unique_id = V8DebuggerId::new();
        if context.to_bool() {
            unique_id = V8Debugger::debuggerIdFor(
                (*this).m_debugger.op_arrow(),
                InspectedContext::contextGroupId(context.op_arrow()),
            );
        }
        unique_id.toV8DebuggerId()
    }

    pub unsafe fn isolateId(this: *mut Self) -> usize { GetIsolateId((*this).m_isolate) }

    pub unsafe fn contextCreated(this: *mut Self, info: *const V8ContextInfo) {
        (*this).m_lastContextId = (*this).m_lastContextId.wrapping_add(1);
        let contextId: i32 = (*this).m_lastContextId;
        let p_1 = rt::operator_new(size_of::<InspectedContext>()) as *mut InspectedContext;
        InspectedContext::ctor(p_1, this, info, contextId);
        let mut context: *mut InspectedContext = p_1;
        *unordered_map_i32_i32::op_index(&raw mut (*this).m_contextIdToGroupIdMap, &raw const contextId) =
            (*info).contextGroupId;
        map_pair_isize_isize_i32::insert_pair_pair_isize_isize_i32_0(
            &raw mut (*this).m_uniqueIdToContextId,
            &mut make_pair_pair_isize_isize_i32_ref(
                V8DebuggerId::pair(&InspectedContext::uniqueId(context)),
                contextId,
            ),
        );
        let mut contextIt =
            unordered_map_i32_e97c::find(&raw mut (*this).m_contexts, &raw const (*info).contextGroupId);
        if op_eq___hash_map_iterator_e6ec_ref(contextIt, unordered_map_i32_e97c::end(&raw mut (*this).m_contexts)) {
            {
                rt::temp!(t_5, unique_ptr_b4f2);
                rt::temp!(t_6, pair_i32_7c1b);
                let p_2 = &raw const (*info).contextGroupId;
                *t_5.p() = unique_ptr_b4f2::new_6ecc(rt::new_at(
                    rt::operator_new(size_of::<unordered_map_i32_shared_ptr_InspectedContext>())
                        as *mut unordered_map_i32_shared_ptr_InspectedContext,
                    unordered_map_i32_shared_ptr_InspectedContext::new(),
                ));
                let a_4 = t_5.live();
                *t_6.p() = make_pair_i32_ref_d2f0(*p_2, a_4);
                contextIt = unordered_map_i32_e97c::insert_dbca(&raw mut (*this).m_contexts, t_6.live()).first;
            }
        }
        let contextById: *const unique_ptr_b4f2 = &raw const (*contextIt.op_arrow()).second;
        shared_ptr_InspectedContext::reset_InspectedContext_0(
            unordered_map_i32_shared_ptr_InspectedContext::op_index(
                (*contextById).op_deref_8d1d(),
                &raw const contextId,
            ),
            context,
        );
        let contextGroupId = (*info).contextGroupId;
        {
            rt::large_temp!(t_7, __Cr_function_fn_313fc);
            __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_629ea(
                t_7.p(),
                V8InspectorImpl_contextCreated_Lambda {
                    this_: this,
                    contextGroupId,
                    contextId,
                    context: &raw mut context,
                },
            );
            Self::forEachSession(this, contextGroupId, t_7.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_contextCreated_Lambda {
    pub this_: *mut V8InspectorImpl,
    pub contextGroupId: i32,
    pub contextId: i32,
    pub context: *mut *mut InspectedContext,
}

impl V8InspectorImpl_contextCreated_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !rt::scoped(V8InspectorImpl::getContext_i32((*this).this_, (*this).contextGroupId, (*this).contextId))
            .0
            .to_bool()
        {
            return;
        }
        V8RuntimeAgentImpl::addBindings(V8InspectorSessionImpl::runtimeAgent(session), *(*this).context);
        if !rt::scoped(V8InspectorImpl::getContext_i32((*this).this_, (*this).contextGroupId, (*this).contextId))
            .0
            .to_bool()
        {
            return;
        }
        V8RuntimeAgentImpl::reportExecutionContextCreated(
            V8InspectorSessionImpl::runtimeAgent(session),
            *(*this).context,
        );
    }
}

impl V8InspectorImpl {
    pub unsafe fn contextDestroyed(this: *mut Self, context: Local_Context) {
        let contextId = InspectedContext::contextId_Local_Context(context);
        let groupId = Self::contextGroupId_Local_Context(this, context);
        Self::contextCollected(this, groupId, contextId);
    }

    pub unsafe fn contextCollected(this: *mut Self, groupId: i32, contextId: i32) {
        unordered_map_i32_i32::erase(&raw mut (*this).m_contextIdToGroupIdMap, &raw const contextId);
        let storageIt = unordered_map_i32_8649::find(&raw mut (*this).m_consoleStorageMap, &raw const groupId);
        if !op_eq___hash_map_iterator_652a_ref(
            storageIt,
            unordered_map_i32_8649::end(&raw mut (*this).m_consoleStorageMap),
        ) {
            V8ConsoleMessageStorage::contextDestroyed((*storageIt.op_arrow()).second.op_arrow(), contextId);
        }
        let mut inspectedContext = Self::getContext_i32(this, groupId, contextId);
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if !inspectedContext.to_bool() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_c3d56(
                t_1.p(),
                V8InspectorImpl_contextCollected_Lambda { inspectedContext: &raw mut inspectedContext },
            );
            Self::forEachSession(this, groupId, t_1.live());
        }
        Self::discardInspectedContext(this, groupId, contextId);
        PromiseHandlerTracker::makeWeakForContext(&raw mut (*this).m_promiseHandlerTracker, contextId);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_contextCollected_Lambda {
    pub inspectedContext: *mut shared_ptr_InspectedContext,
}

impl V8InspectorImpl_contextCollected_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8RuntimeAgentImpl::reportExecutionContextDestroyed(
            V8InspectorSessionImpl::runtimeAgent(session),
            (*(*this).inspectedContext).get(),
        );
    }
}

impl V8InspectorImpl {
    pub unsafe fn resetContextGroup(this: *mut Self, contextGroupId: i32) {
        unordered_map_i32_8649::erase(&raw mut (*this).m_consoleStorageMap, &raw const contextGroupId);
        unordered_map_i32_i32::erase(&raw mut (*this).m_muteExceptionsMap, &raw const contextGroupId);
        let contextsIt = unordered_map_i32_e97c::find(&raw mut (*this).m_contexts, &raw const contextGroupId);
        // Context might have been removed already by discardContextScript()
        if !op_eq___hash_map_iterator_e6ec_ref(contextsIt, unordered_map_i32_e97c::end(&raw mut (*this).m_contexts)) {
            let range_1: *mut unordered_map_i32_shared_ptr_InspectedContext =
                (*contextsIt.op_arrow()).second.op_deref_8d1d();
            let mut begin_1 = unordered_map_i32_shared_ptr_InspectedContext::begin(range_1);
            let end_1 = unordered_map_i32_shared_ptr_InspectedContext::end(range_1);
            while !op_eq___hash_map_iterator_3ee7_ref(begin_1, end_1) {
                let map_entry: *const pair_const_i32_6dc7 = begin_1.op_deref();
                map_pair_isize_isize_i32::erase(
                    &raw mut (*this).m_uniqueIdToContextId,
                    &V8DebuggerId::pair(&InspectedContext::uniqueId((*map_entry).second.op_arrow())),
                );
                __hash_map_iterator_3ee7::op_inc(&raw mut begin_1);
            }
            unordered_map_i32_e97c::erase___hash_map_iterator_e6ec(&raw mut (*this).m_contexts, contextsIt);
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_313fc);
            __Cr_function_fn_313fc::__Cr_ctor_Lambda_void_Lambda_647_0712c(
                t_1.p(),
                V8InspectorImpl_resetContextGroup_Lambda { _empty: 0 },
            );
            Self::forEachSession(this, contextGroupId, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_resetContextGroup_Lambda {
    pub _empty: u8,
}

impl V8InspectorImpl_resetContextGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8InspectorSessionImpl::reset(session);
    }
}

impl V8InspectorImpl {
    pub unsafe fn idleStarted(this: *mut Self) { Isolate::SetIdle((*this).m_isolate, true); }

    pub unsafe fn idleFinished(this: *mut Self) { Isolate::SetIdle((*this).m_isolate, false); }

    pub unsafe fn exceptionThrown(
        this: *mut Self,
        context: Local_Context,
        message: StringView,
        exception: Local_Value,
        detailedMessage: StringView,
        url: StringView,
        lineNumber: u32,
        columnNumber: u32,
        mut stackTrace: unique_ptr_V8StackTrace,
        scriptId: i32,
    ) -> u32 {
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let groupId = Self::contextGroupId_Local_Context(this, context);
        if groupId == 0
            || *unordered_map_i32_i32::op_index(&raw mut (*this).m_muteExceptionsMap, &raw const groupId) != 0
        {
            return 0;
        }
        let mut stackTraceImpl = unique_ptr_V8StackTraceImpl::new_8653(unique_ptr_V8StackTrace::release(
            &raw mut stackTrace,
        ) as *mut V8StackTraceImpl);
        let _stackTraceImpl = rt::guard(&raw mut stackTraceImpl);
        let exceptionId = Self::nextExceptionId(this);
        let mut consoleMessage: unique_ptr_V8ConsoleMessage = {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            V8ConsoleMessage::createForException(
                ((**((*this).m_client as *const *const V8InspectorClient_vtable)).currentTimeMS)((*this).m_client),
                {
                    toString16(t_1.p(), &raw const detailedMessage);
                    t_1.live()
                },
                {
                    toString16(t_2.p(), &raw const url);
                    t_2.live()
                },
                lineNumber,
                columnNumber,
                unique_ptr_V8StackTraceImpl::new(&raw mut stackTraceImpl),
                scriptId,
                (*this).m_isolate,
                {
                    toString16(t_3.p(), &raw const message);
                    t_3.live()
                },
                InspectedContext::contextId_Local_Context(context),
                exception,
                exceptionId,
            )
        };
        let _consoleMessage = rt::guard(&raw mut consoleMessage);
        V8ConsoleMessageStorage::addMessage(
            Self::ensureConsoleMessageStorage(this, groupId),
            unique_ptr_V8ConsoleMessage::new(&raw mut consoleMessage),
        );
        exceptionId
    }

    pub unsafe fn exceptionRevoked(this: *mut Self, context: Local_Context, exceptionId: u32, message: StringView) {
        let groupId = Self::contextGroupId_Local_Context(this, context);
        if groupId == 0 {
            return;
        }
        let mut consoleMessage: unique_ptr_V8ConsoleMessage = {
            rt::temp!(t_1, String16);
            V8ConsoleMessage::createForRevokedException(
                ((**((*this).m_client as *const *const V8InspectorClient_vtable)).currentTimeMS)((*this).m_client),
                {
                    toString16(t_1.p(), &raw const message);
                    t_1.live()
                },
                exceptionId,
            )
        };
        let _consoleMessage = rt::guard(&raw mut consoleMessage);
        V8ConsoleMessageStorage::addMessage(
            Self::ensureConsoleMessageStorage(this, groupId),
            unique_ptr_V8ConsoleMessage::new(&raw mut consoleMessage),
        );
    }

    pub unsafe fn captureStackTrace(this: *mut Self, fullStack: bool) -> unique_ptr_V8StackTrace {
        unique_ptr_V8StackTrace::new_V8StackTraceImpl_7ff3(
            &mut rt::scoped(V8Debugger::captureStackTrace((*this).m_debugger.op_arrow(), fullStack)).0,
        )
    }

    pub unsafe fn storeCurrentStackTrace(this: *mut Self, description: StringView) -> V8StackTraceId {
        V8Debugger::storeCurrentStackTrace((*this).m_debugger.op_arrow(), &raw const description)
    }

    pub unsafe fn externalAsyncTaskStarted(this: *mut Self, parent: *const V8StackTraceId) {
        V8Debugger::externalAsyncTaskStarted((*this).m_debugger.op_arrow(), parent);
    }

    pub unsafe fn externalAsyncTaskFinished(this: *mut Self, parent: *const V8StackTraceId) {
        V8Debugger::externalAsyncTaskFinished((*this).m_debugger.op_arrow(), parent);
    }

    pub unsafe fn asyncTaskScheduled(this: *mut Self, taskName: StringView, task: *mut rt::c_void, recurring: bool) {
        if task.is_null() {
            return;
        }
        V8Debugger::asyncTaskScheduled((*this).m_debugger.op_arrow(), &raw const taskName, task, recurring);
    }

    pub unsafe fn asyncTaskCanceled(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::asyncTaskCanceled((*this).m_debugger.op_arrow(), task);
    }

    pub unsafe fn asyncTaskStarted(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::asyncTaskStarted((*this).m_debugger.op_arrow(), task);
    }

    pub unsafe fn asyncTaskFinished(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::asyncTaskFinished((*this).m_debugger.op_arrow(), task);
    }

    pub unsafe fn allAsyncTasksCanceled(this: *mut Self) {
        V8Debugger::allAsyncTasksCanceled((*this).m_debugger.op_arrow());
    }

    pub unsafe fn regexContext(this: *mut Self) -> MaybeLocal_Context {
        if (*this).m_regexContext.base.base.IsEmpty() {
            PersistentBase_Context::Reset_Context(
                &raw mut (*this).m_regexContext.base,
                (*this).m_isolate,
                &Context::New(
                    (*this).m_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
            if (*this).m_regexContext.base.base.IsEmpty() {
                return MaybeLocal_Context::new();
            }
        }
        MaybeLocal_Context::new_Context(PersistentBase_Context::Get(
            &raw const (*this).m_regexContext.base,
            (*this).m_isolate,
        ))
    }

    pub unsafe fn exceptionMetaDataContext(this: *mut Self) -> MaybeLocal_Context {
        if (*this).m_exceptionMetaDataContext.base.base.IsEmpty() {
            PersistentBase_Context::Reset_Context(
                &raw mut (*this).m_exceptionMetaDataContext.base,
                (*this).m_isolate,
                &Context::New(
                    (*this).m_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal_ObjectTemplate::new(),
                    MaybeLocal_Value::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
            if (*this).m_exceptionMetaDataContext.base.base.IsEmpty() {
                return MaybeLocal_Context::new();
            }
        }
        MaybeLocal_Context::new_Context(PersistentBase_Context::Get(
            &raw const (*this).m_exceptionMetaDataContext.base,
            (*this).m_isolate,
        ))
    }

    pub unsafe fn discardInspectedContext(this: *mut Self, contextGroupId: i32, contextId: i32) {
        let mut context = Self::getContext_i32(this, contextGroupId, contextId);
        let _context = rt::guard(&raw mut context);
        if !context.to_bool() {
            return;
        }
        map_pair_isize_isize_i32::erase(
            &raw mut (*this).m_uniqueIdToContextId,
            &V8DebuggerId::pair(&InspectedContext::uniqueId(context.op_arrow())),
        );
        unordered_map_i32_shared_ptr_InspectedContext::erase(
            (*unordered_map_i32_e97c::op_index(&raw mut (*this).m_contexts, &raw const contextGroupId)).op_arrow(),
            &raw const contextId,
        );
        if unordered_map_i32_shared_ptr_InspectedContext::empty(
            (*unordered_map_i32_e97c::op_index(&raw mut (*this).m_contexts, &raw const contextGroupId)).op_arrow(),
        ) {
            unordered_map_i32_e97c::erase(&raw mut (*this).m_contexts, &raw const contextGroupId);
        }
    }

    pub unsafe fn sessionById(this: *mut Self, contextGroupId: i32, sessionId: i32) -> *mut V8InspectorSessionImpl {
        let it = unordered_map_i32_8315::find(&raw mut (*this).m_sessions, &raw const contextGroupId);
        if op_eq___hash_map_iterator_2c2b_ref(it, unordered_map_i32_8315::end(&raw mut (*this).m_sessions)) {
            return std::ptr::null_mut::<V8InspectorSessionImpl>();
        }
        let it2 = map_i32_V8InspectorSessionImpl_ptr::find(&raw mut (*it.op_arrow()).second, &raw const sessionId);
        if op_eq___map_iterator_f789_ref(it2, map_i32_V8InspectorSessionImpl_ptr::end(&raw mut (*it.op_arrow()).second))
        {
            std::ptr::null_mut::<V8InspectorSessionImpl>()
        } else {
            (*__map_iterator_f789::op_arrow(&raw const it2)).second
        }
    }

    pub unsafe fn console(this: *mut Self) -> *mut V8Console {
        if !BasicPersistent_V8Console_StrongPersistentPolicy::to_bool(&raw const (*this).m_console) {
            BasicPersistent_V8Console_StrongPersistentPolicy::op_assign(
                &raw mut (*this).m_console,
                MakeGarbageCollected_V8Console_V8InspectorImpl_ptr(
                    CppHeap::GetAllocationHandle(Isolate::GetCppHeap((*this).m_isolate)),
                    &mut { this },
                ),
            );
        }
        BasicPersistent_V8Console_StrongPersistentPolicy::Get(&raw const (*this).m_console)
    }

    pub unsafe fn forEachContext(this: *mut Self, contextGroupId: i32, callback: *const __Cr_function_fn_0f91b) {
        let mut it = unordered_map_i32_e97c::find(&raw mut (*this).m_contexts, &raw const contextGroupId);
        if op_eq___hash_map_iterator_e6ec_ref(it, unordered_map_i32_e97c::end(&raw mut (*this).m_contexts)) {
            return;
        }
        let mut ids = vector_i32::new();
        let _ids = rt::guard(&raw mut ids);
        vector_i32::reserve(
            &raw mut ids,
            unordered_map_i32_shared_ptr_InspectedContext::size((*it.op_arrow()).second.op_arrow()),
        );
        let range_1: *mut unordered_map_i32_shared_ptr_InspectedContext = (*it.op_arrow()).second.op_deref_8d1d();
        let mut begin_1 = unordered_map_i32_shared_ptr_InspectedContext::begin(range_1);
        let end_1 = unordered_map_i32_shared_ptr_InspectedContext::end(range_1);
        while !op_eq___hash_map_iterator_3ee7_ref(begin_1, end_1) {
            let contextIt: *mut pair_const_i32_6dc7 = begin_1.op_deref();
            vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut ids, &raw const (*contextIt).first);
            __hash_map_iterator_3ee7::op_inc(&raw mut begin_1);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for contextId in rt::each(vector_i32::begin(&raw mut ids).__i_, vector_i32::end(&raw mut ids).__i_) {
            it = unordered_map_i32_e97c::find(&raw mut (*this).m_contexts, &raw const contextGroupId);
            if op_eq___hash_map_iterator_e6ec_ref(it, unordered_map_i32_e97c::end(&raw mut (*this).m_contexts)) {
                continue;
            }
            let contextIt =
                unordered_map_i32_shared_ptr_InspectedContext::find((*it.op_arrow()).second.op_arrow(), contextId);
            if !op_eq___hash_map_iterator_3ee7_ref(
                contextIt,
                unordered_map_i32_shared_ptr_InspectedContext::end((*it.op_arrow()).second.op_arrow()),
            ) {
                __Cr_function_fn_0f91b::call(callback, (*contextIt.op_arrow()).second.get());
            }
        }
    }

    pub unsafe fn forEachSession(this: *mut Self, contextGroupId: i32, callback: *const __Cr_function_fn_313fc) {
        let mut it = unordered_map_i32_8315::find(&raw mut (*this).m_sessions, &raw const contextGroupId);
        if op_eq___hash_map_iterator_2c2b_ref(it, unordered_map_i32_8315::end(&raw mut (*this).m_sessions)) {
            return;
        }
        let mut ids = vector_i32::new();
        let _ids = rt::guard(&raw mut ids);
        vector_i32::reserve(&raw mut ids, map_i32_V8InspectorSessionImpl_ptr::size(&raw const (*it.op_arrow()).second));
        let range_1: *mut map_i32_V8InspectorSessionImpl_ptr = &raw mut (*it.op_arrow()).second;
        let mut begin_1 = map_i32_V8InspectorSessionImpl_ptr::begin(range_1);
        let end_1 = map_i32_V8InspectorSessionImpl_ptr::end(range_1);
        while op_ne___map_iterator_f789_ref(begin_1, end_1) {
            let sessionIt: *mut pair_const_i32_cd36 = __map_iterator_f789::op_deref(&raw const begin_1);
            vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut ids, &raw const (*sessionIt).first);
            __map_iterator_f789::op_inc(&raw mut begin_1);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for sessionId in rt::each(vector_i32::begin(&raw mut ids).__i_, vector_i32::end(&raw mut ids).__i_) {
            it = unordered_map_i32_8315::find(&raw mut (*this).m_sessions, &raw const contextGroupId);
            if op_eq___hash_map_iterator_2c2b_ref(it, unordered_map_i32_8315::end(&raw mut (*this).m_sessions)) {
                continue;
            }
            let sessionIt = map_i32_V8InspectorSessionImpl_ptr::find(&raw mut (*it.op_arrow()).second, sessionId);
            if op_ne___map_iterator_f789_ref(
                sessionIt,
                map_i32_V8InspectorSessionImpl_ptr::end(&raw mut (*it.op_arrow()).second),
            ) {
                let _keepAlive = rt::scoped(V8InspectorSessionImpl_KeepSessionAliveScope::new(
                    (*__map_iterator_f789::op_arrow(&raw const sessionIt)).second,
                ));
                __Cr_function_fn_313fc::call(callback, (*__map_iterator_f789::op_arrow(&raw const sessionIt)).second);
            }
        }
    }

    pub unsafe fn generateUniqueId(this: *mut Self) -> isize {
        let mut id: isize =
            ((**((*this).m_client as *const *const V8InspectorClient_vtable)).generateUniqueId)((*this).m_client);
        if id == 0 {
            id = GetNextRandomInt64((*this).m_isolate);
        }
        if id == 0 {
            id = 1;
        }
        id
    }
}

impl V8InspectorImpl_EvaluateScope {
    pub unsafe fn ctor(this: *mut Self, scope: *const InjectedScript_Scope) {
        (*this).m_scope = scope;
        (*this).m_isolate = V8InspectorImpl::isolate(InjectedScript_Scope::inspector(scope));
        (*this).m_cancelToken = shared_ptr_CancelToken::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_EvaluateScope_CancelToken {
    pub m_mutex: Mutex,
    pub m_canceled: bool,
}

impl V8InspectorImpl_EvaluateScope_CancelToken {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).m_mutex);
        (*this).m_canceled = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).m_mutex); }
}

impl V8InspectorImpl_EvaluateScope {
    pub unsafe fn dtor(this: *mut Self) {
        if TryCatch::HasTerminated(InjectedScript_Scope::tryCatch((*this).m_scope)) {
            V8Debugger::reportTermination(V8InspectorImpl::debugger(InjectedScript_Scope::inspector((*this).m_scope)));
        }
        if (*this).m_cancelToken.to_bool() {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(*this).m_cancelToken.op_arrow()).m_mutex));
            (*(*this).m_cancelToken.op_arrow()).m_canceled = true;
            Isolate::CancelTerminateExecution((*this).m_isolate);
        }
        shared_ptr_CancelToken::dtor(&raw mut (*this).m_cancelToken);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_EvaluateScope_TerminateTask {
    pub base: Task,
    pub m_isolate: *mut Isolate,
    pub m_token: shared_ptr_CancelToken,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_EvaluateScope_TerminateTask_vtable {
    pub destroy: unsafe fn(*mut V8InspectorImpl_EvaluateScope_TerminateTask),
    pub delete: unsafe fn(*mut V8InspectorImpl_EvaluateScope_TerminateTask),
    pub Run: unsafe fn(*mut V8InspectorImpl_EvaluateScope_TerminateTask),
}

pub static V8InspectorImpl_EvaluateScope_TerminateTask_VTABLE: rt::Const<(
    rt::VTable<V8InspectorImpl_EvaluateScope_TerminateTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8InspectorImpl_EvaluateScope_TerminateTask_vtable {
        destroy: V8InspectorImpl_EvaluateScope_TerminateTask::dtor,
        delete: |p0| unsafe {
            V8InspectorImpl_EvaluateScope_TerminateTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: V8InspectorImpl_EvaluateScope_TerminateTask::Run,
    },
},));

impl V8InspectorImpl_EvaluateScope_TerminateTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8InspectorImpl_EvaluateScope_TerminateTask_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_CancelToken::dtor(&raw mut (*this).m_token);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut token: shared_ptr_CancelToken) -> Self {
        let _token = rt::guard(&raw mut token);
        let mut this = Self {
            base: Task::new(),
            m_isolate: isolate,
            m_token: shared_ptr_CancelToken::__Cr_new_shared_ptr_CancelToken_ref_985b0(&raw mut token),
        };
        this.base.vptr = &raw const V8InspectorImpl_EvaluateScope_TerminateTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        // CancelToken contains m_canceled bool which may be changed from main
        // thread, so lock mutex first.
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(*this).m_token.op_arrow()).m_mutex));
        if (*(*this).m_token.op_arrow()).m_canceled {
            return;
        }
        Isolate::TerminateExecution((*this).m_isolate);
    }
}

impl V8InspectorImpl_EvaluateScope {
    pub unsafe fn setTimeout(ret: *mut DispatchResponse, this: *mut Self, timeout: f64) {
        if Isolate::IsExecutionTerminating((*this).m_isolate) {
            {
                rt::temp!(t_1, string);
                string::ctor_0(t_1.p(), c"Execution was terminated".as_ptr(), rt::zeroed!(allocator_i8));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let p_2 = rt::operator_new(size_of::<V8InspectorImpl_EvaluateScope_CancelToken>())
            as *mut V8InspectorImpl_EvaluateScope_CancelToken;
        *p_2 = rt::zeroed!(V8InspectorImpl_EvaluateScope_CancelToken);
        V8InspectorImpl_EvaluateScope_CancelToken::ctor(p_2);
        shared_ptr_CancelToken::reset_CancelToken_0(&raw mut (*this).m_cancelToken, p_2);
        Platform::PostDelayedTaskOnWorkerThread(
            GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::new_TerminateTask_91c9(
                &mut rt::scoped(make_unique_TerminateTask_eea2((*this).m_isolate, (*this).m_cancelToken)).0,
            ),
            timeout,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2daee.p() }),
        );
        DispatchResponse::Success(ret);
    }
}

impl V8InspectorImpl {
    pub unsafe fn associateExceptionData(
        this: *mut Self,
        p1: Local_Context,
        exception: Local_Value,
        key: Local_Name,
        value: Local_Value,
    ) -> bool {
        if !Value::IsObject(Local_Value::op_arrow(&raw const exception)) {
            return false;
        }
        let mut context = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(&Self::exceptionMetaDataContext(this), &raw mut context) {
            return false;
        }
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, (*this).m_isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut contextScope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut contextScope, context);
        let _contextScope = rt::guard(&raw mut contextScope);
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        if (*this).m_exceptionMetaData.base.base.IsEmpty() {
            PersistentBase_EphemeronTable::Reset_EphemeronTable(
                &raw mut (*this).m_exceptionMetaData.base,
                (*this).m_isolate,
                &EphemeronTable::New((*this).m_isolate),
            );
        }
        let map = PersistentBase_EphemeronTable::Get(&raw const (*this).m_exceptionMetaData.base, (*this).m_isolate);
        let mut entry =
            EphemeronTable::Get(Local_EphemeronTable::op_arrow(&raw const map), (*this).m_isolate, exception);
        let mut object = Local_Object::new();
        if entry.IsEmpty() || !Value::IsObject(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&raw mut entry)))
        {
            object = Object::New_Local_Value(
                (*this).m_isolate,
                Local_Value::new_Primitive(Null((*this).m_isolate)),
                std::ptr::null_mut::<Local_Name>(),
                std::ptr::null_mut::<Local_Value>(),
                0,
            );
            PersistentBase_EphemeronTable::Reset_EphemeronTable(
                &raw mut (*this).m_exceptionMetaData.base,
                (*this).m_isolate,
                &EphemeronTable::Set(
                    Local_EphemeronTable::op_arrow(&raw const map),
                    (*this).m_isolate,
                    exception,
                    Local_Value::new_Object(object),
                ),
            );
        } else {
            object = MaybeLocal_Value::ToLocalChecked(&raw mut entry).As_Object();
        }
        rt::check!(
            Value::IsObject(Local_Object::op_arrow(&raw const object) as *const Value),
            V8_Fatal,
            c"object->IsObject()"
        );
        let result =
            Object::CreateDataProperty_Local_Name(Local_Object::op_arrow(&raw const object), context, key, value);
        result.FromMaybe(&false)
    }

    pub unsafe fn getAssociatedExceptionData(this: *mut Self, exception: Local_Value) -> MaybeLocal_Object {
        if !Value::IsObject(Local_Value::op_arrow(&raw const exception)) {
            return MaybeLocal_Object::new();
        }
        let mut scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut scope, (*this).m_isolate);
        let _scope = rt::guard(&raw mut scope);
        let mut context = Local_Context::new();
        if (*this).m_exceptionMetaData.base.base.IsEmpty()
            || !MaybeLocal_Context::ToLocal_Context(&Self::exceptionMetaDataContext(this), &raw mut context)
        {
            return MaybeLocal_Object::new();
        }
        let map = PersistentBase_EphemeronTable::Get(&raw const (*this).m_exceptionMetaData.base, (*this).m_isolate);
        let entry = EphemeronTable::Get(Local_EphemeronTable::op_arrow(&raw const map), (*this).m_isolate, exception);
        let mut object = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(&raw const entry, &raw mut object)
            || !Value::IsObject(Local_Value::op_arrow(&raw const object))
        {
            return MaybeLocal_Object::new();
        }
        MaybeLocal_Object::new_Object(EscapableHandleScope::Escape_Object(&raw mut scope, object.As_Object()))
    }

    pub unsafe fn getAssociatedExceptionDataForProtocol(
        this: *mut Self,
        exception: Local_Value,
    ) -> unique_ptr_DictionaryValue {
        let maybeData = Self::getAssociatedExceptionData(this, exception);
        let mut data = Local_Object::new();
        if !MaybeLocal_Object::ToLocal_Object(&raw const maybeData, &raw mut data) {
            return unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let mut context = Local_Context::new();
        if !MaybeLocal_Context::ToLocal_Context(&Self::exceptionMetaDataContext(this), &raw mut context) {
            return unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let mut tryCatch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut tryCatch, (*this).m_isolate);
        let _tryCatch = rt::guard(&raw mut tryCatch);
        let mut microtasksScope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasksScope, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasksScope = rt::guard(&raw mut microtasksScope);
        let mut contextScope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut contextScope, context);
        let _contextScope = rt::guard(&raw mut contextScope);
        let mut jsonObject = unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0();
        let _jsonObject = rt::guard(&raw mut jsonObject);
        {
            rt::temp!(t_1, DispatchResponse);
            objectToProtocolValue(t_1.p(), context, data, 2, &raw mut jsonObject);
            t_1.live()
        };
        _jsonObject.forget();
        jsonObject
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl {
    pub base: V8Inspector,
    pub m_isolate: *mut Isolate,
    pub m_client: *mut V8InspectorClient,
    pub m_debugger: unique_ptr_V8Debugger,
    pub m_regexContext: Global_Context,
    pub m_exceptionMetaDataContext: Global_Context,
    pub m_exceptionMetaData: Global_EphemeronTable,
    pub m_lastExceptionId: u32,
    pub m_lastContextId: i32,
    pub m_lastSessionId: i32,
    pub m_muteExceptionsMap: unordered_map_i32_i32,
    pub m_contexts: unordered_map_i32_e97c,
    // contextGroupId -> sessionId -> session
    pub m_sessions: unordered_map_i32_8315,
    // contextGroupId -> debugger barrier
    pub m_debuggerBarriers: unordered_map_i32_weak_ptr_V8DebuggerBarrier,
    pub m_consoleStorageMap: unordered_map_i32_8649,
    // Monotonically increasing counter used to tag each newly-created
    // V8ConsoleMessageStorage with a unique id. 64 bit should ensure this does
    // not realistically wrap around.
    pub m_nextConsoleStorageId: usize,
    pub m_contextIdToGroupIdMap: unordered_map_i32_i32,
    pub m_uniqueIdToContextId: map_pair_isize_isize_i32,
    pub m_console: BasicPersistent_V8Console_StrongPersistentPolicy,
    pub m_promiseHandlerTracker: PromiseHandlerTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_vtable {
    pub destroy: unsafe fn(*mut V8InspectorImpl),
    pub delete: unsafe fn(*mut V8InspectorImpl),
    pub contextCreated: unsafe fn(*mut V8InspectorImpl, *const V8ContextInfo),
    pub contextDestroyed: unsafe fn(*mut V8InspectorImpl, usize),
    pub resetContextGroup: unsafe fn(*mut V8InspectorImpl, i32),
    pub contextById: unsafe fn(*mut V8InspectorImpl, i32) -> MaybeLocal_Context,
    pub uniqueDebuggerId: unsafe fn(*mut V8InspectorImpl, i32) -> crate::include::v8_inspector::V8DebuggerId,
    pub isolateId: unsafe fn(*mut V8InspectorImpl) -> usize,
    pub idleStarted: unsafe fn(*mut V8InspectorImpl),
    pub idleFinished: unsafe fn(*mut V8InspectorImpl),
    pub asyncTaskScheduled: unsafe fn(*mut V8InspectorImpl, StringView, *mut rt::c_void, bool),
    pub asyncTaskCanceled: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub asyncTaskStarted: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub asyncTaskFinished: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub allAsyncTasksCanceled: unsafe fn(*mut V8InspectorImpl),
    pub storeCurrentStackTrace: unsafe fn(*mut V8InspectorImpl, StringView) -> V8StackTraceId,
    pub externalAsyncTaskStarted: unsafe fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub externalAsyncTaskFinished: unsafe fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub exceptionThrown:
        unsafe fn(*mut V8InspectorImpl, usize, StringView, usize, StringView, StringView, u32, u32, usize, i32) -> u32,
    pub exceptionRevoked: unsafe fn(*mut V8InspectorImpl, usize, u32, StringView),
    pub associateExceptionData: unsafe fn(*mut V8InspectorImpl, usize, usize, usize, usize) -> bool,
    pub connect: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8Inspector_Channel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
    ) -> unique_ptr_V8InspectorSession,
    pub connectShared: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8Inspector_Channel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
    ) -> shared_ptr_V8InspectorSession,
    pub connectShared_2: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8Inspector_ManagedChannel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
        *mut V8EmbedderState,
    ) -> shared_ptr_V8InspectorSession,
    pub createStackTrace: unsafe fn(*mut V8InspectorImpl, usize) -> unique_ptr_V8StackTrace,
    pub captureStackTrace: unsafe fn(*mut V8InspectorImpl, bool) -> unique_ptr_V8StackTrace,
}

pub static V8InspectorImpl_VTABLE: rt::Const<(rt::VTable<V8InspectorImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8InspectorImpl_vtable {
        destroy: V8InspectorImpl::dtor,
        delete: |p0| unsafe {
            V8InspectorImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        contextCreated: V8InspectorImpl::contextCreated,
        contextDestroyed: |p0, p1| unsafe { V8InspectorImpl::contextDestroyed(p0, rt::same_bytes(p1)) },
        resetContextGroup: V8InspectorImpl::resetContextGroup,
        contextById: V8InspectorImpl::contextById,
        uniqueDebuggerId: V8InspectorImpl::uniqueDebuggerId,
        isolateId: V8InspectorImpl::isolateId,
        idleStarted: V8InspectorImpl::idleStarted,
        idleFinished: V8InspectorImpl::idleFinished,
        asyncTaskScheduled: V8InspectorImpl::asyncTaskScheduled,
        asyncTaskCanceled: V8InspectorImpl::asyncTaskCanceled,
        asyncTaskStarted: V8InspectorImpl::asyncTaskStarted,
        asyncTaskFinished: V8InspectorImpl::asyncTaskFinished,
        allAsyncTasksCanceled: V8InspectorImpl::allAsyncTasksCanceled,
        storeCurrentStackTrace: V8InspectorImpl::storeCurrentStackTrace,
        externalAsyncTaskStarted: V8InspectorImpl::externalAsyncTaskStarted,
        externalAsyncTaskFinished: V8InspectorImpl::externalAsyncTaskFinished,
        exceptionThrown: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
            V8InspectorImpl::exceptionThrown(
                p0,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
                p7,
                rt::same_bytes(p8),
                p9,
            )
        },
        exceptionRevoked: |p0, p1, p2, p3| unsafe { V8InspectorImpl::exceptionRevoked(p0, rt::same_bytes(p1), p2, p3) },
        associateExceptionData: |p0, p1, p2, p3, p4| unsafe {
            V8InspectorImpl::associateExceptionData(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        connect: V8InspectorImpl::connect,
        connectShared: V8InspectorImpl::connectShared,
        connectShared_2: V8InspectorImpl::connectShared_ManagedChannel_ptr,
        createStackTrace: |p0, p1| unsafe { V8InspectorImpl::createStackTrace(p0, rt::same_bytes(p1)) },
        captureStackTrace: V8InspectorImpl::captureStackTrace,
    },
},));

impl V8InspectorImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn client(this: *mut Self) -> *mut V8InspectorClient { (*this).m_client }

    #[inline]
    pub unsafe fn debugger(this: *mut Self) -> *mut V8Debugger { (*this).m_debugger.get() }

    #[inline]
    pub unsafe fn promiseHandlerTracker(this: *mut Self) -> *mut PromiseHandlerTracker {
        &raw mut (*this).m_promiseHandlerTracker
    }

    #[inline]
    pub unsafe fn nextExceptionId(this: *mut Self) -> u32 {
        (*this).m_lastExceptionId = (*this).m_lastExceptionId.wrapping_add(1);
        (*this).m_lastExceptionId
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl_EvaluateScope {
    pub m_scope: *const InjectedScript_Scope,
    pub m_isolate: *mut Isolate,
    pub m_cancelToken: shared_ptr_CancelToken,
}

impl rt::Destroy for V8InspectorImpl_EvaluateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8InspectorImpl_EvaluateScope) { V8InspectorImpl_EvaluateScope::dtor(this) }
}
