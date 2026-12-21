// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/frontend-channel.h

use std::ptr;
use crate::include::v8_context::ContextScope;
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{StringBuffer, V8InspectorChannel};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::Eternal;
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, enable_shared_from_this, shared_ptr, unique_ptr};
use crate::test_::common::copies::lib::memory::make_unique_send_message_task;
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunnerTask};
use crate::test_::inspector::utils::to_v8_string_string_view;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl {
    pub base_channel: V8InspectorChannel,
    pub base_enable_shared_from_this: enable_shared_from_this<FrontendChannelImpl>,
    pub task_runner: Ptr<TaskRunner>,
    pub context_group_id: i32,
    /// We make this eternal because we don't know on which thread the
    /// FrontendChannelImpl will be destroyed.
    pub function: Eternal<Function>,
}

rt::derives!(FrontendChannelImpl, base_channel: V8InspectorChannel);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SendMessageTask {
    pub base: TaskRunnerTask,
    pub channel: shared_ptr<FrontendChannelImpl>,
    pub message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
}

rt::derives!(SendMessageTask, base: TaskRunnerTask);

impl SendMessageTask {
    #[inline]
    pub unsafe fn new(
        mut channel: shared_ptr<FrontendChannelImpl>,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> Self {
        let _channel = rt::guard(channel.p());
        let _message = rt::guard(message.p());
        let mut this = Self {
            base: TaskRunnerTask::new(),
            channel: shared_ptr::new_move(channel.p()),
            message: unique_ptr::new_move(message.p()),
        };
        this.vptr = Ptr::new(rt::table!(SEND_MESSAGE_TASK_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SendMessageTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SEND_MESSAGE_TASK_VTABLE));
        self.message.destroy::<(), (), (), ()>();
        self.channel.destroy();
        TaskRunnerTask::destroy(self);
    }

    #[inline]
    pub unsafe fn is_priority_task(&self) -> bool { false }

    #[inline]
    pub unsafe fn run(&self, data: Ptr<InspectorIsolateData>) {
        let _handle_scope = rt::scoped(HandleScope::new(data.isolate()));
        let context = data.get_default_context(self.channel.context_group_id);
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::RunMicrotasks));
        rt::object!(context_scope = ContextScope::construct(context));
        let mut message =
            Local::<Value>::from_local(to_v8_string_string_view(data.isolate(), Ptr::to(&mut self.message.string())));
        let result = self.channel.function.get(data.isolate()).call(
            context,
            Local::from_local_object(context.global()),
            1,
            message.p(),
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
        &self,
        task_runner: Ptr<TaskRunner>,
        context_group_id: i32,
        isolate: Ptr<Isolate>,
        function: Local<Function>,
    ) {
        *self.p().cast::<V8InspectorChannel>().m() = V8InspectorChannel::new();
        self.m().base_enable_shared_from_this = enable_shared_from_this::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(FRONTEND_CHANNEL_IMPL_VTABLE));
        self.m().task_runner = task_runner;
        self.m().context_group_id = context_group_id;
        self.function.construct(isolate, function);
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<FrontendChannelImplVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_enable_shared_from_this.destroy();
        V8InspectorChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        self.task_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_send_message_task(
                    Ptr::to(&mut rt::scoped(self.base_enable_shared_from_this.shared_from_this()).0),
                    message.p(),
                ))
                .0,
            ),
        ));
    }

    #[inline]
    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        self.task_runner.append(unique_ptr::<TaskRunnerTask, default_delete<TaskRunnerTask>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique_send_message_task(
                    Ptr::to(&mut rt::scoped(self.base_enable_shared_from_this.shared_from_this()).0),
                    message.p(),
                ))
                .0,
            ),
        ));
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
}

pub static SEND_MESSAGE_TASK_VTABLE: rt::Const<(rt::VTable<SendMessageTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SendMessageTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_priority_task: |p0| unsafe { (*p0).is_priority_task() },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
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
        type_info: ptr::null(),
        slots: FrontendChannelImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
            send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },));
