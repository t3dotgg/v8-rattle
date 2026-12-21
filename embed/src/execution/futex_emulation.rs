// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/futex-emulation.cc, src/execution/futex-emulation.h
// What libv8.so has in another form than src/execution/futex_emulation.rs, or alone.

use super::*;

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
        .cast::<ResolveAsyncWaiterPromisesTask>()
        .destroy()
}

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task))
        .cast::<ResolveAsyncWaiterPromisesTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn resolve_async_waiter_promises_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static RESOLVE_ASYNC_WAITER_PROMISES_TASK_VTABLE: rt::Const<(
    rt::VTable<ResolveAsyncWaiterPromisesTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ResolveAsyncWaiterPromisesTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ResolveAsyncWaiterPromisesTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: resolve_async_waiter_promises_task_vtable_destroy,
            delete: resolve_async_waiter_promises_task_vtable_delete,
            run: resolve_async_waiter_promises_task_vtable_run,
        },
    },
));

unsafe extern "C" fn async_waiter_timeout_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
        .cast::<AsyncWaiterTimeoutTask>()
        .destroy()
}

unsafe extern "C" fn async_waiter_timeout_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task))
        .cast::<AsyncWaiterTimeoutTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(AsyncWaiterTimeoutTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn async_waiter_timeout_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static ASYNC_WAITER_TIMEOUT_TASK_VTABLE: rt::Const<(
    rt::VTable<AsyncWaiterTimeoutTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncWaiterTimeoutTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AsyncWaiterTimeoutTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: async_waiter_timeout_task_vtable_destroy,
            delete: async_waiter_timeout_task_vtable_delete,
            run: async_waiter_timeout_task_vtable_run,
        },
    },
));
