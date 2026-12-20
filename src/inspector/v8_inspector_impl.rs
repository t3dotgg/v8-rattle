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

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::cppgc::allocation::{NewWithAllocationHandle, make_garbage_collected_ref};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    ClientTrustLevel, ManagedChannel, SessionPauseState, StringBuffer, StringView, V8ContextInfo, V8DebuggerId,
    V8EmbedderState, V8Inspector, V8InspectorChannel, V8InspectorClient, V8InspectorSession, V8StackTrace,
    V8StackTraceId,
};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, Isolate};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, Task, TaskPriority};
use crate::include::v8_primitive::{Name, String, null};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::map;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::hash_table::{HashNodeInspectedContext, HashNodeV8DebuggerBarrier, __hash_const_iterator, __hash_iterator};
use crate::lib::map::{
    MapI32Isize, MapIteratorV8InspectorSessionImpl, MapV8InspectorSessionImpl, __map_const_iterator,
    eq_tree_const_iterator, ne,
};
use crate::lib::memory::{
    NewWithIsolateAndToken, allocator, default_delete, make_shared_0_2, make_unique_with_args_ref, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr, weak_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_654_VALUE, SOURCE_LOCATION_IMPL_781_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::tree::{TreeConstIteratorIsize, TreeNodeI32Isize, TreeNodeV8InspectorSessionImpl};
use crate::lib::type_traits::CallWithArgs;
use crate::lib::unordered_map::{
    UnorderedMapI32I32, UnorderedMapI32Map, UnorderedMapI32UnorderedMapUniquePtr, UnorderedMapInspectedContext,
    UnorderedMapV8ConsoleMessageStorage, UnorderedMapV8DebuggerBarrier, __hash_map_const_iterator, __hash_map_iterator,
    eq, eq_hash_const_iterator,
};
use crate::lib::utility::{
    PairI32ConstI32UnorderedMap, PairI32ConstV8ConsoleMessageStorage, make_pair, make_pair_move, pair,
};
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::debug::debug_interface::{
    EphemeronTable, compile_inspector_script, get_current_platform, get_isolate_id, get_next_random_int64,
    set_console_delegate, set_inspector, set_isolate_id,
};
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::inspector::v8_debugger_id;
use crate::src::inspector::injected_script::{InjectedScriptScope, PromiseHandlerTracker};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_string16, to_v8_string};
use crate::src::inspector::v8_console::V8Console;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_inspector_session_impl::{KeepSessionAliveScope, V8InspectorSessionImpl};
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::object_to_protocol_value;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::{CanContainMixins, make_garbage_collected_2};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl {
    pub base: V8Inspector,
    pub m_isolate: *mut Isolate,
    pub m_client: *mut V8InspectorClient,
    pub m_debugger: unique_ptr<V8Debugger, default_delete<V8Debugger>>,
    pub m_regex_context: Global<Context>,
    pub m_exception_meta_data_context: Global<Context>,
    pub m_exception_meta_data: Global<EphemeronTable>,
    pub m_last_exception_id: u32,
    pub m_last_context_id: i32,
    pub m_last_session_id: i32,
    pub m_mute_exceptions_map: UnorderedMapI32I32,
    pub m_contexts: UnorderedMapI32UnorderedMapUniquePtr,
    /// contextGroupId -> sessionId -> session
    pub m_sessions: UnorderedMapI32Map,
    /// contextGroupId -> debugger barrier
    pub m_debugger_barriers: UnorderedMapV8DebuggerBarrier,
    pub m_console_storage_map: UnorderedMapV8ConsoleMessageStorage,
    /// Monotonically increasing counter used to tag each newly-created
    /// V8ConsoleMessageStorage with a unique id. 64 bit should ensure this does
    /// not realistically wrap around.
    pub m_next_console_storage_id: usize,
    pub m_context_id_to_group_id_map: UnorderedMapI32I32,
    pub m_unique_id_to_context_id: MapI32Isize,
    pub m_console: BasicPersistent<V8Console, StrongPersistentPolicy>,
    pub m_promise_handler_tracker: PromiseHandlerTracker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScope {
    pub m_scope: *const InjectedScriptScope,
    pub m_isolate: *mut Isolate,
    pub m_cancel_token: shared_ptr<CancelToken>,
}

impl rt::Destroy for EvaluateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateScope) { EvaluateScope::destroy(this) }
}

impl V8InspectorImpl {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8InspectorImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn client(this: *mut Self) -> *mut V8InspectorClient { (*this).m_client }

    #[inline]
    pub unsafe fn debugger(this: *mut Self) -> *mut V8Debugger { (*this).m_debugger.get() }

    #[inline]
    pub unsafe fn promise_handler_tracker(this: *mut Self) -> *mut PromiseHandlerTracker {
        &raw mut (*this).m_promise_handler_tracker
    }

    #[inline]
    pub unsafe fn next_exception_id(this: *mut Self) -> u32 {
        (*this).m_last_exception_id = (*this).m_last_exception_id.wrapping_add(1);
        (*this).m_last_exception_id
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImplVtable {
    pub destroy: unsafe fn(*mut V8InspectorImpl),
    pub delete: unsafe fn(*mut V8InspectorImpl),
    pub context_created: unsafe fn(*mut V8InspectorImpl, *const V8ContextInfo),
    pub context_destroyed: unsafe fn(*mut V8InspectorImpl, usize),
    pub reset_context_group: unsafe fn(*mut V8InspectorImpl, i32),
    pub context_by_id: unsafe fn(*mut V8InspectorImpl, i32) -> MaybeLocal<Context>,
    pub unique_debugger_id: unsafe fn(*mut V8InspectorImpl, i32) -> V8DebuggerId,
    pub isolate_id: unsafe fn(*mut V8InspectorImpl) -> usize,
    pub idle_started: unsafe fn(*mut V8InspectorImpl),
    pub idle_finished: unsafe fn(*mut V8InspectorImpl),
    pub async_task_scheduled: unsafe fn(*mut V8InspectorImpl, StringView, *mut rt::c_void, bool),
    pub async_task_canceled: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_started: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_finished: unsafe fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub all_async_tasks_canceled: unsafe fn(*mut V8InspectorImpl),
    pub store_current_stack_trace: unsafe fn(*mut V8InspectorImpl, StringView) -> V8StackTraceId,
    pub external_async_task_started: unsafe fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub external_async_task_finished: unsafe fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub exception_thrown:
        unsafe fn(*mut V8InspectorImpl, usize, StringView, usize, StringView, StringView, u32, u32, usize, i32) -> u32,
    pub exception_revoked: unsafe fn(*mut V8InspectorImpl, usize, u32, StringView),
    pub associate_exception_data: unsafe fn(*mut V8InspectorImpl, usize, usize, usize, usize) -> bool,
    pub connect: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>,
    pub connect_shared: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> shared_ptr<V8InspectorSession>,
    pub connect_shared_2: unsafe fn(
        *mut V8InspectorImpl,
        i32,
        *mut ManagedChannel,
        StringView,
        u32,
        u32,
        *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession>,
    pub create_stack_trace:
        unsafe fn(*mut V8InspectorImpl, usize) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
    pub capture_stack_trace:
        unsafe fn(*mut V8InspectorImpl, bool) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_IMPL_VTABLE: rt::Const<(rt::VTable<V8InspectorImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8InspectorImplVtable {
        destroy: V8InspectorImpl::destroy,
        delete: |p0| unsafe {
            V8InspectorImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        context_created: V8InspectorImpl::context_created,
        context_destroyed: |p0, p1| unsafe { V8InspectorImpl::context_destroyed(p0, rt::same_bytes(p1)) },
        reset_context_group: V8InspectorImpl::reset_context_group,
        context_by_id: V8InspectorImpl::context_by_id,
        unique_debugger_id: V8InspectorImpl::unique_debugger_id,
        isolate_id: V8InspectorImpl::isolate_id,
        idle_started: V8InspectorImpl::idle_started,
        idle_finished: V8InspectorImpl::idle_finished,
        async_task_scheduled: V8InspectorImpl::async_task_scheduled,
        async_task_canceled: V8InspectorImpl::async_task_canceled,
        async_task_started: V8InspectorImpl::async_task_started,
        async_task_finished: V8InspectorImpl::async_task_finished,
        all_async_tasks_canceled: V8InspectorImpl::all_async_tasks_canceled,
        store_current_stack_trace: V8InspectorImpl::store_current_stack_trace,
        external_async_task_started: V8InspectorImpl::external_async_task_started,
        external_async_task_finished: V8InspectorImpl::external_async_task_finished,
        exception_thrown: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
            V8InspectorImpl::exception_thrown(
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
        exception_revoked: |p0, p1, p2, p3| unsafe {
            V8InspectorImpl::exception_revoked(p0, rt::same_bytes(p1), p2, p3)
        },
        associate_exception_data: |p0, p1, p2, p3, p4| unsafe {
            V8InspectorImpl::associate_exception_data(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        connect: |p0, p1, p2, p3, p4, p5| unsafe {
            V8InspectorImpl::connect(p0, p1, p2, p3, ClientTrustLevel::from_raw(p4), SessionPauseState::from_raw(p5))
        },
        connect_shared: |p0, p1, p2, p3, p4, p5| unsafe {
            V8InspectorImpl::connect_shared(
                p0,
                p1,
                p2,
                p3,
                ClientTrustLevel::from_raw(p4),
                SessionPauseState::from_raw(p5),
            )
        },
        connect_shared_2: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            V8InspectorImpl::connect_shared_managed_channel(
                p0,
                p1,
                p2,
                p3,
                ClientTrustLevel::from_raw(p4),
                SessionPauseState::from_raw(p5),
                p6,
            )
        },
        create_stack_trace: |p0, p1| unsafe { V8InspectorImpl::create_stack_trace(p0, rt::same_bytes(p1)) },
        capture_stack_trace: V8InspectorImpl::capture_stack_trace,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8InspectorImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl V8Inspector {
    pub unsafe fn create(
        isolate: *mut Isolate,
        client: *mut V8InspectorClient,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<V8InspectorImpl>()) as *mut V8InspectorImpl;
        V8InspectorImpl::construct(p, isolate, client);
        unique_ptr::with_p(p as *mut Self)
    }
}

impl V8InspectorImpl {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, client: *mut V8InspectorClient) {
        *(this as *mut V8Inspector) = V8Inspector::new();
        (*this).base.vptr = rt::table!(V8_INSPECTOR_IMPL_VTABLE);
        (*this).m_isolate = isolate;
        (*this).m_client = client;
        let p = rt::operator_new(size_of::<V8Debugger>()) as *mut V8Debugger;
        V8Debugger::construct(p, isolate, this);
        (*this).m_debugger = unique_ptr::<V8Debugger, default_delete<V8Debugger>>::with_p(p);
        (*this).m_regex_context = Global::<Context>::new();
        (*this).m_exception_meta_data_context = Global::<Context>::new();
        (*this).m_exception_meta_data = Global::<EphemeronTable>::new();
        (*this).m_last_exception_id = 0;
        (*this).m_last_context_id = 0;
        (*this).m_last_session_id = 0;
        (*this).m_mute_exceptions_map = UnorderedMapI32I32::new();
        (*this).m_contexts = UnorderedMapI32UnorderedMapUniquePtr::new();
        (*this).m_sessions = UnorderedMapI32Map::new();
        (*this).m_debugger_barriers = UnorderedMapV8DebuggerBarrier::new();
        (*this).m_console_storage_map = UnorderedMapV8ConsoleMessageStorage::new();
        (*this).m_next_console_storage_id = 1;
        (*this).m_context_id_to_group_id_map = UnorderedMapI32I32::new();
        MapI32Isize::construct(&raw mut (*this).m_unique_id_to_context_id);
        (*this).m_console =
            BasicPersistent::<V8Console, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p(),
            }));
        PromiseHandlerTracker::construct(&raw mut (*this).m_promise_handler_tracker);
        set_inspector((*this).m_isolate, this as *mut V8Inspector);
        set_console_delegate((*this).m_isolate, Self::console(this) as *mut ConsoleDelegate);
        set_isolate_id((*this).m_isolate, Self::generate_unique_id(this) as usize);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_INSPECTOR_IMPL_VTABLE);
        set_inspector((*this).m_isolate, std::ptr::null_mut::<V8Inspector>());
        set_console_delegate((*this).m_isolate, std::ptr::null_mut::<ConsoleDelegate>());
        if BasicPersistent::<V8Console, StrongPersistentPolicy>::to_bool(&raw const (*this).m_console) {
            V8Console::clear_inspector(BasicPersistent::<V8Console, StrongPersistentPolicy>::arrow(
                &raw const (*this).m_console,
            ));
        }
        PromiseHandlerTracker::destroy(&raw mut (*this).m_promise_handler_tracker);
        BasicPersistent::<V8Console, StrongPersistentPolicy>::destroy(&raw mut (*this).m_console);
        MapI32Isize::destroy_2::<allocator<TreeNodeI32Isize>>(&raw mut (*this).m_unique_id_to_context_id);
        UnorderedMapI32I32::destroy(&raw mut (*this).m_context_id_to_group_id_map);
        UnorderedMapV8ConsoleMessageStorage::destroy_4(&raw mut (*this).m_console_storage_map);
        UnorderedMapV8DebuggerBarrier::destroy_2(&raw mut (*this).m_debugger_barriers);
        UnorderedMapI32Map::destroy_i32_map(&raw mut (*this).m_sessions);
        UnorderedMapI32UnorderedMapUniquePtr::destroy_4(&raw mut (*this).m_contexts);
        UnorderedMapI32I32::destroy(&raw mut (*this).m_mute_exceptions_map);
        Global::<EphemeronTable>::destroy(&raw mut (*this).m_exception_meta_data);
        Global::<Context>::destroy(&raw mut (*this).m_exception_meta_data_context);
        Global::<Context>::destroy(&raw mut (*this).m_regex_context);
        unique_ptr::<V8Debugger, default_delete<V8Debugger>>::destroy::<(), (), ()>(&raw mut (*this).m_debugger);
        V8Inspector::destroy(this as *mut V8Inspector);
    }

    pub unsafe fn context_group_id(this: *const Self, context: Local<Context>) -> i32 {
        Self::context_group_id_i32(this, InspectedContext::context_id_with_context(context))
    }

    pub unsafe fn context_group_id_i32(this: *const Self, context_id: i32) -> i32 {
        let it = UnorderedMapI32I32::find_i32(&raw const (*this).m_context_id_to_group_id_map, &raw const context_id);
        if !eq_hash_const_iterator::<i32, i32>(
            it,
            UnorderedMapI32I32::end(&raw const (*this).m_context_id_to_group_id_map),
        ) {
            (*it.arrow()).second
        } else {
            0
        }
    }

    pub unsafe fn resolve_unique_context_id(this: *const Self, unique_id: v8_debugger_id::V8DebuggerId) -> i32 {
        let it = MapI32Isize::find(
            &raw const (*this).m_unique_id_to_context_id,
            &v8_debugger_id::V8DebuggerId::pair(&raw const unique_id),
        );
        if eq_tree_const_iterator::<pair<isize, isize>, i32, TreeNodeI32Isize>(
            it,
            MapI32Isize::end(&raw const (*this).m_unique_id_to_context_id),
        ) {
            0
        } else {
            (*__map_const_iterator::<TreeConstIteratorIsize>::arrow(&raw const it)).second
        }
    }

    pub unsafe fn compile_and_run_internal_script(
        this: *mut Self,
        context: Local<Context>,
        source: Local<String>,
    ) -> MaybeLocal<Value> {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct((*this).m_isolate));
        let mut unbound_script = Local::<UnboundScript>::new();
        if !MaybeLocal::<UnboundScript>::to_local(
            &compile_inspector_script((*this).m_isolate, source),
            &raw mut unbound_script,
        ) {
            return MaybeLocal::new();
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        Script::run(
            Local::<Script>::arrow(&UnboundScript::bind_to_current_context(Local::<UnboundScript>::arrow(
                &raw const unbound_script,
            ))),
            context,
        )
    }

    pub unsafe fn compile_script(
        this: *mut Self,
        context: Local<Context>,
        code: *const String16,
        file_name: *const String16,
    ) -> MaybeLocal<Script> {
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(to_v8_string((*this).m_isolate, file_name)),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                to_v8_string((*this).m_isolate, code),
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        ScriptCompiler::compile(
            context,
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        )
    }

    pub unsafe fn mute_exceptions(this: *mut Self, context_group_id: i32) {
        let p = UnorderedMapI32I32::index_copy_i32(&raw mut (*this).m_mute_exceptions_map, &raw const context_group_id);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn unmute_exceptions(this: *mut Self, context_group_id: i32) {
        let p = UnorderedMapI32I32::index_copy_i32(&raw mut (*this).m_mute_exceptions_map, &raw const context_group_id);
        *p = (*p).wrapping_sub(1);
    }

    pub unsafe fn ensure_console_message_storage(
        this: *mut Self,
        context_group_id: i32,
    ) -> *mut V8ConsoleMessageStorage {
        let mut storage_it = UnorderedMapV8ConsoleMessageStorage::find_mut_i32(
            &raw mut (*this).m_console_storage_map,
            &raw const context_group_id,
        );
        if eq::<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>(
            storage_it,
            UnorderedMapV8ConsoleMessageStorage::end_mut(&raw mut (*this).m_console_storage_map),
        ) {
            {
                rt::temp!(t, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>);
                rt::temp!(t_2, PairI32ConstV8ConsoleMessageStorage);
                let p = rt::operator_new(size_of::<V8ConsoleMessageStorage>()) as *mut V8ConsoleMessageStorage;
                V8ConsoleMessageStorage::construct(p, this, context_group_id, {
                    let v = (*this).m_next_console_storage_id;
                    (*this).m_next_console_storage_id = v.wrapping_add(1);
                    v
                });
                *t.p() = unique_ptr::<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>::with_p(p);
                let a = t.live();
                *t_2.p() = make_pair_move::<
                    i32,
                    unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>,
                >(context_group_id, a);
                storage_it = UnorderedMapV8ConsoleMessageStorage::insert_x_i32_pair(
                    &raw mut (*this).m_console_storage_map,
                    t_2.live(),
                )
                .first;
            }
        }
        (*storage_it.arrow()).second.get()
    }

    pub unsafe fn console_message_storage(this: *mut Self, context_group_id: i32) -> *mut V8ConsoleMessageStorage {
        let storage_it = UnorderedMapV8ConsoleMessageStorage::find_mut_i32(
            &raw mut (*this).m_console_storage_map,
            &raw const context_group_id,
        );
        if eq::<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>(
            storage_it,
            UnorderedMapV8ConsoleMessageStorage::end_mut(&raw mut (*this).m_console_storage_map),
        ) {
            return std::ptr::null_mut::<V8ConsoleMessageStorage>();
        }
        (*storage_it.arrow()).second.get()
    }

    pub unsafe fn has_console_message_storage(this: *mut Self, context_group_id: i32) -> bool {
        let storage_it = UnorderedMapV8ConsoleMessageStorage::find_mut_i32(
            &raw mut (*this).m_console_storage_map,
            &raw const context_group_id,
        );
        !eq::<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>(
            storage_it,
            UnorderedMapV8ConsoleMessageStorage::end_mut(&raw mut (*this).m_console_storage_map),
        )
    }

    pub unsafe fn create_stack_trace(
        this: *mut Self,
        stack_trace: Local<StackTrace>,
    ) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr::<
            unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
            V8StackTraceImpl,
        >(&mut rt::scoped(V8Debugger::create_stack_trace((*this).m_debugger.arrow(), stack_trace)).0)
    }
}

/// Wrapper to make Channel look like a ManagedChannel so we can just use
/// ManagedChannel in V8InspectorSessionImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapper {
    pub base: ManagedChannel,
    pub channel: *mut V8InspectorChannel,
}

impl ChannelWrapper {
    #[inline]
    pub unsafe fn new(channel: *mut V8InspectorChannel) -> Self {
        let mut this = Self { base: ManagedChannel::new(), channel };
        this.base.vptr = rt::table!(CHANNEL_WRAPPER_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const ChannelWrapperVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ManagedChannel::destroy(this as *mut ManagedChannel); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        V8InspectorChannel::send_response(
            (*this).channel,
            call_id,
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn send_notification(
        this: *mut Self,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        V8InspectorChannel::send_notification(
            (*this).channel,
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        V8InspectorChannel::flush_protocol_notifications((*this).channel);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapperVtable {
    pub destroy: unsafe fn(*mut ChannelWrapper),
    pub delete: unsafe fn(*mut ChannelWrapper),
    pub send_response: unsafe fn(*mut ChannelWrapper, i32, usize),
    pub send_notification: unsafe fn(*mut ChannelWrapper, usize),
    pub flush_protocol_notifications: unsafe fn(*mut ChannelWrapper),
    pub trace: unsafe fn(*const ChannelWrapper, *mut Visitor),
}

#[cfg(not(feature = "libv8.so"))]
pub static CHANNEL_WRAPPER_VTABLE: rt::Const<(rt::VTable<ChannelWrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ChannelWrapperVtable {
        destroy: ChannelWrapper::destroy,
        delete: |p0| unsafe {
            ChannelWrapper::destroy(p0);
            GarbageCollected::<ManagedChannel>::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| unsafe { ChannelWrapper::send_response(p0, p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { ChannelWrapper::send_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: ChannelWrapper::flush_protocol_notifications,
        trace: |p0, p1| unsafe { ManagedChannel::trace(p0 as *const ManagedChannel, p1) },
    },
},));

rt::forward!(ChannelWrapper as NewWithAllocationHandle<*mut V8InspectorChannel>: new(channel: *mut V8InspectorChannel) -> Self = Self::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(ChannelWrapper as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

impl V8InspectorImpl {
    /// V8Inspector implementation.
    pub unsafe fn connect(
        this: *mut Self,
        context_group_id: i32,
        mut channel: *mut V8InspectorChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
    ) -> unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
        let wrapped_channel = make_garbage_collected_ref::<*mut V8InspectorChannel, ChannelWrapper>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).m_isolate)),
            &raw mut channel,
        );
        unique_ptr::with_p(Self::connect_impl(
            this,
            context_group_id,
            wrapped_channel as *mut ManagedChannel,
            state,
            client_trust_level,
            pause_state,
            &mut rt::scoped(V8EmbedderState::new()).0,
        ) as *mut V8InspectorSession)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn connect_shared(
        this: *mut Self,
        context_group_id: i32,
        mut channel: *mut V8InspectorChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
    ) -> shared_ptr<V8InspectorSession> {
        let wrapped_channel = make_garbage_collected_ref::<*mut V8InspectorChannel, ChannelWrapper>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).m_isolate)),
            &raw mut channel,
        );
        Self::connect_shared_managed_channel(
            this,
            context_group_id,
            wrapped_channel as *mut ManagedChannel,
            state,
            client_trust_level,
            pause_state,
            &mut rt::scoped(V8EmbedderState::new()).0,
        )
    }

    pub unsafe fn connect_shared_managed_channel(
        this: *mut Self,
        context_group_id: i32,
        channel: *mut ManagedChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        embedder_state: *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession> {
        rt::scoped!(
            shared_ptr<V8InspectorSessionImpl>,
            session = <shared_ptr<V8InspectorSessionImpl>>::with_p::<
                unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>,
                V8InspectorSessionImpl,
                shared_ptr_shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
            >(Self::connect_impl(
                this,
                context_group_id,
                channel,
                state,
                client_trust_level,
                pause_state,
                &mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0
            ))
        );
        // TODO(crbug.com/40071155): Move to V8InspectorSessionImpl::create once the
        // unique_ptr version is no longer required.
        V8InspectorSessionImpl::set_weak_this(
            session.arrow(),
            weak_ptr::<V8InspectorSessionImpl>::from_shared_ptr(session),
        );
        <shared_ptr<V8InspectorSession>>::from_shared_ptr::<V8InspectorSessionImpl>(&raw mut session)
    }

    pub unsafe fn connect_impl(
        this: *mut Self,
        context_group_id: i32,
        channel: *mut ManagedChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut V8InspectorSessionImpl {
        (*this).m_last_session_id = (*this).m_last_session_id.wrapping_add(1);
        let session_id = (*this).m_last_session_id;
        rt::scoped!(shared_ptr<V8DebuggerBarrier>, debugger_barrier = <shared_ptr<V8DebuggerBarrier>>::new());
        if matches!(pause_state, SessionPauseState::WaitingForDebugger) {
            let it = UnorderedMapV8DebuggerBarrier::find_mut(
                &raw mut (*this).m_debugger_barriers,
                &raw const context_group_id,
            );
            if !eq::<i32, weak_ptr<V8DebuggerBarrier>>(
                it,
                UnorderedMapV8DebuggerBarrier::end_mut(&raw mut (*this).m_debugger_barriers),
            ) {
                // Note this will be empty in case a pre-existent barrier is already
                // released. This is by design, as a released throttle is no longer
                // efficient.
                <shared_ptr<V8DebuggerBarrier>>::assign_move(
                    &raw mut debugger_barrier,
                    &mut rt::scoped(weak_ptr::<V8DebuggerBarrier>::lock(&raw const (*it.arrow()).second)).0,
                );
            } else {
                <shared_ptr<V8DebuggerBarrier>>::assign_move(
                    &raw mut debugger_barrier,
                    &mut rt::scoped(make_shared_0_2::<
                        *mut V8InspectorClient,
                        i32,
                        V8DebuggerBarrier,
                        *mut *mut V8InspectorClient,
                        *mut i32,
                    >((*this).m_client, context_group_id))
                    .0,
                );
                UnorderedMapV8DebuggerBarrier::insert_hash_value_type(&raw mut (*this).m_debugger_barriers, __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeV8DebuggerBarrier>>::from___hash_value_type_hash_iterator(it), &mut rt::scoped(pair::<i32, weak_ptr<V8DebuggerBarrier>>::with_u1_ref_ref_3::<shared_ptr<V8DebuggerBarrier>, V8DebuggerBarrier>(context_group_id, debugger_barrier)).0);
            }
        }
        let session = V8InspectorSessionImpl::create(
            this,
            context_group_id,
            session_id,
            channel,
            state,
            client_trust_level,
            <shared_ptr<V8DebuggerBarrier>>::new_move(&raw mut debugger_barrier),
            &mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0,
        );
        *MapV8InspectorSessionImpl::index_copy_2(
            UnorderedMapI32Map::index_copy_2(&raw mut (*this).m_sessions, &raw const context_group_id),
            &raw const session_id,
        ) = session;
        V8InspectorSessionImpl::restore(session, state);
        session
    }

    pub unsafe fn disconnect(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        let map = UnorderedMapI32Map::index(
            &raw mut (*this).m_sessions,
            &mut V8InspectorSessionImpl::context_group_id(session),
        );
        MapV8InspectorSessionImpl::erase_k_2::<allocator<TreeNodeV8InspectorSessionImpl>>(
            map,
            &V8InspectorSessionImpl::session_id(session),
        );
        if MapV8InspectorSessionImpl::empty(map) {
            UnorderedMapI32Map::erase_k(
                &raw mut (*this).m_sessions,
                &V8InspectorSessionImpl::context_group_id(session),
            );
            UnorderedMapV8DebuggerBarrier::erase_k(
                &raw mut (*this).m_debugger_barriers,
                &V8InspectorSessionImpl::context_group_id(session),
            );
        }
    }

    pub unsafe fn get_context_with_context_id(
        this: *const Self,
        group_id: i32,
        context_id: i32,
    ) -> shared_ptr<InspectedContext> {
        if group_id == 0 || context_id == 0 {
            return <shared_ptr<InspectedContext>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let context_group_it =
            UnorderedMapI32UnorderedMapUniquePtr::find_i32(&raw const (*this).m_contexts, &raw const group_id);
        if eq_hash_const_iterator::<
            i32,
            unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
        >(context_group_it, UnorderedMapI32UnorderedMapUniquePtr::end(&raw const (*this).m_contexts))
        {
            return <shared_ptr<InspectedContext>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let context_it =
            UnorderedMapInspectedContext::find_mut((*context_group_it.arrow()).second.arrow(), &raw const context_id);
        if eq::<i32, shared_ptr<InspectedContext>>(
            context_it,
            UnorderedMapInspectedContext::end_mut((*context_group_it.arrow()).second.arrow()),
        ) {
            return <shared_ptr<InspectedContext>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        <shared_ptr<InspectedContext>>::new_copy((*context_it.arrow()).second)
    }

    pub unsafe fn get_context(this: *const Self, context_id: i32) -> shared_ptr<InspectedContext> {
        Self::get_context_with_context_id(this, Self::context_group_id_i32(this, context_id), context_id)
    }

    pub unsafe fn context_by_id(this: *mut Self, context_id: i32) -> MaybeLocal<Context> {
        rt::scoped!(shared_ptr<InspectedContext>, context = Self::get_context(this, context_id));
        if context.to_bool() {
            MaybeLocal::<Context>::from_local(InspectedContext::context(context.arrow()))
        } else {
            MaybeLocal::<Context>::new()
        }
    }

    pub unsafe fn unique_debugger_id(this: *mut Self, context_id: i32) -> V8DebuggerId {
        rt::scoped!(shared_ptr<InspectedContext>, context = Self::get_context(this, context_id));
        let mut unique_id = v8_debugger_id::V8DebuggerId::new();
        if context.to_bool() {
            unique_id = V8Debugger::debugger_id_for(
                (*this).m_debugger.arrow(),
                InspectedContext::context_group_id(context.arrow()),
            );
        }
        unique_id.to_v8_debugger_id()
    }

    pub unsafe fn isolate_id(this: *mut Self) -> usize { get_isolate_id((*this).m_isolate) }

    pub unsafe fn context_created(this: *mut Self, info: *const V8ContextInfo) {
        (*this).m_last_context_id = (*this).m_last_context_id.wrapping_add(1);
        let context_id = (*this).m_last_context_id;
        let p = rt::operator_new(size_of::<InspectedContext>()) as *mut InspectedContext;
        InspectedContext::construct(p, this, info, context_id);
        let mut context = p;
        *UnorderedMapI32I32::index_copy_i32(&raw mut (*this).m_context_id_to_group_id_map, &raw const context_id) =
            (*info).context_group_id;
        MapI32Isize::insert_pair(
            &raw mut (*this).m_unique_id_to_context_id,
            &mut make_pair::<pair<isize, isize>, i32>(
                v8_debugger_id::V8DebuggerId::pair(&InspectedContext::unique_id(context)),
                context_id,
            ),
        );
        let mut context_it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_i32(
            &raw mut (*this).m_contexts,
            &raw const (*info).context_group_id,
        );
        if eq::<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>(
            context_it,
            UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts),
        ) {
            {
                rt::temp!(t, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>);
                rt::temp!(t_2, PairI32ConstI32UnorderedMap);
                let p_2 = &raw const (*info).context_group_id;
                *t.p() =
                    unique_ptr::<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>::with_p(
                        rt::new_at(
                            rt::operator_new(size_of::<UnorderedMapInspectedContext>())
                                as *mut UnorderedMapInspectedContext,
                            UnorderedMapInspectedContext::new(),
                        ),
                    );
                let a = t.live();
                *t_2.p() = make_pair_move::<
                    i32,
                    unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
                >(*p_2, a);
                context_it =
                    UnorderedMapI32UnorderedMapUniquePtr::insert_x_i32_pair(&raw mut (*this).m_contexts, t_2.live())
                        .first;
            }
        }
        let context_by_id = &raw const (*context_it.arrow()).second;
        <shared_ptr<InspectedContext>>::reset_with_p(
            UnorderedMapInspectedContext::index_copy((*context_by_id).deref(), &raw const context_id),
            context,
        );
        let context_group_id = (*info).context_group_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ContextCreatedClosure>(
                t.p(),
                ContextCreatedClosure { this_: this, context_group_id, context_id, context: &raw mut context },
            );
            Self::for_each_session(this, context_group_id, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCreatedClosure {
    pub this_: *mut V8InspectorImpl,
    pub context_group_id: i32,
    pub context_id: i32,
    pub context: *mut *mut InspectedContext,
}

impl ContextCreatedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
            (*this).this_,
            (*this).context_group_id,
            (*this).context_id,
        ))
        .0
        .to_bool()
        {
            return;
        }
        V8RuntimeAgentImpl::add_bindings(V8InspectorSessionImpl::runtime_agent(session), *(*this).context);
        if !rt::scoped(V8InspectorImpl::get_context_with_context_id(
            (*this).this_,
            (*this).context_group_id,
            (*this).context_id,
        ))
        .0
        .to_bool()
        {
            return;
        }
        V8RuntimeAgentImpl::report_execution_context_created(
            V8InspectorSessionImpl::runtime_agent(session),
            *(*this).context,
        );
    }
}

rt::forward!(ContextCreatedClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8InspectorImpl {
    pub unsafe fn context_destroyed(this: *mut Self, context: Local<Context>) {
        let context_id = InspectedContext::context_id_with_context(context);
        let group_id = Self::context_group_id(this, context);
        Self::context_collected(this, group_id, context_id);
    }

    pub unsafe fn context_collected(this: *mut Self, group_id: i32, context_id: i32) {
        UnorderedMapI32I32::erase_k_i32(&raw mut (*this).m_context_id_to_group_id_map, &raw const context_id);
        let storage_it = UnorderedMapV8ConsoleMessageStorage::find_mut_i32(
            &raw mut (*this).m_console_storage_map,
            &raw const group_id,
        );
        if !eq::<i32, unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>>(
            storage_it,
            UnorderedMapV8ConsoleMessageStorage::end_mut(&raw mut (*this).m_console_storage_map),
        ) {
            V8ConsoleMessageStorage::context_destroyed((*storage_it.arrow()).second.arrow(), context_id);
        }
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = Self::get_context_with_context_id(this, group_id, context_id)
        );
        if !inspected_context.to_bool() {
            return;
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ContextCollectedClosure>(
                t.p(),
                ContextCollectedClosure { inspected_context: &raw mut inspected_context },
            );
            Self::for_each_session(this, group_id, t.live());
        }
        Self::discard_inspected_context(this, group_id, context_id);
        PromiseHandlerTracker::make_weak_for_context(&raw mut (*this).m_promise_handler_tracker, context_id);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCollectedClosure {
    pub inspected_context: *mut shared_ptr<InspectedContext>,
}

impl ContextCollectedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8RuntimeAgentImpl::report_execution_context_destroyed(
            V8InspectorSessionImpl::runtime_agent(session),
            (*(*this).inspected_context).get(),
        );
    }
}

rt::forward!(ContextCollectedClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8InspectorImpl {
    pub unsafe fn reset_context_group(this: *mut Self, context_group_id: i32) {
        UnorderedMapV8ConsoleMessageStorage::erase_k_i32(
            &raw mut (*this).m_console_storage_map,
            &raw const context_group_id,
        );
        UnorderedMapI32I32::erase_k_i32(&raw mut (*this).m_mute_exceptions_map, &raw const context_group_id);
        let contexts_it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_i32(
            &raw mut (*this).m_contexts,
            &raw const context_group_id,
        );
        // Context might have been removed already by discardContextScript()
        if !eq::<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>(
            contexts_it,
            UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts),
        ) {
            let range = (*contexts_it.arrow()).second.deref();
            let mut begin = UnorderedMapInspectedContext::begin_mut(range);
            let end = UnorderedMapInspectedContext::end_mut(range);
            while !eq::<i32, shared_ptr<InspectedContext>>(begin, end) {
                let map_entry = begin.deref() as *const pair<i32, shared_ptr<InspectedContext>>;
                MapI32Isize::erase_k::<allocator<TreeNodeI32Isize>>(
                    &raw mut (*this).m_unique_id_to_context_id,
                    &v8_debugger_id::V8DebuggerId::pair(&InspectedContext::unique_id((*map_entry).second.arrow())),
                );
                __hash_map_iterator::<__hash_iterator<*mut HashNodeInspectedContext>>::inc(&raw mut begin);
            }
            UnorderedMapI32UnorderedMapUniquePtr::erase(&raw mut (*this).m_contexts, contexts_it);
        }
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<
                V8InspectorImplResetContextGroupClosure,
            >(t.p(), V8InspectorImplResetContextGroupClosure { _empty: 0 });
            Self::for_each_session(this, context_group_id, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImplResetContextGroupClosure {
    pub _empty: u8,
}

impl V8InspectorImplResetContextGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        V8InspectorSessionImpl::reset(session);
    }
}

rt::forward!(V8InspectorImplResetContextGroupClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8InspectorImpl {
    pub unsafe fn idle_started(this: *mut Self) { Isolate::set_idle((*this).m_isolate, true); }

    pub unsafe fn idle_finished(this: *mut Self) { Isolate::set_idle((*this).m_isolate, false); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn exception_thrown(
        this: *mut Self,
        context: Local<Context>,
        message: StringView,
        exception: Local<Value>,
        detailed_message: StringView,
        url: StringView,
        line_number: u32,
        column_number: u32,
        mut stack_trace: unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
        script_id: i32,
    ) -> u32 {
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let group_id = Self::context_group_id(this, context);
        if group_id == 0
            || *UnorderedMapI32I32::index_copy_i32(&raw mut (*this).m_mute_exceptions_map, &raw const group_id) != 0
        {
            return 0;
        }
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace_impl = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::with_p(unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::release(&raw mut stack_trace) as *mut V8StackTraceImpl));
        let exception_id = Self::next_exception_id(this);
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            V8ConsoleMessage::create_for_exception(V8InspectorClient::dyn_current_time_ms((*this).m_client), {
                to_string16(t.p(), &raw const detailed_message);
                t.live()
            }, {
                to_string16(t_2.p(), &raw const url);
                t_2.live()
            }, line_number, column_number, unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new_move(&raw mut stack_trace_impl), script_id, (*this).m_isolate, {
                to_string16(t_3.p(), &raw const message);
                t_3.live()
            }, InspectedContext::context_id_with_context(context), exception, exception_id)
        });
        V8ConsoleMessageStorage::add_message(
            Self::ensure_console_message_storage(this, group_id),
            unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut console_message),
        );
        exception_id
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn exception_revoked(this: *mut Self, context: Local<Context>, exception_id: u32, message: StringView) {
        let group_id = Self::context_group_id(this, context);
        if group_id == 0 {
            return;
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            rt::temp!(t, String16);
            V8ConsoleMessage::create_for_revoked_exception(V8InspectorClient::dyn_current_time_ms((*this).m_client), {
                to_string16(t.p(), &raw const message);
                t.live()
            }, exception_id)
        });
        V8ConsoleMessageStorage::add_message(
            Self::ensure_console_message_storage(this, group_id),
            unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut console_message),
        );
    }

    pub unsafe fn capture_stack_trace(
        this: *mut Self,
        full_stack: bool,
    ) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr::<
            unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
            V8StackTraceImpl,
        >(&mut rt::scoped(V8Debugger::capture_stack_trace((*this).m_debugger.arrow(), full_stack)).0)
    }

    pub unsafe fn store_current_stack_trace(this: *mut Self, description: StringView) -> V8StackTraceId {
        V8Debugger::store_current_stack_trace((*this).m_debugger.arrow(), &raw const description)
    }

    pub unsafe fn external_async_task_started(this: *mut Self, parent: *const V8StackTraceId) {
        V8Debugger::external_async_task_started((*this).m_debugger.arrow(), parent);
    }

    pub unsafe fn external_async_task_finished(this: *mut Self, parent: *const V8StackTraceId) {
        V8Debugger::external_async_task_finished((*this).m_debugger.arrow(), parent);
    }

    pub unsafe fn async_task_scheduled(this: *mut Self, task_name: StringView, task: *mut rt::c_void, recurring: bool) {
        if task.is_null() {
            return;
        }
        V8Debugger::async_task_scheduled((*this).m_debugger.arrow(), &raw const task_name, task, recurring);
    }

    pub unsafe fn async_task_canceled(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::async_task_canceled((*this).m_debugger.arrow(), task);
    }

    pub unsafe fn async_task_started(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::async_task_started((*this).m_debugger.arrow(), task);
    }

    pub unsafe fn async_task_finished(this: *mut Self, task: *mut rt::c_void) {
        if task.is_null() {
            return;
        }
        V8Debugger::async_task_finished((*this).m_debugger.arrow(), task);
    }

    pub unsafe fn all_async_tasks_canceled(this: *mut Self) {
        V8Debugger::all_async_tasks_canceled((*this).m_debugger.arrow());
    }

    pub unsafe fn regex_context(this: *mut Self) -> MaybeLocal<Context> {
        if (*this).m_regex_context.base.base.is_empty() {
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut (*this).m_regex_context.base,
                (*this).m_isolate,
                &Context::make(
                    (*this).m_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
            if (*this).m_regex_context.base.base.is_empty() {
                return MaybeLocal::new();
            }
        }
        MaybeLocal::from_local(PersistentBase::<Context>::get(
            &raw const (*this).m_regex_context.base,
            (*this).m_isolate,
        ))
    }

    pub unsafe fn exception_meta_data_context(this: *mut Self) -> MaybeLocal<Context> {
        if (*this).m_exception_meta_data_context.base.base.is_empty() {
            PersistentBase::<Context>::reset_with_isolate(
                &raw mut (*this).m_exception_meta_data_context.base,
                (*this).m_isolate,
                &Context::make(
                    (*this).m_isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                ),
            );
            if (*this).m_exception_meta_data_context.base.base.is_empty() {
                return MaybeLocal::new();
            }
        }
        MaybeLocal::from_local(PersistentBase::<Context>::get(
            &raw const (*this).m_exception_meta_data_context.base,
            (*this).m_isolate,
        ))
    }

    pub unsafe fn discard_inspected_context(this: *mut Self, context_group_id: i32, context_id: i32) {
        rt::scoped!(
            shared_ptr<InspectedContext>,
            context = Self::get_context_with_context_id(this, context_group_id, context_id)
        );
        if !context.to_bool() {
            return;
        }
        MapI32Isize::erase_k::<allocator<TreeNodeI32Isize>>(
            &raw mut (*this).m_unique_id_to_context_id,
            &v8_debugger_id::V8DebuggerId::pair(&InspectedContext::unique_id(context.arrow())),
        );
        UnorderedMapInspectedContext::erase_k(
            (*UnorderedMapI32UnorderedMapUniquePtr::index_copy_i32(
                &raw mut (*this).m_contexts,
                &raw const context_group_id,
            ))
            .arrow(),
            &raw const context_id,
        );
        if UnorderedMapInspectedContext::empty(
            (*UnorderedMapI32UnorderedMapUniquePtr::index_copy_i32(
                &raw mut (*this).m_contexts,
                &raw const context_group_id,
            ))
            .arrow(),
        ) {
            UnorderedMapI32UnorderedMapUniquePtr::erase_k_i32(&raw mut (*this).m_contexts, &raw const context_group_id);
        }
    }

    pub unsafe fn session_by_id(
        this: *mut Self,
        context_group_id: i32,
        session_id: i32,
    ) -> *mut V8InspectorSessionImpl {
        let it = UnorderedMapI32Map::find_mut(&raw mut (*this).m_sessions, &raw const context_group_id);
        if eq::<i32, MapV8InspectorSessionImpl>(it, UnorderedMapI32Map::end_mut(&raw mut (*this).m_sessions)) {
            return std::ptr::null_mut::<V8InspectorSessionImpl>();
        }
        let it2 = MapV8InspectorSessionImpl::find_mut_4(&raw mut (*it.arrow()).second, &raw const session_id);
        if map::eq::<i32, *mut V8InspectorSessionImpl, TreeNodeV8InspectorSessionImpl>(
            it2,
            MapV8InspectorSessionImpl::end_mut(&raw mut (*it.arrow()).second),
        ) {
            std::ptr::null_mut::<V8InspectorSessionImpl>()
        } else {
            (*MapIteratorV8InspectorSessionImpl::arrow(&raw const it2)).second
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn console(this: *mut Self) -> *mut V8Console {
        if !BasicPersistent::<V8Console, StrongPersistentPolicy>::to_bool(&raw const (*this).m_console) {
            BasicPersistent::<V8Console, StrongPersistentPolicy>::assign_2(
                &raw mut (*this).m_console,
                make_garbage_collected_2::<*mut Self, V8Console, { CanContainMixins::Yes as i32 }>(
                    CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).m_isolate)),
                    &mut { this },
                ),
            );
        }
        BasicPersistent::<V8Console, StrongPersistentPolicy>::get(&raw const (*this).m_console)
    }

    pub unsafe fn for_each_context(
        this: *mut Self,
        context_group_id: i32,
        callback: *const function<*const __policy_storage, *mut InspectedContext>,
    ) {
        let mut it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_i32(
            &raw mut (*this).m_contexts,
            &raw const context_group_id,
        );
        if eq::<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>(
            it,
            UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts),
        ) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::reserve(
            &raw mut ids,
            UnorderedMapInspectedContext::size((*it.arrow()).second.arrow()),
        );
        let range = (*it.arrow()).second.deref();
        let mut begin = UnorderedMapInspectedContext::begin_mut(range);
        let end = UnorderedMapInspectedContext::end_mut(range);
        while !eq::<i32, shared_ptr<InspectedContext>>(begin, end) {
            let context_it = begin.deref();
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut ids, (*context_it).first);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeInspectedContext>>::inc(&raw mut begin);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for context_id in rt::each(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut ids).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut ids).__i,
        ) {
            it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_i32(
                &raw mut (*this).m_contexts,
                &raw const context_group_id,
            );
            if eq::<i32, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>>(
                it,
                UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts),
            ) {
                continue;
            }
            let context_it = UnorderedMapInspectedContext::find_mut((*it.arrow()).second.arrow(), context_id);
            if !eq::<i32, shared_ptr<InspectedContext>>(
                context_it,
                UnorderedMapInspectedContext::end_mut((*it.arrow()).second.arrow()),
            ) {
                function::<*const __policy_storage, *mut InspectedContext>::call_2(
                    callback,
                    (*context_it.arrow()).second.get(),
                );
            }
        }
    }

    pub unsafe fn for_each_session(
        this: *mut Self,
        context_group_id: i32,
        callback: *const function<*const __policy_storage, *mut V8InspectorSessionImpl>,
    ) {
        let mut it = UnorderedMapI32Map::find_mut(&raw mut (*this).m_sessions, &raw const context_group_id);
        if eq::<i32, MapV8InspectorSessionImpl>(it, UnorderedMapI32Map::end_mut(&raw mut (*this).m_sessions)) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::reserve(
            &raw mut ids,
            MapV8InspectorSessionImpl::size(&raw const (*it.arrow()).second),
        );
        let range = &raw mut (*it.arrow()).second;
        let mut begin = MapV8InspectorSessionImpl::begin_mut(range);
        let end = MapV8InspectorSessionImpl::end_mut(range);
        while ne::<i32, *mut V8InspectorSessionImpl, TreeNodeV8InspectorSessionImpl>(begin, end) {
            let session_it = MapIteratorV8InspectorSessionImpl::deref(&raw const begin);
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut ids, (*session_it).first);
            MapIteratorV8InspectorSessionImpl::inc(&raw mut begin);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for session_id in rt::each(
            vector::<i32, allocator<i32>>::begin_mut(&raw mut ids).__i,
            vector::<i32, allocator<i32>>::end_mut(&raw mut ids).__i,
        ) {
            it = UnorderedMapI32Map::find_mut(&raw mut (*this).m_sessions, &raw const context_group_id);
            if eq::<i32, MapV8InspectorSessionImpl>(it, UnorderedMapI32Map::end_mut(&raw mut (*this).m_sessions)) {
                continue;
            }
            let session_it = MapV8InspectorSessionImpl::find_mut_4(&raw mut (*it.arrow()).second, session_id);
            if ne::<i32, *mut V8InspectorSessionImpl, TreeNodeV8InspectorSessionImpl>(
                session_it,
                MapV8InspectorSessionImpl::end_mut(&raw mut (*it.arrow()).second),
            ) {
                let _keep_alive = rt::scoped(KeepSessionAliveScope::new(
                    (*MapIteratorV8InspectorSessionImpl::arrow(&raw const session_it)).second,
                ));
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::call_2(
                    callback,
                    (*MapIteratorV8InspectorSessionImpl::arrow(&raw const session_it)).second,
                );
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn generate_unique_id(this: *mut Self) -> isize {
        let mut id = V8InspectorClient::dyn_generate_unique_id((*this).m_client);
        if id == 0 {
            id = get_next_random_int64((*this).m_isolate);
        }
        if id == 0 {
            id = 1;
        }
        id
    }
}

impl EvaluateScope {
    pub unsafe fn construct(this: *mut Self, scope: *const InjectedScriptScope) {
        (*this).m_scope = scope;
        (*this).m_isolate = V8InspectorImpl::isolate(InjectedScriptScope::inspector(scope));
        (*this).m_cancel_token = <shared_ptr<CancelToken>>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelToken {
    pub m_mutex: Mutex,
    pub m_canceled: bool,
}

impl CancelToken {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).m_mutex);
        (*this).m_canceled = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).m_mutex); }
}

rt::forward!(CancelToken as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl EvaluateScope {
    pub unsafe fn destroy(this: *mut Self) {
        if TryCatch::has_terminated(InjectedScriptScope::try_catch((*this).m_scope)) {
            V8Debugger::report_termination(V8InspectorImpl::debugger(InjectedScriptScope::inspector((*this).m_scope)));
        }
        if (*this).m_cancel_token.to_bool() {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(*this).m_cancel_token.arrow()).m_mutex));
            (*(*this).m_cancel_token.arrow()).m_canceled = true;
            Isolate::cancel_terminate_execution((*this).m_isolate);
        }
        <shared_ptr<CancelToken>>::destroy(&raw mut (*this).m_cancel_token);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScopeTerminateTask {
    pub base: Task,
    pub m_isolate: *mut Isolate,
    pub m_token: shared_ptr<CancelToken>,
}

impl EvaluateScopeTerminateTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const EvaluateScopeTerminateTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(EVALUATE_SCOPE_TERMINATE_TASK_VTABLE);
        <shared_ptr<CancelToken>>::destroy(&raw mut (*this).m_token);
        Task::destroy(this as *mut Task);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(EvaluateScopeTerminateTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl EvaluateScopeTerminateTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut token: shared_ptr<CancelToken>) -> Self {
        let _token = rt::guard(&raw mut token);
        let mut this = Self {
            base: Task::new(),
            m_isolate: isolate,
            m_token: <shared_ptr<CancelToken>>::new_move(&raw mut token),
        };
        this.base.vptr = rt::table!(EVALUATE_SCOPE_TERMINATE_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        // CancelToken contains m_canceled bool which may be changed from main
        // thread, so lock mutex first.
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(*this).m_token.arrow()).m_mutex));
        if (*(*this).m_token.arrow()).m_canceled {
            return;
        }
        Isolate::terminate_execution((*this).m_isolate);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScopeTerminateTaskVtable {
    pub destroy: unsafe fn(*mut EvaluateScopeTerminateTask),
    pub delete: unsafe fn(*mut EvaluateScopeTerminateTask),
    pub run: unsafe fn(*mut EvaluateScopeTerminateTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static EVALUATE_SCOPE_TERMINATE_TASK_VTABLE: rt::Const<(rt::VTable<EvaluateScopeTerminateTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvaluateScopeTerminateTaskVtable {
            destroy: EvaluateScopeTerminateTask::destroy,
            delete: |p0| unsafe {
                EvaluateScopeTerminateTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: EvaluateScopeTerminateTask::run,
        },
    },));

rt::forward!(EvaluateScopeTerminateTask as NewWithIsolateAndToken<*mut Isolate, shared_ptr<CancelToken>>: new(isolate: *mut Isolate, token: shared_ptr<CancelToken>) -> Self = Self::new);

impl EvaluateScope {
    pub unsafe fn set_timeout(ret: *mut DispatchResponse, this: *mut Self, timeout: f64) {
        if Isolate::is_execution_terminating((*this).m_isolate) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Execution was terminated".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let p = rt::operator_new(size_of::<CancelToken>()) as *mut CancelToken;
        *p = rt::zeroed!(CancelToken);
        CancelToken::construct(p);
        <shared_ptr<CancelToken>>::reset_with_p(&raw mut (*this).m_cancel_token, p);
        Platform::post_delayed_task_on_worker_thread(
            get_current_platform(),
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>,
                EvaluateScopeTerminateTask,
            >(
                &mut rt::scoped(make_unique_with_args_ref::<
                    *mut Isolate,
                    shared_ptr<CancelToken>,
                    EvaluateScopeTerminateTask,
                    shared_ptr<CancelToken>,
                >((*this).m_isolate, (*this).m_cancel_token))
                .0,
            ),
            timeout,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_781_VALUE.p() }),
        );
        DispatchResponse::success(ret);
    }
}

impl V8InspectorImpl {
    pub unsafe fn associate_exception_data(
        this: *mut Self,
        p1: Local<Context>,
        exception: Local<Value>,
        key: Local<Name>,
        value: Local<Value>,
    ) -> bool {
        if !Value::is_object(Local::<Value>::arrow(&raw const exception)) {
            return false;
        }
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&Self::exception_meta_data_context(this), &raw mut context) {
            return false;
        }
        rt::object!(try_catch = TryCatch::construct((*this).m_isolate));
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        if (*this).m_exception_meta_data.base.base.is_empty() {
            PersistentBase::<EphemeronTable>::reset_with_isolate(
                &raw mut (*this).m_exception_meta_data.base,
                (*this).m_isolate,
                &EphemeronTable::make((*this).m_isolate),
            );
        }
        let map =
            PersistentBase::<EphemeronTable>::get(&raw const (*this).m_exception_meta_data.base, (*this).m_isolate);
        let mut entry =
            EphemeronTable::get(Local::<EphemeronTable>::arrow(&raw const map), (*this).m_isolate, exception);
        let object: Local<Object>;
        if entry.is_empty()
            || !Value::is_object(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&raw mut entry)))
        {
            object = Object::make_with_prototype_or_null(
                (*this).m_isolate,
                Local::<Value>::from_local_primitive(null((*this).m_isolate)),
                std::ptr::null_mut::<Local<Name>>(),
                std::ptr::null_mut::<Local<Value>>(),
                0,
            );
            PersistentBase::<EphemeronTable>::reset_with_isolate(
                &raw mut (*this).m_exception_meta_data.base,
                (*this).m_isolate,
                &EphemeronTable::set(
                    Local::<EphemeronTable>::arrow(&raw const map),
                    (*this).m_isolate,
                    exception,
                    Local::<Value>::from_local_object(object),
                ),
            );
        } else {
            object = MaybeLocal::<Value>::to_local_checked(&raw mut entry).as_();
        }
        check!(Value::is_object(Local::<Object>::arrow(&raw const object) as *const Value), c"object->IsObject()");
        let result = Object::create_data_property(Local::<Object>::arrow(&raw const object), context, key, value);
        result.from_maybe(&false)
    }

    pub unsafe fn get_associated_exception_data(this: *mut Self, exception: Local<Value>) -> MaybeLocal<Object> {
        if !Value::is_object(Local::<Value>::arrow(&raw const exception)) {
            return MaybeLocal::new();
        }
        rt::object!(scope = EscapableHandleScope::construct((*this).m_isolate));
        let mut context = Local::<Context>::new();
        if (*this).m_exception_meta_data.base.base.is_empty()
            || !MaybeLocal::<Context>::to_local(&Self::exception_meta_data_context(this), &raw mut context)
        {
            return MaybeLocal::new();
        }
        let map =
            PersistentBase::<EphemeronTable>::get(&raw const (*this).m_exception_meta_data.base, (*this).m_isolate);
        let entry = EphemeronTable::get(Local::<EphemeronTable>::arrow(&raw const map), (*this).m_isolate, exception);
        let mut object = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(&raw const entry, &raw mut object)
            || !Value::is_object(Local::<Value>::arrow(&raw const object))
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(EscapableHandleScope::escape::<Object>(scope, object.as_()))
    }

    pub unsafe fn get_associated_exception_data_for_protocol(
        this: *mut Self,
        exception: Local<Value>,
    ) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        let maybe_data = Self::get_associated_exception_data(this, exception);
        let mut data = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(&raw const maybe_data, &raw mut data) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&Self::exception_meta_data_context(this), &raw mut context) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::object!(try_catch = TryCatch::construct((*this).m_isolate));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let mut json_object = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        let _json_object = rt::guard(&raw mut json_object);
        {
            rt::temp!(t, DispatchResponse);
            object_to_protocol_value(t.p(), context, data, 2, &raw mut json_object);
            t.live();
        }
        core::mem::forget(_json_object);
        json_object
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_inspector_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
