// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-balancer.cc, src/heap/memory-balancer.h
// What libv8.so has in another form than src/heap/memory_balancer.rs, or alone.

use super::*;

unsafe extern "C" fn heartbeat_task_vtable_destroy(p0: *mut Task) {
    HeartbeatTask::destroy((p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut HeartbeatTask)
}

unsafe extern "C" fn heartbeat_task_vtable_delete(p0: *mut Task) {
    HeartbeatTask::destroy((p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut HeartbeatTask);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(HeartbeatTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn heartbeat_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static HEARTBEAT_TASK_VTABLE: rt::Const<(rt::VTable<HeartbeatTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: HeartbeatTaskVtable {
                destroy: HeartbeatTask::destroy,
                delete: |p0| unsafe {
                    HeartbeatTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: HeartbeatTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(HeartbeatTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: heartbeat_task_vtable_destroy,
                delete: heartbeat_task_vtable_delete,
                run: heartbeat_task_vtable_run,
            },
        },
    ));
