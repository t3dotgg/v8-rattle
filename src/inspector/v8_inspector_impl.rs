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

use std::ptr;
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::cppgc::allocation::{NewWithAllocationHandle, make_garbage_collected_4, make_garbage_collected_ref};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    ClientTrustLevel, ManagedChannel, SessionPauseState, StringBuffer, StringView, V8ContextInfo, V8DebuggerId,
    V8EmbedderState, V8Inspector, V8InspectorChannel, V8InspectorClient, V8InspectorSession, V8StackTrace,
    V8StackTraceId,
};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, Isolate};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Task, TaskPriority};
use crate::include::v8_primitive::{Name, String, null};
use crate::include::v8_script::{NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, UnboundScript};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::map;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::map::{MapI32Isize, eq_tree_const_iterator, ne};
use crate::lib::memory::{
    NewWithIsolateAndToken, allocator, default_delete, make_shared_with_2_args, make_unique_with_args_ref, shared_ptr,
    shared_ptr_shared_ptr_default_delete, unique_ptr, weak_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_588_VALUE, SOURCE_LOCATION_IMPL_792_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeI32Isize, TreeNodeV8InspectorSessionImpl};
use crate::lib::unordered_map::{
    UnorderedMapI32I32, UnorderedMapI32Map, UnorderedMapI32UnorderedMapUniquePtr, UnorderedMapInspectedContext,
    UnorderedMapV8ConsoleMessageStorage, UnorderedMapV8DebuggerBarrier, __hash_map_const_iterator, eq,
    eq_hash_const_iterator,
};
use crate::lib::utility::{PairI32ConstI32UnorderedMap, PairI32ConstV8ConsoleMessageStorage, make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::debug::debug_interface::{
    EphemeronTable, compile_inspector_script, get_current_platform, get_isolate_id, get_next_random_int64,
    set_console_delegate, set_inspector, set_isolate_id,
};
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
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::value_mirror::object_to_protocol_value;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImpl {
    pub base: V8Inspector,
    pub m_isolate: Ptr<Isolate>,
    pub m_client: Ptr<V8InspectorClient>,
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

rt::derives!(V8InspectorImpl, base: V8Inspector);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScope {
    pub m_scope: Ptr<InjectedScriptScope>,
    pub m_isolate: Ptr<Isolate>,
    pub m_cancel_token: shared_ptr<CancelToken>,
}

impl rt::Destroy for EvaluateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateScope) { EvaluateScope::destroy(&*this) }
}

impl V8InspectorImpl {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8InspectorImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.m_isolate }

    #[inline]
    pub unsafe fn client(&self) -> Ptr<V8InspectorClient> { self.m_client }

    #[inline]
    pub unsafe fn debugger(&self) -> Ptr<V8Debugger> { self.m_debugger.get() }

    #[inline]
    pub unsafe fn promise_handler_tracker(&self) -> Ptr<PromiseHandlerTracker> { self.m_promise_handler_tracker.p() }

    #[inline]
    pub unsafe fn next_exception_id(&self) -> u32 {
        self.m().m_last_exception_id = self.m_last_exception_id.wrapping_add(1);
        self.m_last_exception_id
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
    type_info: ptr::null(),
    slots: V8InspectorImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        context_created: |p0, p1| unsafe { (*p0).context_created(Ptr::new(p1)) },
        context_destroyed: |p0, p1| unsafe { (*p0).context_destroyed(rt::same_bytes(p1)) },
        reset_context_group: |p0, p1| unsafe { (*p0).reset_context_group(p1) },
        context_by_id: |p0, p1| unsafe { (*p0).context_by_id(p1) },
        unique_debugger_id: |p0, p1| unsafe { (*p0).unique_debugger_id(p1) },
        isolate_id: |p0| unsafe { (*p0).isolate_id() },
        idle_started: |p0| unsafe { (*p0).idle_started() },
        idle_finished: |p0| unsafe { (*p0).idle_finished() },
        async_task_scheduled: |p0, p1, p2, p3| unsafe { (*p0).async_task_scheduled(p1, Ptr::new(p2), p3) },
        async_task_canceled: |p0, p1| unsafe { (*p0).async_task_canceled(Ptr::new(p1)) },
        async_task_started: |p0, p1| unsafe { (*p0).async_task_started(Ptr::new(p1)) },
        async_task_finished: |p0, p1| unsafe { (*p0).async_task_finished(Ptr::new(p1)) },
        all_async_tasks_canceled: |p0| unsafe { (*p0).all_async_tasks_canceled() },
        store_current_stack_trace: |p0, p1| unsafe { (*p0).store_current_stack_trace(p1) },
        external_async_task_started: |p0, p1| unsafe { (*p0).external_async_task_started(Ptr::new(p1)) },
        external_async_task_finished: |p0, p1| unsafe { (*p0).external_async_task_finished(Ptr::new(p1)) },
        exception_thrown: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| unsafe {
            (*p0).exception_thrown(rt::same_bytes(p1), p2, rt::same_bytes(p3), p4, p5, p6, p7, rt::same_bytes(p8), p9)
        },
        exception_revoked: |p0, p1, p2, p3| unsafe { (*p0).exception_revoked(rt::same_bytes(p1), p2, p3) },
        associate_exception_data: |p0, p1, p2, p3, p4| unsafe {
            (*p0).associate_exception_data(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        connect: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).connect(p1, Ptr::new(p2), p3, ClientTrustLevel::from_raw(p4), SessionPauseState::from_raw(p5))
        },
        connect_shared: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).connect_shared(p1, Ptr::new(p2), p3, ClientTrustLevel::from_raw(p4), SessionPauseState::from_raw(p5))
        },
        connect_shared_2: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            (*p0).connect_shared_managed_channel(
                p1,
                Ptr::new(p2),
                p3,
                ClientTrustLevel::from_raw(p4),
                SessionPauseState::from_raw(p5),
                Ptr::new(p6),
            )
        },
        create_stack_trace: |p0, p1| unsafe { (*p0).create_stack_trace(rt::same_bytes(p1)) },
        capture_stack_trace: |p0, p1| unsafe { (*p0).capture_stack_trace(p1) },
    },
},));

impl V8Inspector {
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        client: Ptr<V8InspectorClient>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<V8InspectorImpl>()).cast::<V8InspectorImpl>();
        p.construct(isolate, client);
        unique_ptr::with_ptr(p.cast())
    }
}

impl V8InspectorImpl {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, client: Ptr<V8InspectorClient>) {
        *self.p().cast::<V8Inspector>().m() = V8Inspector::new();
        self.m().vptr = Ptr::new(rt::table!(V8_INSPECTOR_IMPL_VTABLE));
        self.m().m_isolate = isolate;
        self.m().m_client = client;
        let p = rt::operator_new(size_of::<V8Debugger>()).cast::<V8Debugger>();
        p.construct(isolate, self.p());
        self.m().m_debugger = unique_ptr::<V8Debugger, default_delete<V8Debugger>>::with_ptr(p);
        self.m().m_regex_context = Global::<Context>::new();
        self.m().m_exception_meta_data_context = Global::<Context>::new();
        self.m().m_exception_meta_data = Global::<EphemeronTable>::new();
        self.m().m_last_exception_id = 0;
        self.m().m_last_context_id = 0;
        self.m().m_last_session_id = 0;
        self.m().m_mute_exceptions_map = UnorderedMapI32I32::new();
        self.m().m_contexts = UnorderedMapI32UnorderedMapUniquePtr::new();
        self.m().m_sessions = UnorderedMapI32Map::new();
        self.m().m_debugger_barriers = UnorderedMapV8DebuggerBarrier::new();
        self.m().m_console_storage_map = UnorderedMapV8ConsoleMessageStorage::new();
        self.m().m_next_console_storage_id = 1;
        self.m().m_context_id_to_group_id_map = UnorderedMapI32I32::new();
        self.m_unique_id_to_context_id.construct();
        self.m().m_console =
            BasicPersistent::<V8Console, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p(),
            }));
        self.m_promise_handler_tracker.construct();
        set_inspector(self.m_isolate, self.p().cast());
        set_console_delegate(self.m_isolate, self.console().cast());
        set_isolate_id(self.m_isolate, self.generate_unique_id() as usize);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_INSPECTOR_IMPL_VTABLE));
        set_inspector(self.m_isolate, Ptr::null());
        set_console_delegate(self.m_isolate, Ptr::null());
        if self.m_console.to_bool() {
            self.m_console.clear_inspector();
        }
        self.m_promise_handler_tracker.destroy();
        self.m_console.destroy();
        self.m_unique_id_to_context_id.destroy_3::<allocator<TreeNodeI32Isize>>();
        self.m_context_id_to_group_id_map.destroy_2();
        self.m_console_storage_map.destroy();
        self.m_debugger_barriers.destroy();
        self.m_sessions.destroy();
        self.m_contexts.destroy();
        self.m_mute_exceptions_map.destroy_2();
        self.m_exception_meta_data.destroy();
        self.m_exception_meta_data_context.destroy();
        self.m_regex_context.destroy();
        self.m_debugger.destroy::<(), (), (), ()>();
        V8Inspector::destroy(self);
    }

    pub unsafe fn context_group_id(&self, context: Local<Context>) -> i32 {
        self.context_group_id_i32(InspectedContext::context_id_with_context(context))
    }

    pub unsafe fn context_group_id_i32(&self, context_id: i32) -> i32 {
        let it = self.m_context_id_to_group_id_map.find(context_id.p());
        if !eq_hash_const_iterator(it, self.m_context_id_to_group_id_map.end()) { it.second } else { 0 }
    }

    pub unsafe fn resolve_unique_context_id(&self, unique_id: v8_debugger_id::V8DebuggerId) -> i32 {
        let it = self.m_unique_id_to_context_id.find(Ptr::to(&mut unique_id.pair()));
        if eq_tree_const_iterator(it, self.m_unique_id_to_context_id.end()) { 0 } else { it.second }
    }

    pub unsafe fn compile_and_run_internal_script(
        &self,
        context: Local<Context>,
        source: Local<String>,
    ) -> MaybeLocal<Value> {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.m_isolate));
        let mut unbound_script = Local::<UnboundScript>::new();
        if !compile_inspector_script(self.m_isolate, source).to_local(unbound_script.p()) {
            return MaybeLocal::new();
        }
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        unbound_script.bind_to_current_context().run(context)
    }

    pub unsafe fn compile_script(
        &self,
        context: Local<Context>,
        code: Ptr<String16>,
        file_name: Ptr<String16>,
    ) -> MaybeLocal<Script> {
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(to_v8_string(self.m_isolate, file_name)),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source =
                ScriptCompilerSource::with_origin(to_v8_string(self.m_isolate, code), origin, Ptr::null(), Ptr::null())
        );
        ScriptCompiler::compile(context, source.p(), ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason)
    }

    pub unsafe fn mute_exceptions(&self, context_group_id: i32) {
        let p = self.m_mute_exceptions_map.index_copy_2(context_group_id.p());
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn unmute_exceptions(&self, context_group_id: i32) {
        let p = self.m_mute_exceptions_map.index_copy_2(context_group_id.p());
        *p.m() = (*p).wrapping_sub(1);
    }

    pub unsafe fn ensure_console_message_storage(&self, context_group_id: i32) -> Ptr<V8ConsoleMessageStorage> {
        let mut storage_it = self.m_console_storage_map.find_mut_2(context_group_id.p());
        if eq(storage_it, self.m_console_storage_map.end_mut()) {
            let p = rt::operator_new(size_of::<V8ConsoleMessageStorage>()).cast::<V8ConsoleMessageStorage>();
            p.construct(self.p(), context_group_id, {
                let v = self.m_next_console_storage_id;
                self.m().m_next_console_storage_id = v.wrapping_add(1);
                v
            });
            rt::scoped!(unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>, t = unique_ptr::<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>::with_ptr(p));
            rt::scoped!(
                PairI32ConstV8ConsoleMessageStorage,
                t_2 = make_pair::<
                    Ptr<i32>,
                    unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>,
                    _,
                    _,
                    i32,
                    unique_ptr<V8ConsoleMessageStorage, default_delete<V8ConsoleMessageStorage>>,
                >(context_group_id, t.p())
            );
            storage_it = self.m_console_storage_map.insert_value(t_2.p()).first;
        }
        storage_it.second.get()
    }

    pub unsafe fn console_message_storage(&self, context_group_id: i32) -> Ptr<V8ConsoleMessageStorage> {
        let storage_it = self.m_console_storage_map.find_mut_2(context_group_id.p());
        if eq(storage_it, self.m_console_storage_map.end_mut()) {
            return Ptr::null();
        }
        storage_it.second.get()
    }

    pub unsafe fn has_console_message_storage(&self, context_group_id: i32) -> bool {
        let storage_it = self.m_console_storage_map.find_mut_2(context_group_id.p());
        !eq(storage_it, self.m_console_storage_map.end_mut())
    }

    pub unsafe fn create_stack_trace(
        &self,
        stack_trace: Local<StackTrace>,
    ) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(self.m_debugger.create_stack_trace(stack_trace)).0,
        ))
    }
}

/// Wrapper to make Channel look like a ManagedChannel so we can just use
/// ManagedChannel in V8InspectorSessionImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapper {
    pub base: ManagedChannel,
    pub channel: Ptr<V8InspectorChannel>,
}

rt::derives!(ChannelWrapper, base: ManagedChannel);

impl ChannelWrapper {
    #[inline]
    pub unsafe fn new(channel: Ptr<V8InspectorChannel>) -> Self {
        let mut this = Self { base: ManagedChannel::new(), channel };
        this.vptr = Ptr::new(rt::table!(CHANNEL_WRAPPER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<ChannelWrapperVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ManagedChannel::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        self.channel.send_response(call_id, unique_ptr::new_move(message.p()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        self.channel.send_notification(unique_ptr::new_move(message.p()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) { self.channel.flush_protocol_notifications(); }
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
    type_info: ptr::null(),
    slots: ChannelWrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ManagedChannel>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut ManagedChannel).trace(Ptr::new(p1)) },
    },
},));

rt::forward!(ChannelWrapper as NewWithAllocationHandle<Ptr<V8InspectorChannel>>: new(channel: Ptr<V8InspectorChannel>) -> Self = Self::new);

impl V8InspectorImpl {
    /// V8Inspector implementation.
    pub unsafe fn connect(
        &self,
        context_group_id: i32,
        mut channel: Ptr<V8InspectorChannel>,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
    ) -> unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
        let wrapped_channel = make_garbage_collected_ref::<ChannelWrapper, _>(
            self.m_isolate.get_cpp_heap().get_allocation_handle(),
            channel.p(),
        );
        unique_ptr::with_ptr(
            self.connect_impl(
                context_group_id,
                wrapped_channel.cast(),
                state,
                client_trust_level,
                pause_state,
                Ptr::to(&mut rt::scoped(V8EmbedderState::new()).0),
            )
            .cast(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn connect_shared(
        &self,
        context_group_id: i32,
        mut channel: Ptr<V8InspectorChannel>,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
    ) -> shared_ptr<V8InspectorSession> {
        let wrapped_channel = make_garbage_collected_ref::<ChannelWrapper, _>(
            self.m_isolate.get_cpp_heap().get_allocation_handle(),
            channel.p(),
        );
        self.connect_shared_managed_channel(
            context_group_id,
            wrapped_channel.cast(),
            state,
            client_trust_level,
            pause_state,
            Ptr::to(&mut rt::scoped(V8EmbedderState::new()).0),
        )
    }

    pub unsafe fn connect_shared_managed_channel(
        &self,
        context_group_id: i32,
        channel: Ptr<ManagedChannel>,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        embedder_state: Ptr<V8EmbedderState>,
    ) -> shared_ptr<V8InspectorSession> {
        rt::scoped!(
            shared_ptr<V8InspectorSessionImpl>,
            session = <shared_ptr<V8InspectorSessionImpl>>::with_ptr::<
                shared_ptr_shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
            >(self.connect_impl(
                context_group_id,
                channel,
                state,
                client_trust_level,
                pause_state,
                Ptr::to(&mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0)
            ))
        );
        // TODO(crbug.com/40071155): Move to V8InspectorSessionImpl::create once the
        // unique_ptr version is no longer required.
        session.set_weak_this(weak_ptr::from_shared_ptr(session));
        shared_ptr::from_shared_ptr(session.p())
    }

    pub unsafe fn connect_impl(
        &self,
        context_group_id: i32,
        channel: Ptr<ManagedChannel>,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        embedder_state: Ptr<V8EmbedderState>,
    ) -> Ptr<V8InspectorSessionImpl> {
        self.m().m_last_session_id = self.m_last_session_id.wrapping_add(1);
        let session_id = self.m_last_session_id;
        rt::scoped!(shared_ptr<V8DebuggerBarrier>, debugger_barrier = <shared_ptr<V8DebuggerBarrier>>::new());
        if matches!(pause_state, SessionPauseState::WaitingForDebugger) {
            let it = self.m_debugger_barriers.find_mut_3(context_group_id.p());
            if !eq(it, self.m_debugger_barriers.end_mut()) {
                // Note this will be empty in case a pre-existent barrier is already
                // released. This is by design, as a released throttle is no longer
                // efficient.
                debugger_barrier.assign_move(Ptr::to(&mut rt::scoped(it.second.lock()).0));
            } else {
                debugger_barrier.assign_move(Ptr::to(
                    &mut rt::scoped(make_shared_with_2_args::<V8DebuggerBarrier, _, _, _, _>(
                        self.m_client,
                        context_group_id,
                    ))
                    .0,
                ));
                self.m_debugger_barriers.insert_hash_value_type(
                    __hash_map_const_iterator::from___hash_value_type_hash_iterator(it),
                    Ptr::to(
                        &mut rt::scoped(pair::<i32, weak_ptr<V8DebuggerBarrier>>::with_u1_ref_ref::<
                            _,
                            V8DebuggerBarrier,
                        >(context_group_id, debugger_barrier))
                        .0,
                    ),
                );
            }
        }
        let session = V8InspectorSessionImpl::create(
            self.p(),
            context_group_id,
            session_id,
            channel,
            state,
            client_trust_level,
            shared_ptr::new_move(debugger_barrier.p()),
            Ptr::to(&mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0),
        );
        *self.m_sessions.index_copy_5(context_group_id.p()).index_copy_3(session_id.p()).m() = session;
        session.restore(state);
        session
    }

    pub unsafe fn disconnect(&self, session: Ptr<V8InspectorSessionImpl>) {
        let map = self.m_sessions.index_i32(Ptr::to(&mut session.context_group_id()));
        map.erase_value::<TreeNodeV8InspectorSessionImpl, allocator<TreeNodeV8InspectorSessionImpl>>(Ptr::to(
            &mut session.session_id(),
        ));
        if map.empty() {
            self.m_sessions.erase_value_2(Ptr::to(&mut session.context_group_id()));
            self.m_debugger_barriers.erase_value_2(Ptr::to(&mut session.context_group_id()));
        }
    }

    pub unsafe fn get_context_with_context_id(&self, group_id: i32, context_id: i32) -> shared_ptr<InspectedContext> {
        if group_id == 0 || context_id == 0 {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let context_group_it = self.m_contexts.find(group_id.p());
        if eq_hash_const_iterator(context_group_it, self.m_contexts.end()) {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let context_it = context_group_it.second.find_mut_3(context_id.p());
        if eq(context_it, context_group_it.second.end_mut()) {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        shared_ptr::new_copy(context_it.second)
    }

    pub unsafe fn get_context(&self, context_id: i32) -> shared_ptr<InspectedContext> {
        self.get_context_with_context_id(self.context_group_id_i32(context_id), context_id)
    }

    pub unsafe fn context_by_id(&self, context_id: i32) -> MaybeLocal<Context> {
        rt::scoped!(shared_ptr<InspectedContext>, context = self.get_context(context_id));
        if context.to_bool() { MaybeLocal::from_local(context.context()) } else { MaybeLocal::<Context>::new() }
    }

    pub unsafe fn unique_debugger_id(&self, context_id: i32) -> V8DebuggerId {
        rt::scoped!(shared_ptr<InspectedContext>, context = self.get_context(context_id));
        let mut unique_id = v8_debugger_id::V8DebuggerId::new();
        if context.to_bool() {
            unique_id = self.m_debugger.debugger_id_for(context.context_group_id());
        }
        unique_id.to_v8_debugger_id()
    }

    pub unsafe fn isolate_id(&self) -> usize { get_isolate_id(self.m_isolate) }

    pub unsafe fn context_created(&self, info: Ptr<V8ContextInfo>) {
        self.m().m_last_context_id = self.m_last_context_id.wrapping_add(1);
        let context_id = self.m_last_context_id;
        let context = rt::operator_new(size_of::<InspectedContext>()).cast::<InspectedContext>();
        context.construct(self.p(), info, context_id);
        *self.m_context_id_to_group_id_map.index_copy_2(context_id.p()).m() = info.context_group_id;
        // DCHECK(m_uniqueIdToContextId.find(context->uniqueId().pair()) == m_uniqueIdToContextId.end());
        self.m_unique_id_to_context_id.insert_pair(Ptr::to(&mut make_pair::<
            pair<isize, isize>,
            Ptr<i32>,
            _,
            _,
            pair<isize, isize>,
            i32,
        >(context.unique_id().pair(), context_id)));
        let mut context_it = self.m_contexts.find_mut_2(info.context_group_id.p());
        if eq(context_it, self.m_contexts.end_mut()) {
            let p = info.context_group_id.p();
            rt::scoped!(unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>, t = unique_ptr::<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>::with_ptr(rt::new_at(rt::operator_new(size_of::<UnorderedMapInspectedContext>()).cast::<UnorderedMapInspectedContext>(), UnorderedMapInspectedContext::new())));
            rt::scoped!(
                PairI32ConstI32UnorderedMap,
                t_2 = make_pair::<
                    Ptr<i32>,
                    unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
                    _,
                    _,
                    i32,
                    unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>,
                >(*p, t.p())
            );
            context_it = self.m_contexts.insert_value(t_2.p()).first;
        }
        let context_by_id = context_it.second.p();
        // DCHECK(contextById->find(contextId) == contextById->cend());
        (*context_by_id).deref().index_copy(context_id.p()).reset_with_ptr(context);
        let context_group_id = info.context_group_id;
        self.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if !rt::scoped(self.get_context_with_context_id(context_group_id, context_id)).0.to_bool() {
                            return;
                        }
                        session.runtime_agent().add_bindings(context);
                        if !rt::scoped(self.get_context_with_context_id(context_group_id, context_id)).0.to_bool() {
                            return;
                        }
                        session.runtime_agent().report_execution_context_created(context);
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn context_destroyed(&self, context: Local<Context>) {
        let context_id = InspectedContext::context_id_with_context(context);
        let group_id = self.context_group_id(context);
        self.context_collected(group_id, context_id);
    }

    pub unsafe fn context_collected(&self, group_id: i32, context_id: i32) {
        self.m_context_id_to_group_id_map.erase_value(context_id.p());
        let storage_it = self.m_console_storage_map.find_mut_2(group_id.p());
        if !eq(storage_it, self.m_console_storage_map.end_mut()) {
            storage_it.second.context_destroyed(context_id);
        }
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = self.get_context_with_context_id(group_id, context_id)
        );
        if !inspected_context.to_bool() {
            return;
        }
        self.for_each_session(
            group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        session.runtime_agent().report_execution_context_destroyed(inspected_context.get());
                    }
                ))
                .0,
            ),
        );
        self.discard_inspected_context(group_id, context_id);
        self.m_promise_handler_tracker.make_weak_for_context(context_id);
    }

    pub unsafe fn reset_context_group(&self, context_group_id: i32) {
        self.m_console_storage_map.erase_value(context_group_id.p());
        self.m_mute_exceptions_map.erase_value(context_group_id.p());
        let contexts_it = self.m_contexts.find_mut_2(context_group_id.p());
        // Context might have been removed already by discardContextScript()
        if !eq(contexts_it, self.m_contexts.end_mut()) {
            let range = contexts_it.second.deref();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !eq(begin, end) {
                let map_entry = begin.deref();
                self.m_unique_id_to_context_id.erase_value::<TreeNodeI32Isize, allocator<TreeNodeI32Isize>>(Ptr::to(
                    &mut map_entry.second.unique_id().pair(),
                ));
                begin.inc();
            }
            self.m_contexts.erase(contexts_it);
        }
        self.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    |session: Ptr<V8InspectorSessionImpl>| {
                        session.reset();
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn idle_started(&self) { self.m_isolate.set_idle(true); }

    pub unsafe fn idle_finished(&self) { self.m_isolate.set_idle(false); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn exception_thrown(
        &self,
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
        let _stack_trace = rt::guard(stack_trace.p());
        let group_id = self.context_group_id(context);
        if group_id == 0 || *self.m_mute_exceptions_map.index_copy_2(group_id.p()) != 0 {
            return 0;
        }
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace_impl = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::with_ptr(stack_trace.release().cast()));
        let exception_id = self.next_exception_id();
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            let a = self.m_client.dyn_current_time_ms();
            rt::object!(String16, t = to_string16(detailed_message.p()));
            rt::object!(String16, t_2 = to_string16(url.p()));
            rt::temp!(t_3, String16);
            V8ConsoleMessage::create_for_exception(a, t, t_2, line_number, column_number, unique_ptr::new_move(stack_trace_impl.p()), script_id, self.m_isolate, {
                to_string16(t_3.p(), message.p());
                t_3.live()
            }, InspectedContext::context_id_with_context(context), exception, exception_id)
        });
        self.ensure_console_message_storage(group_id).add_message(unique_ptr::new_move(console_message.p()));
        exception_id
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn exception_revoked(&self, context: Local<Context>, exception_id: u32, message: StringView) {
        let group_id = self.context_group_id(context);
        if group_id == 0 {
            return;
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            let a = self.m_client.dyn_current_time_ms();
            rt::object!(String16, t = to_string16(message.p()));
            V8ConsoleMessage::create_for_revoked_exception(a, t, exception_id)
        });
        self.ensure_console_message_storage(group_id).add_message(unique_ptr::new_move(console_message.p()));
    }

    pub unsafe fn capture_stack_trace(
        &self,
        full_stack: bool,
    ) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(self.m_debugger.capture_stack_trace(full_stack)).0,
        ))
    }

    pub unsafe fn store_current_stack_trace(&self, description: StringView) -> V8StackTraceId {
        self.m_debugger.store_current_stack_trace(description.p())
    }

    pub unsafe fn external_async_task_started(&self, parent: Ptr<V8StackTraceId>) {
        self.m_debugger.external_async_task_started(parent);
    }

    pub unsafe fn external_async_task_finished(&self, parent: Ptr<V8StackTraceId>) {
        self.m_debugger.external_async_task_finished(parent);
    }

    pub unsafe fn async_task_scheduled(&self, task_name: StringView, task: Ptr<rt::c_void>, recurring: bool) {
        if task.is_null() {
            return;
        }
        self.m_debugger.async_task_scheduled(task_name.p(), task, recurring);
    }

    pub unsafe fn async_task_canceled(&self, task: Ptr<rt::c_void>) {
        if task.is_null() {
            return;
        }
        self.m_debugger.async_task_canceled(task);
    }

    pub unsafe fn async_task_started(&self, task: Ptr<rt::c_void>) {
        if task.is_null() {
            return;
        }
        self.m_debugger.async_task_started(task);
    }

    pub unsafe fn async_task_finished(&self, task: Ptr<rt::c_void>) {
        if task.is_null() {
            return;
        }
        self.m_debugger.async_task_finished(task);
    }

    pub unsafe fn all_async_tasks_canceled(&self) { self.m_debugger.all_async_tasks_canceled(); }

    pub unsafe fn regex_context(&self) -> MaybeLocal<Context> {
        if self.m_regex_context.is_empty() {
            self.m_regex_context.reset_with_isolate(
                self.m_isolate,
                Ptr::to(&mut Context::make(
                    self.m_isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                )),
            );
            if self.m_regex_context.is_empty() {
                rt::dcheck!(self.m_isolate.is_execution_terminating());
                return MaybeLocal::new();
            }
        }
        MaybeLocal::from_local(self.m_regex_context.get(self.m_isolate))
    }

    pub unsafe fn exception_meta_data_context(&self) -> MaybeLocal<Context> {
        if self.m_exception_meta_data_context.is_empty() {
            self.m_exception_meta_data_context.reset_with_isolate(
                self.m_isolate,
                Ptr::to(&mut Context::make(
                    self.m_isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                )),
            );
            if self.m_exception_meta_data_context.is_empty() {
                rt::dcheck!(self.m_isolate.is_execution_terminating());
                return MaybeLocal::new();
            }
        }
        MaybeLocal::from_local(self.m_exception_meta_data_context.get(self.m_isolate))
    }

    pub unsafe fn discard_inspected_context(&self, context_group_id: i32, context_id: i32) {
        rt::scoped!(
            shared_ptr<InspectedContext>,
            context = self.get_context_with_context_id(context_group_id, context_id)
        );
        if !context.to_bool() {
            return;
        }
        self.m_unique_id_to_context_id
            .erase_value::<TreeNodeI32Isize, allocator<TreeNodeI32Isize>>(Ptr::to(&mut context.unique_id().pair()));
        self.m_contexts.index_copy_3(context_group_id.p()).erase_value_2(context_id.p());
        if self.m_contexts.index_copy_3(context_group_id.p()).empty() {
            self.m_contexts.erase_value(context_group_id.p());
        }
    }

    pub unsafe fn session_by_id(&self, context_group_id: i32, session_id: i32) -> Ptr<V8InspectorSessionImpl> {
        let it = self.m_sessions.find_mut_3(context_group_id.p());
        if eq(it, self.m_sessions.end_mut()) {
            return Ptr::null();
        }
        let it2 = it.second.find_mut(session_id.p());
        if map::eq(it2, it.second.end_mut()) { Ptr::null() } else { it2.arrow().second }
    }

    pub unsafe fn console(&self) -> Ptr<V8Console> {
        if !self.m_console.to_bool() {
            self.m_console.assign_2(make_garbage_collected_4::<V8Console, _, _>(
                self.m_isolate.get_cpp_heap().get_allocation_handle(),
                Ptr::to(&mut { self.p() }),
            ));
        }
        self.m_console.get()
    }

    pub unsafe fn for_each_context(
        &self,
        context_group_id: i32,
        callback: Ptr<function<*const __policy_storage, *mut InspectedContext>>,
    ) {
        let mut it = self.m_contexts.find_mut_2(context_group_id.p());
        if eq(it, self.m_contexts.end_mut()) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        ids.reserve(it.second.size());
        let range = it.second.deref();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !eq(begin, end) {
            let context_it = begin.deref();
            ids.push_back_copy(context_it.first);
            begin.inc();
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for context_id in rt::each(ids.begin_mut().__i, ids.end_mut().__i) {
            it = self.m_contexts.find_mut_2(context_group_id.p());
            if eq(it, self.m_contexts.end_mut()) {
                continue;
            }
            let context_it = it.second.find_mut_3(context_id);
            if !eq(context_it, it.second.end_mut()) {
                callback.call(context_it.second.get());
            }
        }
    }

    pub unsafe fn for_each_session(
        &self,
        context_group_id: i32,
        callback: Ptr<function<*const __policy_storage, *mut V8InspectorSessionImpl>>,
    ) {
        let mut it = self.m_sessions.find_mut_3(context_group_id.p());
        if eq(it, self.m_sessions.end_mut()) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        ids.reserve(it.second.size());
        let range = it.second.p();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while ne(begin, end) {
            let session_it = begin.deref();
            ids.push_back_copy(session_it.first);
            begin.inc();
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for session_id in rt::each(ids.begin_mut().__i, ids.end_mut().__i) {
            it = self.m_sessions.find_mut_3(context_group_id.p());
            if eq(it, self.m_sessions.end_mut()) {
                continue;
            }
            let session_it = it.second.find_mut(session_id);
            if ne(session_it, it.second.end_mut()) {
                let _keep_alive = rt::scoped(KeepSessionAliveScope::new(session_it.arrow().second));
                callback.call(session_it.arrow().second);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn generate_unique_id(&self) -> isize {
        let mut id = self.m_client.dyn_generate_unique_id();
        if id == 0 {
            id = get_next_random_int64(self.m_isolate);
        }
        if id == 0 {
            id = 1;
        }
        id
    }
}

impl EvaluateScope {
    pub unsafe fn construct(&self, scope: Ptr<InjectedScriptScope>) {
        self.m().m_scope = scope;
        self.m().m_isolate = scope.inspector().isolate();
        self.m().m_cancel_token = <shared_ptr<CancelToken>>::new();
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
    pub unsafe fn construct(&self) {
        self.m_mutex.construct();
        self.m().m_canceled = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_mutex.destroy(); }
}

impl EvaluateScope {
    pub unsafe fn destroy(&self) {
        if self.m_scope.try_catch().has_terminated() {
            self.m_scope.inspector().debugger().report_termination();
        }
        if self.m_cancel_token.to_bool() {
            let _lock = rt::scoped(MutexGuard::new(self.m_cancel_token.m_mutex.p()));
            self.m_cancel_token.m().m_canceled = true;
            self.m_isolate.cancel_terminate_execution();
        }
        self.m_cancel_token.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScopeTerminateTask {
    pub base: Task,
    pub m_isolate: Ptr<Isolate>,
    pub m_token: shared_ptr<CancelToken>,
}

rt::derives!(EvaluateScopeTerminateTask, base: Task);

impl EvaluateScopeTerminateTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EvaluateScopeTerminateTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_SCOPE_TERMINATE_TASK_VTABLE));
        self.m_token.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, mut token: shared_ptr<CancelToken>) -> Self {
        let _token = rt::guard(token.p());
        let mut this = Self { base: Task::new(), m_isolate: isolate, m_token: shared_ptr::new_move(token.p()) };
        this.vptr = Ptr::new(rt::table!(EVALUATE_SCOPE_TERMINATE_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        // CancelToken contains m_canceled bool which may be changed from main
        // thread, so lock mutex first.
        let _lock = rt::scoped(MutexGuard::new(self.m_token.m_mutex.p()));
        if self.m_token.m_canceled {
            return;
        }
        self.m_isolate.terminate_execution();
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
        type_info: ptr::null(),
        slots: EvaluateScopeTerminateTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

rt::forward!(EvaluateScopeTerminateTask as NewWithIsolateAndToken<Ptr<Isolate>, shared_ptr<CancelToken>>: new(isolate: Ptr<Isolate>, token: shared_ptr<CancelToken>) -> Self = Self::new);

impl EvaluateScope {
    pub unsafe fn set_timeout(&self, ret: Ptr<DispatchResponse>, timeout: f64) {
        if self.m_isolate.is_execution_terminating() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Execution was terminated".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        self.m_cancel_token.reset_with_ptr({
            let p = rt::operator_new(size_of::<CancelToken>()).cast::<CancelToken>();
            *p.m() = rt::zeroed!(CancelToken);
            p.construct();
            p
        });
        get_current_platform().post_delayed_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(
                    make_unique_with_args_ref::<EvaluateScopeTerminateTask, _, _, shared_ptr<CancelToken>>(
                        self.m_isolate,
                        self.m_cancel_token,
                    ),
                )
                .0,
            )),
            timeout,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_588_VALUE.p() }),
        );
        DispatchResponse::success(ret);
    }
}

impl V8InspectorImpl {
    pub unsafe fn associate_exception_data(
        &self,
        p1: Local<Context>,
        exception: Local<Value>,
        key: Local<Name>,
        value: Local<Value>,
    ) -> bool {
        if !exception.is_object() {
            return false;
        }
        let mut context = Local::<Context>::new();
        if !self.exception_meta_data_context().to_local(context.p()) {
            return false;
        }
        rt::object!(try_catch = TryCatch::construct(self.m_isolate));
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        if self.m_exception_meta_data.is_empty() {
            self.m_exception_meta_data
                .reset_with_isolate(self.m_isolate, Ptr::to(&mut EphemeronTable::make(self.m_isolate)));
        }
        let map = self.m_exception_meta_data.get(self.m_isolate);
        let entry = map.get(self.m_isolate, exception);
        let object: Local<Object>;
        if entry.is_empty() || !entry.to_local_checked().is_object() {
            object = Object::make_with_prototype_or_null(
                self.m_isolate,
                Local::from_local_primitive(null(self.m_isolate)),
                Ptr::null(),
                Ptr::null(),
                0,
            );
            self.m_exception_meta_data.reset_with_isolate(
                self.m_isolate,
                Ptr::to(&mut map.set(self.m_isolate, exception, Local::from_local_object(object))),
            );
        } else {
            object = entry.to_local_checked().as_();
        }
        check!(object.is_object(), c"object->IsObject()");
        let result = object.create_data_property(context, key, value);
        result.from_maybe(Ptr::to(&mut false))
    }

    pub unsafe fn get_associated_exception_data(&self, exception: Local<Value>) -> MaybeLocal<Object> {
        if !exception.is_object() {
            return MaybeLocal::new();
        }
        rt::object!(scope = EscapableHandleScope::construct(self.m_isolate));
        let mut context = Local::<Context>::new();
        if self.m_exception_meta_data.is_empty() || !self.exception_meta_data_context().to_local(context.p()) {
            return MaybeLocal::new();
        }
        let map = self.m_exception_meta_data.get(self.m_isolate);
        let entry = map.get(self.m_isolate, exception);
        let mut object = Local::<Value>::new();
        if !entry.to_local(object.p()) || !object.is_object() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(scope.escape(object.as_()))
    }

    pub unsafe fn get_associated_exception_data_for_protocol(
        &self,
        exception: Local<Value>,
    ) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        let maybe_data = self.get_associated_exception_data(exception);
        let mut data = Local::<Object>::new();
        if !maybe_data.to_local(data.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mut context = Local::<Context>::new();
        if !self.exception_meta_data_context().to_local(context.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::object!(try_catch = TryCatch::construct(self.m_isolate));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let mut json_object = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        let _json_object = rt::guard(json_object.p());
        {
            rt::object!(DispatchResponse, t = object_to_protocol_value(context, data, 2, json_object.p()));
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
