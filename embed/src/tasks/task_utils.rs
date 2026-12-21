// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/task-utils.cc
// What libv8.so has in another form than src/tasks/task_utils.rs, or alone.

use super::*;
use crate::include::v8_platform::{IdleTask, Task};

unsafe extern "C" fn cancelable_func_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)).cast::<CancelableFuncTask>().destroy()
}

unsafe extern "C" fn cancelable_func_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)).cast::<CancelableFuncTask>().destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn cancelable_func_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static CANCELABLE_FUNC_TASK_VTABLE: rt::Const<(rt::VTable<CancelableFuncTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableFuncTaskVtable {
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
            offset_to_top: -(offset_of!(CancelableFuncTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: cancelable_func_task_vtable_destroy,
                delete: cancelable_func_task_vtable_delete,
                run: cancelable_func_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn cancelable_idle_func_task_vtable_destroy(p0: *mut IdleTask) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
        .cast::<CancelableIdleFuncTask>()
        .destroy()
}

unsafe extern "C" fn cancelable_idle_func_task_vtable_delete(p0: *mut IdleTask) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
        .cast::<CancelableIdleFuncTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn cancelable_idle_func_task_vtable_run(p0: *mut IdleTask, p1: f64) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)).cast::<CancelableIdleTask>().run(p1)
}

pub static CANCELABLE_IDLE_FUNC_TASK_VTABLE: rt::Const<(
    rt::VTable<CancelableIdleFuncTaskVtable>,
    rt::VTable<IdleTaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CancelableIdleFuncTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut CancelableIdleTask).run(p1) },
            run_internal: |p0, p1| unsafe { (*p0).run_internal(p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CancelableIdleFuncTask, base.base_idle_task) as isize),
        type_info: ptr::null(),
        slots: IdleTaskVtable {
            destroy: cancelable_idle_func_task_vtable_destroy,
            delete: cancelable_idle_func_task_vtable_delete,
            run: cancelable_idle_func_task_vtable_run,
        },
    },
));
