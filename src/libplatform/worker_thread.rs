// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/worker-thread.cc, src/libplatform/worker-thread.h

use std::ptr;
use crate::include::v8_platform::Task;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::libplatform::task_queue::TaskQueue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread {
    pub base: Thread,
    pub queue: *mut TaskQueue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThreadVtable {
    pub destroy: unsafe fn(*mut WorkerThread),
    pub delete: unsafe fn(*mut WorkerThread),
    pub run: unsafe fn(*mut WorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WorkerThread),
    pub dispatch: unsafe fn(*mut WorkerThread),
}

impl rt::Destroy for WorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerThread) { WorkerThread::destroy(this) }
}

pub static WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkerThreadVtable {
        destroy: WorkerThread::destroy,
        delete: |p0| unsafe {
            WorkerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: WorkerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl WorkerThread {
    pub unsafe fn construct(this: *mut Self, queue: *mut TaskQueue) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"V8 WorkerThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(WORKER_THREAD_VTABLE);
        (*this).queue = queue;
        check!(Thread::start(this as *mut Thread), c"Start()");
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(WORKER_THREAD_VTABLE);
        Thread::join(this as *mut Thread);
        Thread::destroy(this as *mut Thread);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Thread implementation.
    pub unsafe fn run(this: *mut Self) {
        loop {
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = TaskQueue::get_next((*this).queue));
            if !task.to_bool() {
                break;
            }
            Task::run(task.arrow());
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/worker_thread.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
