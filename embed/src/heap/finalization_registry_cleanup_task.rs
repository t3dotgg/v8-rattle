// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/finalization-registry-cleanup-task.cc, src/heap/finalization-registry-cleanup-task.h
// What libv8.so has in another form than src/heap/finalization_registry_cleanup_task.rs, or alone.

use super::*;
use crate::include::v8_platform::Task;
use crate::lib::memory::ConstructWithHeap_2;

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_destroy(p0: *mut Task) {
    FinalizationRegistryCleanupTask::destroy(
        (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
            as *mut FinalizationRegistryCleanupTask,
    )
}

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_delete(p0: *mut Task) {
    FinalizationRegistryCleanupTask::destroy(
        (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task))
            as *mut FinalizationRegistryCleanupTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(FinalizationRegistryCleanupTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn finalization_registry_cleanup_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static FINALIZATION_REGISTRY_CLEANUP_TASK_VTABLE: rt::Const<(
    rt::VTable<FinalizationRegistryCleanupTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FinalizationRegistryCleanupTaskVtable {
            destroy: FinalizationRegistryCleanupTask::destroy,
            delete: |p0| unsafe {
                FinalizationRegistryCleanupTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: FinalizationRegistryCleanupTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(FinalizationRegistryCleanupTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: finalization_registry_cleanup_task_vtable_destroy,
            delete: finalization_registry_cleanup_task_vtable_delete,
            run: finalization_registry_cleanup_task_vtable_run,
        },
    },
));

rt::forward!(FinalizationRegistryCleanupTask as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
