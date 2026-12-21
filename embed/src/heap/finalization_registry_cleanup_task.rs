// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/finalization-registry-cleanup-task.cc, src/heap/finalization-registry-cleanup-task.h
// What libv8.so has in another form than src/heap/finalization_registry_cleanup_task.rs, or alone.

use super::*;
use crate::include::v8_platform::Task;

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
        .cast::<FinalizationRegistryCleanupTask>()
        .destroy()
}

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
        .cast::<FinalizationRegistryCleanupTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE: rt::Const<(
    rt::VTable<FinalizationRegistryCleanupTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FinalizationRegistryCleanupTaskVtable {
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
        offset_to_top: -(offset_of!(FinalizationRegistryCleanupTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: finalization_registry_cleanup_task_vtable_destroy,
            delete: finalization_registry_cleanup_task_vtable_delete,
            run: finalization_registry_cleanup_task_vtable_run,
        },
    },
));
