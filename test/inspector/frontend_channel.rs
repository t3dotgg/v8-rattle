// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/frontend-channel.h

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{StringBuffer, V8InspectorChannel};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::Eternal;
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, default_delete, enable_shared_from_this, shared_ptr, unique_ptr};
use crate::test_::common::copies::lib::memory::make_unique_send_message_task;
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask};
use crate::test_::inspector::utils::to_v8_string_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl {
    pub base_channel: V8InspectorChannel,
    pub base_enable_shared_from_this: enable_shared_from_this<FrontendChannelImpl>,
    pub task_runner: *mut TaskRunner,
    pub context_group_id: i32,
    /// We make this eternal because we don't know on which thread the
    /// FrontendChannelImpl will be destroyed.
    pub function: Eternal<Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageTask {
    pub base: TaskRunnerTask,
    pub channel: shared_ptr<FrontendChannelImpl>,
    pub message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
}

impl SendMessageTask {
    #[inline]
    pub unsafe fn new(
        mut channel: shared_ptr<FrontendChannelImpl>,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> Self {
        let _channel = rt::guard(&raw mut channel);
        let _message = rt::guard(&raw mut message);
        let mut this = Self {
            base: TaskRunnerTask::new(),
            channel: <shared_ptr<FrontendChannelImpl>>::new_move(&raw mut channel),
            message: unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message),
        };
        this.base.vptr = rt::table!(SEND_MESSAGE_TASK_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SendMessageTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SEND_MESSAGE_TASK_VTABLE);
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy::<(), (), ()>(&raw mut (*this).message);
        <shared_ptr<FrontendChannelImpl>>::destroy(&raw mut (*this).channel);
        TaskRunnerTask::destroy(this as *mut TaskRunnerTask);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::get_default_context(data, (*(*this).channel.arrow()).context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let mut message = Local::<Value>::from_local(to_v8_string_string_view(
            InspectorIsolateData::isolate(data),
            &StringBuffer::string((*this).message.arrow()),
        ));
        let result = Function::call(
            Local::<Function>::arrow(&Eternal::<Function>::get(
                &raw const (*(*this).channel.arrow()).function,
                InspectorIsolateData::isolate(data),
            )),
            context,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
            1,
            &raw mut message,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageTaskVtable {
    pub destroy: unsafe fn(*mut SendMessageTask),
    pub delete: unsafe fn(*mut SendMessageTask),
    pub is_priority_task: unsafe fn(*mut SendMessageTask) -> bool,
    pub run: unsafe fn(*mut SendMessageTask, *mut InspectorIsolateData),
}

impl FrontendChannelImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        task_runner: *mut TaskRunner,
        context_group_id: i32,
        isolate: *mut Isolate,
        function: Local<Function>,
    ) {
        *(this as *mut V8InspectorChannel) = V8InspectorChannel::new();
        (*this).base_enable_shared_from_this = enable_shared_from_this::<Self>::new();
        (*this).base_channel.vptr = rt::table!(FRONTEND_CHANNEL_IMPL_VTABLE);
        (*this).task_runner = task_runner;
        (*this).context_group_id = context_group_id;
        Eternal::<Function>::construct(&raw mut (*this).function, isolate, function);
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const FrontendChannelImplVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        enable_shared_from_this::<Self>::destroy(&raw mut (*this).base_enable_shared_from_this);
        V8InspectorChannel::destroy(this as *mut V8InspectorChannel);
    }

    #[inline]
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        TaskRunner::append(
            (*this).task_runner,
            unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
                unique_ptr<SendMessageTask, default_delete<SendMessageTask>>,
                SendMessageTask,
            >(
                &mut rt::scoped(make_unique_send_message_task(
                    &mut rt::scoped(enable_shared_from_this::<Self>::shared_from_this(
                        &raw mut (*this).base_enable_shared_from_this,
                    ))
                    .0,
                    &raw mut message,
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn send_notification(
        this: *mut Self,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        TaskRunner::append(
            (*this).task_runner,
            unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr::<
                unique_ptr<SendMessageTask, default_delete<SendMessageTask>>,
                SendMessageTask,
            >(
                &mut rt::scoped(make_unique_send_message_task(
                    &mut rt::scoped(enable_shared_from_this::<Self>::shared_from_this(
                        &raw mut (*this).base_enable_shared_from_this,
                    ))
                    .0,
                    &raw mut message,
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
}

pub static SEND_MESSAGE_TASK_VTABLE: rt::Const<(rt::VTable<SendMessageTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SendMessageTaskVtable {
        destroy: SendMessageTask::destroy,
        delete: |p0| unsafe {
            SendMessageTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: SendMessageTask::is_priority_task,
        run: SendMessageTask::run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImplVtable {
    pub destroy: unsafe fn(*mut FrontendChannelImpl),
    pub delete: unsafe fn(*mut FrontendChannelImpl),
    pub send_response: unsafe fn(*mut FrontendChannelImpl, i32, usize),
    pub send_notification: unsafe fn(*mut FrontendChannelImpl, usize),
    pub flush_protocol_notifications: unsafe fn(*mut FrontendChannelImpl),
}

pub static FRONTEND_CHANNEL_IMPL_VTABLE: rt::Const<(rt::VTable<FrontendChannelImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrontendChannelImplVtable {
            destroy: FrontendChannelImpl::destroy,
            delete: |p0| unsafe {
                FrontendChannelImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| unsafe { FrontendChannelImpl::send_response(p0, p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { FrontendChannelImpl::send_notification(p0, rt::same_bytes(p1)) },
            flush_protocol_notifications: FrontendChannelImpl::flush_protocol_notifications,
        },
    },));

rt::forward!(FrontendChannelImpl as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);
rt::forward!(SendMessageTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
