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
// What libv8.so has in another form than src/inspector/v8_inspector_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::{V8InspectorChannelVtable, V8InspectorClientVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImplVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub delete: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub context_created: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8ContextInfo),
    pub context_destroyed: unsafe extern "C" fn(*mut V8InspectorImpl, u64),
    pub reset_context_group: unsafe extern "C" fn(*mut V8InspectorImpl, i32),
    pub context_by_id: unsafe extern "C" fn(*mut V8InspectorImpl, i32) -> u64,
    pub unique_debugger_id: unsafe extern "C" fn(*mut V8InspectorImpl, i32) -> V8DebuggerId,
    pub isolate_id: unsafe extern "C" fn(*mut V8InspectorImpl) -> usize,
    pub idle_started: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub idle_finished: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub async_task_scheduled: unsafe extern "C" fn(*mut V8InspectorImpl, rt::InMemory<[u64; 3]>, *mut rt::c_void, bool),
    pub async_task_canceled: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_started: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_finished: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub all_async_tasks_canceled: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub store_current_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, rt::InMemory<[u64; 3]>) -> V8StackTraceId,
    pub external_async_task_started: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub external_async_task_finished: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub exception_thrown: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        u64,
        rt::InMemory<[u64; 3]>,
        u64,
        rt::InMemory<[u64; 3]>,
        rt::InMemory<[u64; 3]>,
        u32,
        u32,
        u64,
        i32,
    ) -> u32,
    pub exception_revoked: unsafe extern "C" fn(*mut V8InspectorImpl, u64, u32, rt::InMemory<[u64; 3]>),
    pub associate_exception_data: unsafe extern "C" fn(*mut V8InspectorImpl, u64, u64, u64, u64) -> bool,
    pub connect: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8InspectorChannel,
        rt::InMemory<[u64; 3]>,
        u32,
        u32,
    ) -> u64,
    pub connect_shared: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8InspectorChannel,
        rt::InMemory<[u64; 3]>,
        u32,
        u32,
    ) -> rt::Words<u64, u64>,
    pub connect_shared_2: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        i32,
        *mut ManagedChannel,
        rt::InMemory<[u64; 3]>,
        u32,
        u32,
        *mut V8EmbedderState,
    ) -> rt::Words<u64, u64>,
    pub create_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, u64) -> u64,
    pub capture_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, bool) -> u64,
}

unsafe extern "C" fn v8_inspector_impl_vtable_destroy(p0: *mut V8InspectorImpl) { (*p0).destroy() }

unsafe extern "C" fn v8_inspector_impl_vtable_delete(p0: *mut V8InspectorImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_created(p0: *mut V8InspectorImpl, p1: *const V8ContextInfo) {
    (*p0).context_created(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_destroyed(p0: *mut V8InspectorImpl, p1: u64) {
    (*p0).context_destroyed(rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_reset_context_group(p0: *mut V8InspectorImpl, p1: i32) {
    (*p0).reset_context_group(p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_by_id(p0: *mut V8InspectorImpl, p1: i32) -> u64 {
    rt::same_bytes((*p0).context_by_id(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_unique_debugger_id(p0: *mut V8InspectorImpl, p1: i32) -> V8DebuggerId {
    (*p0).unique_debugger_id(p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_isolate_id(p0: *mut V8InspectorImpl) -> usize { (*p0).isolate_id() }

unsafe extern "C" fn v8_inspector_impl_vtable_idle_started(p0: *mut V8InspectorImpl) { (*p0).idle_started() }

unsafe extern "C" fn v8_inspector_impl_vtable_idle_finished(p0: *mut V8InspectorImpl) { (*p0).idle_finished() }

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_scheduled(
    p0: *mut V8InspectorImpl,
    p1: rt::InMemory<[u64; 3]>,
    p2: *mut rt::c_void,
    p3: bool,
) {
    (*p0).async_task_scheduled(rt::same_bytes(p1), Ptr::new(p2), p3)
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_canceled(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    (*p0).async_task_canceled(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_started(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    (*p0).async_task_started(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_finished(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    (*p0).async_task_finished(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_all_async_tasks_canceled(p0: *mut V8InspectorImpl) {
    (*p0).all_async_tasks_canceled()
}

unsafe extern "C" fn v8_inspector_impl_vtable_store_current_stack_trace(
    p0: *mut V8InspectorImpl,
    p1: rt::InMemory<[u64; 3]>,
) -> V8StackTraceId {
    (*p0).store_current_stack_trace(rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_external_async_task_started(
    p0: *mut V8InspectorImpl,
    p1: *const V8StackTraceId,
) {
    (*p0).external_async_task_started(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_external_async_task_finished(
    p0: *mut V8InspectorImpl,
    p1: *const V8StackTraceId,
) {
    (*p0).external_async_task_finished(Ptr::new(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_exception_thrown(
    p0: *mut V8InspectorImpl,
    p1: u64,
    p2: rt::InMemory<[u64; 3]>,
    p3: u64,
    p4: rt::InMemory<[u64; 3]>,
    p5: rt::InMemory<[u64; 3]>,
    p6: u32,
    p7: u32,
    p8: u64,
    p9: i32,
) -> u32 {
    (*p0).exception_thrown(
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
        rt::same_bytes(p5),
        p6,
        p7,
        rt::same_bytes(p8),
        p9,
    )
}

unsafe extern "C" fn v8_inspector_impl_vtable_exception_revoked(
    p0: *mut V8InspectorImpl,
    p1: u64,
    p2: u32,
    p3: rt::InMemory<[u64; 3]>,
) {
    (*p0).exception_revoked(rt::same_bytes(p1), p2, rt::same_bytes(p3))
}

unsafe extern "C" fn v8_inspector_impl_vtable_associate_exception_data(
    p0: *mut V8InspectorImpl,
    p1: u64,
    p2: u64,
    p3: u64,
    p4: u64,
) -> bool {
    (*p0).associate_exception_data(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: rt::InMemory<[u64; 3]>,
    p4: u32,
    p5: u32,
) -> u64 {
    rt::same_bytes((*p0).connect(
        p1,
        Ptr::new(p2),
        rt::same_bytes(p3),
        ClientTrustLevel::from_raw(p4),
        SessionPauseState::from_raw(p5),
    ))
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect_shared(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: rt::InMemory<[u64; 3]>,
    p4: u32,
    p5: u32,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).connect_shared(
        p1,
        Ptr::new(p2),
        rt::same_bytes(p3),
        ClientTrustLevel::from_raw(p4),
        SessionPauseState::from_raw(p5),
    ))
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect_shared_2(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut ManagedChannel,
    p3: rt::InMemory<[u64; 3]>,
    p4: u32,
    p5: u32,
    p6: *mut V8EmbedderState,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).connect_shared_managed_channel(
        p1,
        Ptr::new(p2),
        rt::same_bytes(p3),
        ClientTrustLevel::from_raw(p4),
        SessionPauseState::from_raw(p5),
        Ptr::new(p6),
    ))
}

unsafe extern "C" fn v8_inspector_impl_vtable_create_stack_trace(p0: *mut V8InspectorImpl, p1: u64) -> u64 {
    rt::same_bytes((*p0).create_stack_trace(rt::same_bytes(p1)))
}

unsafe extern "C" fn v8_inspector_impl_vtable_capture_stack_trace(p0: *mut V8InspectorImpl, p1: bool) -> u64 {
    rt::same_bytes((*p0).capture_stack_trace(p1))
}

pub static V8_INSPECTOR_IMPL_VTABLE: rt::Const<(rt::VTable<V8InspectorImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: V8InspectorImplVtable {
        destroy: v8_inspector_impl_vtable_destroy,
        delete: v8_inspector_impl_vtable_delete,
        context_created: v8_inspector_impl_vtable_context_created,
        context_destroyed: v8_inspector_impl_vtable_context_destroyed,
        reset_context_group: v8_inspector_impl_vtable_reset_context_group,
        context_by_id: v8_inspector_impl_vtable_context_by_id,
        unique_debugger_id: v8_inspector_impl_vtable_unique_debugger_id,
        isolate_id: v8_inspector_impl_vtable_isolate_id,
        idle_started: v8_inspector_impl_vtable_idle_started,
        idle_finished: v8_inspector_impl_vtable_idle_finished,
        async_task_scheduled: v8_inspector_impl_vtable_async_task_scheduled,
        async_task_canceled: v8_inspector_impl_vtable_async_task_canceled,
        async_task_started: v8_inspector_impl_vtable_async_task_started,
        async_task_finished: v8_inspector_impl_vtable_async_task_finished,
        all_async_tasks_canceled: v8_inspector_impl_vtable_all_async_tasks_canceled,
        store_current_stack_trace: v8_inspector_impl_vtable_store_current_stack_trace,
        external_async_task_started: v8_inspector_impl_vtable_external_async_task_started,
        external_async_task_finished: v8_inspector_impl_vtable_external_async_task_finished,
        exception_thrown: v8_inspector_impl_vtable_exception_thrown,
        exception_revoked: v8_inspector_impl_vtable_exception_revoked,
        associate_exception_data: v8_inspector_impl_vtable_associate_exception_data,
        connect: v8_inspector_impl_vtable_connect,
        connect_shared: v8_inspector_impl_vtable_connect_shared,
        connect_shared_2: v8_inspector_impl_vtable_connect_shared_2,
        create_stack_trace: v8_inspector_impl_vtable_create_stack_trace,
        capture_stack_trace: v8_inspector_impl_vtable_capture_stack_trace,
    },
},));

pub unsafe fn v8_inspector_create_for_cxx(i0: usize, i1: usize) -> usize {
    let r = V8Inspector::create(Ptr::new(i0 as *mut Isolate), Ptr::new(i1 as *mut V8InspectorClient));
    let w_r = rt::c_words::<unique_ptr<V8Inspector, default_delete<V8Inspector>>, 1>(r);
    w_r[0]
}

impl ChannelWrapper {
    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        ((*self.channel.cast::<Ptr<V8InspectorChannelVtable>>()).send_response)(
            self.channel.raw(),
            call_id,
            rt::same_bytes(unique_ptr::new_move(message.p())),
        );
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        ((*self.channel.cast::<Ptr<V8InspectorChannelVtable>>()).send_notification)(
            self.channel.raw(),
            rt::same_bytes(unique_ptr::new_move(message.p())),
        );
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {
        ((*self.channel.cast::<Ptr<V8InspectorChannelVtable>>()).flush_protocol_notifications)(self.channel.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapperVtable {
    pub destroy: unsafe extern "C" fn(*mut ChannelWrapper),
    pub delete: unsafe extern "C" fn(*mut ChannelWrapper),
    pub send_response: unsafe extern "C" fn(*mut ChannelWrapper, i32, u64),
    pub send_notification: unsafe extern "C" fn(*mut ChannelWrapper, u64),
    pub flush_protocol_notifications: unsafe extern "C" fn(*mut ChannelWrapper),
    pub trace: unsafe extern "C" fn(*const ChannelWrapper, *mut Visitor),
}

unsafe extern "C" fn channel_wrapper_vtable_destroy(p0: *mut ChannelWrapper) { (*p0).destroy() }

unsafe extern "C" fn channel_wrapper_vtable_delete(p0: *mut ChannelWrapper) {
    (*p0).destroy();
    GarbageCollected::<ManagedChannel>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn channel_wrapper_vtable_send_response(p0: *mut ChannelWrapper, p1: i32, p2: u64) {
    (*p0).send_response(p1, rt::same_bytes(p2))
}

unsafe extern "C" fn channel_wrapper_vtable_send_notification(p0: *mut ChannelWrapper, p1: u64) {
    (*p0).send_notification(rt::same_bytes(p1))
}

unsafe extern "C" fn channel_wrapper_vtable_flush_protocol_notifications(p0: *mut ChannelWrapper) {
    (*p0).flush_protocol_notifications()
}

unsafe extern "C" fn channel_wrapper_vtable_trace(p0: *const ChannelWrapper, p1: *mut Visitor) {
    Ptr::new(p0 as *mut ManagedChannel).trace(Ptr::new(p1))
}

pub static CHANNEL_WRAPPER_VTABLE: rt::Const<(rt::VTable<ChannelWrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ChannelWrapperVtable {
        destroy: channel_wrapper_vtable_destroy,
        delete: channel_wrapper_vtable_delete,
        send_response: channel_wrapper_vtable_send_response,
        send_notification: channel_wrapper_vtable_send_notification,
        flush_protocol_notifications: channel_wrapper_vtable_flush_protocol_notifications,
        trace: channel_wrapper_vtable_trace,
    },
},));

impl V8InspectorImpl {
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
        rt::same_bytes(((*self.p().cast::<Ptr<V8InspectorImplVtable>>()).connect_shared_2)(
            self.p().raw(),
            context_group_id,
            wrapped_channel.raw() as *mut ManagedChannel,
            rt::same_bytes(state),
            client_trust_level as u32,
            pause_state as u32,
            Ptr::to(&mut rt::scoped(V8EmbedderState::new()).0).raw(),
        ))
    }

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
            let a = ((*self.m_client.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(self.m_client.raw());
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

    pub unsafe fn exception_revoked(&self, context: Local<Context>, exception_id: u32, message: StringView) {
        let group_id = self.context_group_id(context);
        if group_id == 0 {
            return;
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            let a = ((*self.m_client.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(self.m_client.raw());
            rt::object!(String16, t = to_string16(message.p()));
            V8ConsoleMessage::create_for_revoked_exception(a, t, exception_id)
        });
        self.ensure_console_message_storage(group_id).add_message(unique_ptr::new_move(console_message.p()));
    }

    pub unsafe fn generate_unique_id(&self) -> isize {
        let mut id: isize =
            ((*self.m_client.cast::<Ptr<V8InspectorClientVtable>>()).generate_unique_id)(self.m_client.raw());
        if id == 0 {
            id = get_next_random_int64(self.m_isolate);
        }
        if id == 0 {
            id = 1;
        }
        id
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateScopeTerminateTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut EvaluateScopeTerminateTask),
    pub delete: unsafe extern "C" fn(*mut EvaluateScopeTerminateTask),
    pub run: unsafe extern "C" fn(*mut EvaluateScopeTerminateTask),
}

unsafe extern "C" fn evaluate_scope_terminate_task_vtable_destroy(p0: *mut EvaluateScopeTerminateTask) {
    (*p0).destroy()
}

unsafe extern "C" fn evaluate_scope_terminate_task_vtable_delete(p0: *mut EvaluateScopeTerminateTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn evaluate_scope_terminate_task_vtable_run(p0: *mut EvaluateScopeTerminateTask) { (*p0).run() }

pub static EVALUATE_SCOPE_TERMINATE_TASK_VTABLE: rt::Const<(rt::VTable<EvaluateScopeTerminateTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvaluateScopeTerminateTaskVtable {
            destroy: evaluate_scope_terminate_task_vtable_destroy,
            delete: evaluate_scope_terminate_task_vtable_delete,
            run: evaluate_scope_terminate_task_vtable_run,
        },
    },));
