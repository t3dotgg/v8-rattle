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
use crate::include::v8_maybe::Dtor;
use crate::lib::functional::__policy_func;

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
            rt::same_bytes(unique_ptr::new_move(&raw mut message)),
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
            rt::same_bytes(unique_ptr::new_move(&raw mut message)),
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
        this: *mut Self,
        context_group_id: i32,
        mut channel: *mut V8InspectorChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
    ) -> shared_ptr<V8InspectorSession> {
        let wrapped_channel = make_garbage_collected_ref::<ChannelWrapper, _>(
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

    pub unsafe fn context_created(this: *mut Self, info: *const V8ContextInfo) {
        (*this).m_last_context_id = (*this).m_last_context_id.wrapping_add(1);
        let context_id = (*this).m_last_context_id;
        let p = rt::operator_new(size_of::<InspectedContext>()) as *mut InspectedContext;
        InspectedContext::construct(p, this, info, context_id);
        let mut context = p;
        *UnorderedMapI32I32::index_copy(&raw mut (*this).m_context_id_to_group_id_map, &raw const context_id) =
            (*info).context_group_id;
        MapI32Isize::insert_pair::<(), (), ()>(
            &raw mut (*this).m_unique_id_to_context_id,
            &mut make_pair(v8_debugger_id::V8DebuggerId::pair(&InspectedContext::unique_id(context)), context_id),
        );
        let mut context_it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_2(
            &raw mut (*this).m_contexts,
            &raw const (*info).context_group_id,
        );
        if eq(context_it, UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts)) {
            {
                rt::temp!(t, unique_ptr<UnorderedMapInspectedContext, default_delete<UnorderedMapInspectedContext>>);
                rt::temp!(t_2, PairI32ConstI32UnorderedMap);
                let p_2 = &raw const (*info).context_group_id;
                *t.p() = unique_ptr::with_ptr(rt::new_at(
                    rt::operator_new(size_of::<UnorderedMapInspectedContext>()) as *mut UnorderedMapInspectedContext,
                    UnorderedMapInspectedContext::new(),
                ));
                let a = t.live();
                *t_2.p() = make_pair_move(*p_2, a);
                context_it =
                    UnorderedMapI32UnorderedMapUniquePtr::insert_value(&raw mut (*this).m_contexts, t_2.live()).first;
            }
        }
        let context_by_id = &raw const (*context_it.arrow()).second;
        shared_ptr::reset_with_ptr(
            UnorderedMapInspectedContext::index_copy_4((*context_by_id).deref(), &raw const context_id),
            context,
        );
        let context_group_id = (*info).context_group_id;
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                t.p(),
                ContextCreatedClosure { this_: this, context_group_id, context_id, context: &raw mut context },
            );
            Self::for_each_session(this, context_group_id, t.live());
        }
    }
}

impl V8InspectorImpl {
    pub unsafe fn context_collected(this: *mut Self, group_id: i32, context_id: i32) {
        UnorderedMapI32I32::erase_value(&raw mut (*this).m_context_id_to_group_id_map, &raw const context_id);
        let storage_it = UnorderedMapV8ConsoleMessageStorage::find_mut_2(
            &raw mut (*this).m_console_storage_map,
            &raw const group_id,
        );
        if !eq(storage_it, UnorderedMapV8ConsoleMessageStorage::end_mut(&raw mut (*this).m_console_storage_map)) {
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
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                t.p(),
                ContextCollectedClosure { inspected_context: &raw mut inspected_context },
            );
            Self::for_each_session(this, group_id, t.live());
        }
        Self::discard_inspected_context(this, group_id, context_id);
        PromiseHandlerTracker::make_weak_for_context(&raw mut (*this).m_promise_handler_tracker, context_id);
    }
}

impl V8InspectorImpl {
    pub unsafe fn reset_context_group(this: *mut Self, context_group_id: i32) {
        UnorderedMapV8ConsoleMessageStorage::erase_value(
            &raw mut (*this).m_console_storage_map,
            &raw const context_group_id,
        );
        UnorderedMapI32I32::erase_value(&raw mut (*this).m_mute_exceptions_map, &raw const context_group_id);
        let contexts_it =
            UnorderedMapI32UnorderedMapUniquePtr::find_mut_2(&raw mut (*this).m_contexts, &raw const context_group_id);
        // Context might have been removed already by discardContextScript()
        if !eq(contexts_it, UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts)) {
            let range = (*contexts_it.arrow()).second.deref();
            let mut begin = UnorderedMapInspectedContext::begin_mut(range);
            let end = UnorderedMapInspectedContext::end_mut(range);
            while !eq(begin, end) {
                let map_entry = begin.deref() as *const pair<i32, shared_ptr<InspectedContext>>;
                MapI32Isize::erase_value::<TreeNodeI32Isize, allocator<TreeNodeI32Isize>>(
                    &raw mut (*this).m_unique_id_to_context_id,
                    &v8_debugger_id::V8DebuggerId::pair(&InspectedContext::unique_id((*map_entry).second.arrow())),
                );
                __hash_map_iterator::inc(&raw mut begin);
            }
            UnorderedMapI32UnorderedMapUniquePtr::erase(&raw mut (*this).m_contexts, contexts_it);
        }
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                t.p(),
                V8InspectorImplResetContextGroupClosure { _empty: 0 },
            );
            Self::for_each_session(this, context_group_id, t.live());
        }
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
            || *UnorderedMapI32I32::index_copy(&raw mut (*this).m_mute_exceptions_map, &raw const group_id) != 0
        {
            return 0;
        }
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace_impl = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::with_ptr(unique_ptr::release(&raw mut stack_trace) as *mut V8StackTraceImpl));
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
            }, line_number, column_number, unique_ptr::new_move(&raw mut stack_trace_impl), script_id, (*this).m_isolate, {
                to_string16(t_3.p(), &raw const message);
                t_3.live()
            }, InspectedContext::context_id_with_context(context), exception, exception_id)
        });
        V8ConsoleMessageStorage::add_message(
            Self::ensure_console_message_storage(this, group_id),
            unique_ptr::new_move(&raw mut console_message),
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
            unique_ptr::new_move(&raw mut console_message),
        );
    }

    pub unsafe fn for_each_context(
        this: *mut Self,
        context_group_id: i32,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>,
    ) {
        let mut it =
            UnorderedMapI32UnorderedMapUniquePtr::find_mut_2(&raw mut (*this).m_contexts, &raw const context_group_id);
        if eq(it, UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts)) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        vector::reserve(&raw mut ids, UnorderedMapInspectedContext::size((*it.arrow()).second.arrow()));
        let range = (*it.arrow()).second.deref();
        let mut begin = UnorderedMapInspectedContext::begin_mut(range);
        let end = UnorderedMapInspectedContext::end_mut(range);
        while !eq(begin, end) {
            let context_it = begin.deref();
            vector::push_back_copy(&raw mut ids, (*context_it).first);
            __hash_map_iterator::inc(&raw mut begin);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for context_id in rt::each(vector::begin_mut(&raw mut ids).__i, vector::end_mut(&raw mut ids).__i) {
            it = UnorderedMapI32UnorderedMapUniquePtr::find_mut_2(
                &raw mut (*this).m_contexts,
                &raw const context_group_id,
            );
            if eq(it, UnorderedMapI32UnorderedMapUniquePtr::end_mut(&raw mut (*this).m_contexts)) {
                continue;
            }
            let context_it = UnorderedMapInspectedContext::find_mut_3((*it.arrow()).second.arrow(), context_id);
            if !eq(context_it, UnorderedMapInspectedContext::end_mut((*it.arrow()).second.arrow())) {
                function::call_2(callback, (*context_it.arrow()).second.get());
            }
        }
    }

    pub unsafe fn for_each_session(
        this: *mut Self,
        context_group_id: i32,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>,
    ) {
        let mut it = UnorderedMapI32Map::find_mut_3(&raw mut (*this).m_sessions, &raw const context_group_id);
        if eq(it, UnorderedMapI32Map::end_mut(&raw mut (*this).m_sessions)) {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, ids = vector::<i32, allocator<i32>>::new());
        vector::reserve(&raw mut ids, MapV8InspectorSessionImpl::size(&raw const (*it.arrow()).second));
        let range = &raw mut (*it.arrow()).second;
        let mut begin = MapV8InspectorSessionImpl::begin_mut(range);
        let end = MapV8InspectorSessionImpl::end_mut(range);
        while ne(begin, end) {
            let session_it = MapIteratorV8InspectorSessionImpl::deref(&raw const begin);
            vector::push_back_copy(&raw mut ids, (*session_it).first);
            MapIteratorV8InspectorSessionImpl::inc(&raw mut begin);
        }
        // Retrieve by ids each time since |callback| may destroy some contexts.
        for session_id in rt::each(vector::begin_mut(&raw mut ids).__i, vector::end_mut(&raw mut ids).__i) {
            it = UnorderedMapI32Map::find_mut_3(&raw mut (*this).m_sessions, &raw const context_group_id);
            if eq(it, UnorderedMapI32Map::end_mut(&raw mut (*this).m_sessions)) {
                continue;
            }
            let session_it = MapV8InspectorSessionImpl::find_mut(&raw mut (*it.arrow()).second, session_id);
            if ne(session_it, MapV8InspectorSessionImpl::end_mut(&raw mut (*it.arrow()).second)) {
                let _keep_alive = rt::scoped(KeepSessionAliveScope::new(
                    (*MapIteratorV8InspectorSessionImpl::arrow(&raw const session_it)).second,
                ));
                function::call_2(callback, (*MapIteratorV8InspectorSessionImpl::arrow(&raw const session_it)).second);
            }
        }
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

rt::forward!(CancelToken as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
        type_info: ptr::null(),
        slots: EvaluateScopeTerminateTaskVtable {
            destroy: evaluate_scope_terminate_task_vtable_destroy,
            delete: evaluate_scope_terminate_task_vtable_delete,
            run: evaluate_scope_terminate_task_vtable_run,
        },
    },));
