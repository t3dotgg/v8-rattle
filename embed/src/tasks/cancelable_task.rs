// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/cancelable-task.cc, src/tasks/cancelable-task.h
// What libv8.so has in another form than src/tasks/cancelable_task.rs, or alone.

use super::*;

unsafe extern "C" fn cancelable_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().destroy()
}

unsafe extern "C" fn cancelable_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<rt::c_void>());
}

unsafe extern "C" fn cancelable_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static CANCELABLE_TASK_VTABLE: rt::Const<(rt::VTable<CancelableTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { (*p0).run() },
                run_internal: |p0| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableTask, base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: cancelable_task_vtable_destroy,
                delete: cancelable_task_vtable_delete,
                run: cancelable_task_vtable_run,
            },
        },
    ));

unsafe extern "C" fn cancelable_idle_task_vtable_destroy(p0: *mut IdleTask) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)).cast::<CancelableIdleTask>().destroy()
}

unsafe extern "C" fn cancelable_idle_task_vtable_delete(p0: *mut IdleTask) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)).cast::<CancelableIdleTask>().destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn cancelable_idle_task_vtable_run(p0: *mut IdleTask, p1: f64) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)).cast::<CancelableIdleTask>().run(p1)
}

pub static CANCELABLE_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<CancelableIdleTaskVtable>, rt::VTable<IdleTaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableIdleTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0, p1| unsafe { (*p0).run(p1) },
                run_internal: |p0, p1| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableIdleTask, base_idle_task) as isize),
            type_info: ptr::null(),
            slots: IdleTaskVtable {
                destroy: cancelable_idle_task_vtable_destroy,
                delete: cancelable_idle_task_vtable_delete,
                run: cancelable_idle_task_vtable_run,
            },
        },
    ));
