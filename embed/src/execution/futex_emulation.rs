// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h
// What libv8.so has in another form than src/execution/futex_emulation.rs, or alone.

use super::*;

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_destroy(p0: *mut Task) {
    ResolveAsyncWaiterPromisesTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
            as *mut ResolveAsyncWaiterPromisesTask,
    )
}

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_delete(p0: *mut Task) {
    ResolveAsyncWaiterPromisesTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
            as *mut ResolveAsyncWaiterPromisesTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE: rt::Const<(
    rt::VTable<ResolveAsyncWaiterPromisesTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ResolveAsyncWaiterPromisesTaskVtable {
            destroy: ResolveAsyncWaiterPromisesTask::destroy,
            delete: |p0| unsafe {
                ResolveAsyncWaiterPromisesTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ResolveAsyncWaiterPromisesTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: resolve_async_waiter_promises_task_vtable_destroy,
            delete: resolve_async_waiter_promises_task_vtable_delete,
            run: resolve_async_waiter_promises_task_vtable_run,
        },
    },
));

unsafe extern "C" fn async_waiter_timeout_task_vtable_destroy(p0: *mut Task) {
    AsyncWaiterTimeoutTask::destroy(
        (p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task)) as *mut AsyncWaiterTimeoutTask
    )
}

unsafe extern "C" fn async_waiter_timeout_task_vtable_delete(p0: *mut Task) {
    AsyncWaiterTimeoutTask::destroy(
        (p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task)) as *mut AsyncWaiterTimeoutTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn async_waiter_timeout_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static ASYNC_WAITER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncWaiterTimeoutTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncWaiterTimeoutTaskVtable {
            destroy: AsyncWaiterTimeoutTask::destroy,
            delete: |p0| unsafe {
                AsyncWaiterTimeoutTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: AsyncWaiterTimeoutTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncWaiterTimeoutTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: async_waiter_timeout_task_vtable_destroy,
            delete: async_waiter_timeout_task_vtable_delete,
            run: async_waiter_timeout_task_vtable_run,
        },
    },
));
