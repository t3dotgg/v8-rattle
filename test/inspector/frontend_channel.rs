// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/frontend-channel.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_function::Function;
use crate::include::v8_inspector::{StringBuffer, StringBuffer_vtable, V8Inspector_Channel};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local_Context, Local_Function, Local_Value, MaybeLocal_Value};
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_StringBuffer;
use crate::test_::common::copies::include::v8_persistent_handle::Eternal_Function;
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    enable_shared_from_this_FrontendChannelImpl, shared_ptr_FrontendChannelImpl,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{make_unique_SendMessageTask_d611, unique_ptr_Task};
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::test_::inspector::task_runner::{TaskRunner, TaskRunner_Task};
use crate::test_::inspector::utils::ToV8String_StringView_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl {
    pub base_Channel: V8Inspector_Channel,
    pub base_enable_shared_from_this_FrontendChannelImpl: enable_shared_from_this_FrontendChannelImpl,
    pub task_runner_: *mut TaskRunner,
    pub context_group_id_: i32,
    // We make this eternal because we don't know on which thread the
    // FrontendChannelImpl will be destroyed.
    pub function_: Eternal_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl_vtable {
    pub destroy: unsafe fn(*mut FrontendChannelImpl),
    pub delete: unsafe fn(*mut FrontendChannelImpl),
    pub sendResponse: unsafe fn(*mut FrontendChannelImpl, i32, usize),
    pub sendNotification: unsafe fn(*mut FrontendChannelImpl, usize),
    pub flushProtocolNotifications: unsafe fn(*mut FrontendChannelImpl),
}

pub static FrontendChannelImpl_VTABLE: rt::Const<(rt::VTable<FrontendChannelImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FrontendChannelImpl_vtable {
            destroy: FrontendChannelImpl::dtor,
            delete: |p0| unsafe {
                FrontendChannelImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| unsafe { FrontendChannelImpl::sendResponse(p0, p1, rt::same_bytes(p2)) },
            sendNotification: |p0, p1| unsafe { FrontendChannelImpl::sendNotification(p0, rt::same_bytes(p1)) },
            flushProtocolNotifications: FrontendChannelImpl::flushProtocolNotifications,
        },
    },));

impl FrontendChannelImpl {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        task_runner: *mut TaskRunner,
        context_group_id: i32,
        isolate: *mut Isolate,
        function: Local_Function,
    ) {
        *(this as *mut V8Inspector_Channel) = V8Inspector_Channel::new();
        (*this).base_enable_shared_from_this_FrontendChannelImpl = enable_shared_from_this_FrontendChannelImpl::new();
        (*this).base_Channel.vptr = &raw const FrontendChannelImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_runner_ = task_runner;
        (*this).context_group_id_ = context_group_id;
        Eternal_Function::ctor_Function(&raw mut (*this).function_, isolate, function);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        enable_shared_from_this_FrontendChannelImpl::dtor(
            &raw mut (*this).base_enable_shared_from_this_FrontendChannelImpl,
        );
        V8Inspector_Channel::dtor(this as *mut V8Inspector_Channel);
    }

    #[inline]
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        TaskRunner::Append(
            (*this).task_runner_,
            unique_ptr_Task::new_SendMessageTask_65d0(
                &mut rt::scoped(make_unique_SendMessageTask_d611(
                    &mut rt::scoped(enable_shared_from_this_FrontendChannelImpl::shared_from_this(
                        &raw mut (*this).base_enable_shared_from_this_FrontendChannelImpl,
                    ))
                    .0,
                    &raw mut message,
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        TaskRunner::Append(
            (*this).task_runner_,
            unique_ptr_Task::new_SendMessageTask_65d0(
                &mut rt::scoped(make_unique_SendMessageTask_d611(
                    &mut rt::scoped(enable_shared_from_this_FrontendChannelImpl::shared_from_this(
                        &raw mut (*this).base_enable_shared_from_this_FrontendChannelImpl,
                    ))
                    .0,
                    &raw mut message,
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl_SendMessageTask {
    pub base: TaskRunner_Task,
    pub channel_: shared_ptr_FrontendChannelImpl,
    pub message_: unique_ptr_StringBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrontendChannelImpl_SendMessageTask_vtable {
    pub destroy: unsafe fn(*mut FrontendChannelImpl_SendMessageTask),
    pub delete: unsafe fn(*mut FrontendChannelImpl_SendMessageTask),
    pub is_priority_task: unsafe fn(*mut FrontendChannelImpl_SendMessageTask) -> bool,
    pub Run: unsafe fn(*mut FrontendChannelImpl_SendMessageTask, *mut InspectorIsolateData),
}

pub static FrontendChannelImpl_SendMessageTask_VTABLE: rt::Const<(
    rt::VTable<FrontendChannelImpl_SendMessageTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FrontendChannelImpl_SendMessageTask_vtable {
        destroy: FrontendChannelImpl_SendMessageTask::dtor,
        delete: |p0| unsafe {
            FrontendChannelImpl_SendMessageTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_priority_task: FrontendChannelImpl_SendMessageTask::is_priority_task,
        Run: FrontendChannelImpl_SendMessageTask::Run,
    },
},));

impl FrontendChannelImpl_SendMessageTask {
    #[inline]
    pub unsafe fn new(mut channel: shared_ptr_FrontendChannelImpl, mut message: unique_ptr_StringBuffer) -> Self {
        let _channel = rt::guard(&raw mut channel);
        let _message = rt::guard(&raw mut message);
        let mut this = Self {
            base: TaskRunner_Task::new(),
            channel_: shared_ptr_FrontendChannelImpl::new_shared_ptr_FrontendChannelImpl_ref(&raw mut channel),
            message_: unique_ptr_StringBuffer::new(&raw mut message),
        };
        this.base.vptr = &raw const FrontendChannelImpl_SendMessageTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FrontendChannelImpl_SendMessageTask_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_StringBuffer::dtor(&raw mut (*this).message_);
        shared_ptr_FrontendChannelImpl::dtor(&raw mut (*this).channel_);
        TaskRunner_Task::dtor(this as *mut TaskRunner_Task);
    }

    #[inline]
    pub unsafe fn is_priority_task(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut InspectorIsolateData) {
        let _handle_scope = rt::scoped(HandleScope::new(InspectorIsolateData::isolate(data)));
        let context = InspectorIsolateData::GetDefaultContext(data, (*(*this).channel_.op_arrow()).context_group_id_);
        let mut microtasks_scope = rt::room!(MicrotasksScope);
        MicrotasksScope::ctor(&raw mut microtasks_scope, context, MicrotasksScope::kRunMicrotasks);
        let _microtasks_scope = rt::guard(&raw mut microtasks_scope);
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut message = Local_Value::new_String_(ToV8String_StringView_ref(InspectorIsolateData::isolate(data), &{
            let this_1 = (*this).message_.op_arrow() as *const StringBuffer;
            ((**(this_1 as *const *const StringBuffer_vtable)).string)(this_1)
        }));
        let mut result = MaybeLocal_Value::new();
        result = Function::Call(
            Local_Function::op_arrow(&Eternal_Function::Get(
                &raw const (*(*this).channel_.op_arrow()).function_,
                InspectorIsolateData::isolate(data),
            )),
            context,
            Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
            1,
            &raw mut message,
        );
    }
}
