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
use crate::include::cppgc::allocation::make_garbage_collected_15;
use crate::include::v8_inspector::{V8InspectorChannelVtable, V8InspectorClientVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorImplVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub delete: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub context_created: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8ContextInfo),
    pub context_destroyed: unsafe extern "C" fn(*mut V8InspectorImpl, usize),
    pub reset_context_group: unsafe extern "C" fn(*mut V8InspectorImpl, i32),
    pub context_by_id: unsafe extern "C" fn(*mut V8InspectorImpl, i32) -> usize,
    pub unique_debugger_id: unsafe extern "C" fn(*mut V8InspectorImpl, i32) -> V8DebuggerId,
    pub isolate_id: unsafe extern "C" fn(*mut V8InspectorImpl) -> usize,
    pub idle_started: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub idle_finished: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub async_task_scheduled: unsafe extern "C" fn(*mut V8InspectorImpl, StringView, *mut rt::c_void, bool),
    pub async_task_canceled: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_started: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub async_task_finished: unsafe extern "C" fn(*mut V8InspectorImpl, *mut rt::c_void),
    pub all_async_tasks_canceled: unsafe extern "C" fn(*mut V8InspectorImpl),
    pub store_current_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, StringView) -> V8StackTraceId,
    pub external_async_task_started: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub external_async_task_finished: unsafe extern "C" fn(*mut V8InspectorImpl, *const V8StackTraceId),
    pub exception_thrown: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        usize,
        StringView,
        usize,
        StringView,
        StringView,
        u32,
        u32,
        usize,
        i32,
    ) -> u32,
    pub exception_revoked: unsafe extern "C" fn(*mut V8InspectorImpl, usize, u32, StringView),
    pub associate_exception_data: unsafe extern "C" fn(*mut V8InspectorImpl, usize, usize, usize, usize) -> bool,
    pub connect:
        unsafe extern "C" fn(*mut V8InspectorImpl, i32, *mut V8InspectorChannel, StringView, u32, u32) -> usize,
    pub connect_shared: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> shared_ptr<V8InspectorSession>,
    pub connect_shared_2: unsafe extern "C" fn(
        *mut V8InspectorImpl,
        i32,
        *mut ManagedChannel,
        StringView,
        u32,
        u32,
        *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession>,
    pub create_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, usize) -> usize,
    pub capture_stack_trace: unsafe extern "C" fn(*mut V8InspectorImpl, bool) -> usize,
}

unsafe extern "C" fn v8_inspector_impl_vtable_destroy(p0: *mut V8InspectorImpl) { V8InspectorImpl::destroy(p0) }

unsafe extern "C" fn v8_inspector_impl_vtable_delete(p0: *mut V8InspectorImpl) {
    V8InspectorImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_created(p0: *mut V8InspectorImpl, p1: *const V8ContextInfo) {
    V8InspectorImpl::context_created(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_destroyed(p0: *mut V8InspectorImpl, p1: usize) {
    V8InspectorImpl::context_destroyed(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_reset_context_group(p0: *mut V8InspectorImpl, p1: i32) {
    V8InspectorImpl::reset_context_group(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_context_by_id(p0: *mut V8InspectorImpl, p1: i32) -> usize {
    rt::same_bytes(V8InspectorImpl::context_by_id(p0, p1))
}

unsafe extern "C" fn v8_inspector_impl_vtable_unique_debugger_id(p0: *mut V8InspectorImpl, p1: i32) -> V8DebuggerId {
    V8InspectorImpl::unique_debugger_id(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_isolate_id(p0: *mut V8InspectorImpl) -> usize {
    V8InspectorImpl::isolate_id(p0)
}

unsafe extern "C" fn v8_inspector_impl_vtable_idle_started(p0: *mut V8InspectorImpl) {
    V8InspectorImpl::idle_started(p0)
}

unsafe extern "C" fn v8_inspector_impl_vtable_idle_finished(p0: *mut V8InspectorImpl) {
    V8InspectorImpl::idle_finished(p0)
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_scheduled(
    p0: *mut V8InspectorImpl,
    p1: StringView,
    p2: *mut rt::c_void,
    p3: bool,
) {
    V8InspectorImpl::async_task_scheduled(p0, p1, p2, p3)
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_canceled(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    V8InspectorImpl::async_task_canceled(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_started(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    V8InspectorImpl::async_task_started(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_async_task_finished(p0: *mut V8InspectorImpl, p1: *mut rt::c_void) {
    V8InspectorImpl::async_task_finished(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_all_async_tasks_canceled(p0: *mut V8InspectorImpl) {
    V8InspectorImpl::all_async_tasks_canceled(p0)
}

unsafe extern "C" fn v8_inspector_impl_vtable_store_current_stack_trace(
    p0: *mut V8InspectorImpl,
    p1: StringView,
) -> V8StackTraceId {
    V8InspectorImpl::store_current_stack_trace(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_external_async_task_started(
    p0: *mut V8InspectorImpl,
    p1: *const V8StackTraceId,
) {
    V8InspectorImpl::external_async_task_started(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_external_async_task_finished(
    p0: *mut V8InspectorImpl,
    p1: *const V8StackTraceId,
) {
    V8InspectorImpl::external_async_task_finished(p0, p1)
}

unsafe extern "C" fn v8_inspector_impl_vtable_exception_thrown(
    p0: *mut V8InspectorImpl,
    p1: usize,
    p2: StringView,
    p3: usize,
    p4: StringView,
    p5: StringView,
    p6: u32,
    p7: u32,
    p8: usize,
    p9: i32,
) -> u32 {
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
}

unsafe extern "C" fn v8_inspector_impl_vtable_exception_revoked(
    p0: *mut V8InspectorImpl,
    p1: usize,
    p2: u32,
    p3: StringView,
) {
    V8InspectorImpl::exception_revoked(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn v8_inspector_impl_vtable_associate_exception_data(
    p0: *mut V8InspectorImpl,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> bool {
    V8InspectorImpl::associate_exception_data(
        p0,
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        rt::same_bytes(p4),
    )
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
) -> usize {
    rt::same_bytes(V8InspectorImpl::connect(
        p0,
        p1,
        p2,
        p3,
        ClientTrustLevel::from_raw(p4),
        SessionPauseState::from_raw(p5),
    ))
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect_shared(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
) -> shared_ptr<V8InspectorSession> {
    V8InspectorImpl::connect_shared(p0, p1, p2, p3, ClientTrustLevel::from_raw(p4), SessionPauseState::from_raw(p5))
}

unsafe extern "C" fn v8_inspector_impl_vtable_connect_shared_2(
    p0: *mut V8InspectorImpl,
    p1: i32,
    p2: *mut ManagedChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
    p6: *mut V8EmbedderState,
) -> shared_ptr<V8InspectorSession> {
    V8InspectorImpl::connect_shared_managed_channel(
        p0,
        p1,
        p2,
        p3,
        ClientTrustLevel::from_raw(p4),
        SessionPauseState::from_raw(p5),
        p6,
    )
}

unsafe extern "C" fn v8_inspector_impl_vtable_create_stack_trace(p0: *mut V8InspectorImpl, p1: usize) -> usize {
    rt::same_bytes(V8InspectorImpl::create_stack_trace(p0, rt::same_bytes(p1)))
}

unsafe extern "C" fn v8_inspector_impl_vtable_capture_stack_trace(p0: *mut V8InspectorImpl, p1: bool) -> usize {
    rt::same_bytes(V8InspectorImpl::capture_stack_trace(p0, p1))
}

pub static V8_INSPECTOR_IMPL_VTABLE: rt::Const<(rt::VTable<V8InspectorImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    let r = V8Inspector::create(i0 as *mut Isolate, i1 as *mut V8InspectorClient);
    let w_r = rt::c_words::<unique_ptr<V8Inspector, default_delete<V8Inspector>>, 1>(r);
    w_r[0]
}

impl ChannelWrapper {
    #[inline]
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        ((**((*this).channel as *const *const V8InspectorChannelVtable)).send_response)(
            (*this).channel,
            call_id,
            rt::same_bytes(unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message)),
        );
    }

    #[inline]
    pub unsafe fn send_notification(
        this: *mut Self,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        ((**((*this).channel as *const *const V8InspectorChannelVtable)).send_notification)(
            (*this).channel,
            rt::same_bytes(unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message)),
        );
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        ((**((*this).channel as *const *const V8InspectorChannelVtable)).flush_protocol_notifications)((*this).channel);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChannelWrapperVtable {
    pub destroy: unsafe extern "C" fn(*mut ChannelWrapper),
    pub delete: unsafe extern "C" fn(*mut ChannelWrapper),
    pub send_response: unsafe extern "C" fn(*mut ChannelWrapper, i32, usize),
    pub send_notification: unsafe extern "C" fn(*mut ChannelWrapper, usize),
    pub flush_protocol_notifications: unsafe extern "C" fn(*mut ChannelWrapper),
    pub trace: unsafe extern "C" fn(*const ChannelWrapper, *mut Visitor),
}

unsafe extern "C" fn channel_wrapper_vtable_destroy(p0: *mut ChannelWrapper) { ChannelWrapper::destroy(p0) }

unsafe extern "C" fn channel_wrapper_vtable_delete(p0: *mut ChannelWrapper) {
    ChannelWrapper::destroy(p0);
    GarbageCollected::<ManagedChannel>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn channel_wrapper_vtable_send_response(p0: *mut ChannelWrapper, p1: i32, p2: usize) {
    ChannelWrapper::send_response(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn channel_wrapper_vtable_send_notification(p0: *mut ChannelWrapper, p1: usize) {
    ChannelWrapper::send_notification(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn channel_wrapper_vtable_flush_protocol_notifications(p0: *mut ChannelWrapper) {
    ChannelWrapper::flush_protocol_notifications(p0)
}

unsafe extern "C" fn channel_wrapper_vtable_trace(p0: *const ChannelWrapper, p1: *mut Visitor) {
    ManagedChannel::trace(p0 as *const ManagedChannel, p1)
}

pub static CHANNEL_WRAPPER_VTABLE: rt::Const<(rt::VTable<ChannelWrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
        ((**(this as *const *const V8InspectorImplVtable)).connect_shared_2)(
            this,
            context_group_id,
            wrapped_channel as *mut ManagedChannel,
            state,
            client_trust_level as u32,
            pause_state as u32,
            &mut rt::scoped(V8EmbedderState::new()).0,
        )
    }
}

impl V8InspectorImpl {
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
            V8ConsoleMessage::create_for_exception(((**((*this).m_client as *const *const V8InspectorClientVtable)).current_time_ms)((*this).m_client), {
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

    pub unsafe fn exception_revoked(this: *mut Self, context: Local<Context>, exception_id: u32, message: StringView) {
        let group_id = Self::context_group_id(this, context);
        if group_id == 0 {
            return;
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, console_message = {
            rt::temp!(t, String16);
            V8ConsoleMessage::create_for_revoked_exception(((**((*this).m_client as *const *const V8InspectorClientVtable)).current_time_ms)((*this).m_client), {
                to_string16(t.p(), &raw const message);
                t.live()
            }, exception_id)
        });
        V8ConsoleMessageStorage::add_message(
            Self::ensure_console_message_storage(this, group_id),
            unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut console_message),
        );
    }

    pub unsafe fn console(this: *mut Self) -> *mut V8Console {
        if !BasicPersistent::<V8Console, StrongPersistentPolicy>::to_bool(&raw const (*this).m_console) {
            BasicPersistent::<V8Console, StrongPersistentPolicy>::assign_2(
                &raw mut (*this).m_console,
                make_garbage_collected_15::<Self, V8Console>(
                    CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).m_isolate)),
                    &mut { this },
                ),
            );
        }
        BasicPersistent::<V8Console, StrongPersistentPolicy>::get(&raw const (*this).m_console)
    }

    pub unsafe fn generate_unique_id(this: *mut Self) -> isize {
        let mut id: isize =
            ((**((*this).m_client as *const *const V8InspectorClientVtable)).generate_unique_id)((*this).m_client);
        if id == 0 {
            id = get_next_random_int64((*this).m_isolate);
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
    EvaluateScopeTerminateTask::destroy(p0)
}

unsafe extern "C" fn evaluate_scope_terminate_task_vtable_delete(p0: *mut EvaluateScopeTerminateTask) {
    EvaluateScopeTerminateTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn evaluate_scope_terminate_task_vtable_run(p0: *mut EvaluateScopeTerminateTask) {
    EvaluateScopeTerminateTask::run(p0)
}

pub static EVALUATE_SCOPE_TERMINATE_TASK_VTABLE: rt::Const<(rt::VTable<EvaluateScopeTerminateTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EvaluateScopeTerminateTaskVtable {
            destroy: evaluate_scope_terminate_task_vtable_destroy,
            delete: evaluate_scope_terminate_task_vtable_delete,
            run: evaluate_scope_terminate_task_vtable_run,
        },
    },));
