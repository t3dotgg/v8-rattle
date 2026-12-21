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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerThread {
    pub base: Thread,
    pub queue: Ptr<TaskQueue>,
}

rt::derives!(WorkerThread, base: Thread);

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
    unsafe fn destroy(this: *mut WorkerThread) { WorkerThread::destroy(&*this) }
}

pub static WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WorkerThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

impl WorkerThread {
    pub unsafe fn construct(&self, queue: Ptr<TaskQueue>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"V8 WorkerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_VTABLE));
        self.m().queue = queue;
        check!(self.start(), c"Start()");
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WORKER_THREAD_VTABLE));
        self.join();
        Thread::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Thread implementation.
    pub unsafe fn run(&self) {
        loop {
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = self.queue.get_next());
            if !task.to_bool() {
                break;
            }
            task.run();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/worker_thread.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
