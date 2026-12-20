// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/worker-thread.cc, src/libplatform/worker-thread.h

use crate::include::v8_platform::Task_vtable;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::libplatform::task_queue::TaskQueue;

impl WorkerThread {
    pub unsafe fn ctor(this: *mut Self, queue: *mut TaskQueue) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"V8 WorkerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).queue_ = queue;
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        Thread::Join(this as *mut Thread);
        Thread::dtor(this as *mut Thread);
    }

    /// Thread implementation.
    pub unsafe fn Run(this: *mut Self) {
        loop {
            let mut task = TaskQueue::GetNext((*this).queue_);
            let _task = rt::guard(&raw mut task);
            if !task.to_bool() {
                break;
            }
            let this_1 = task.op_arrow();
            ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread {
    pub base: Thread,
    pub queue_: *mut TaskQueue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread_vtable {
    pub destroy: unsafe fn(*mut WorkerThread),
    pub delete: unsafe fn(*mut WorkerThread),
    pub Run: unsafe fn(*mut WorkerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut WorkerThread),
    pub Dispatch: unsafe fn(*mut WorkerThread),
}

impl rt::Destroy for WorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerThread) { WorkerThread::dtor(this) }
}

pub static WorkerThread_VTABLE: rt::Const<(rt::VTable<WorkerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkerThread_vtable {
        destroy: WorkerThread::dtor,
        delete: |p0| unsafe {
            WorkerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: WorkerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));
