// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-pool.cc, src/heap/memory-pool.h
// What libv8.so has in another form than src/heap/memory_pool.rs, or alone.

use super::*;

unsafe extern "C" fn release_pooled_chunks_task_vtable_destroy(p0: *mut Task) {
    ReleasePooledChunksTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut ReleasePooledChunksTask
    )
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_delete(p0: *mut Task) {
    ReleasePooledChunksTask::destroy(
        (p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut ReleasePooledChunksTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(ReleasePooledChunksTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn release_pooled_chunks_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static RELEASE_POOLED_CHUNKS_TASK_VTABLE: rt::Const<(
    rt::VTable<ReleasePooledChunksTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReleasePooledChunksTaskVtable {
            destroy: ReleasePooledChunksTask::destroy,
            delete: |p0| unsafe {
                ReleasePooledChunksTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ReleasePooledChunksTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ReleasePooledChunksTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: release_pooled_chunks_task_vtable_destroy,
            delete: release_pooled_chunks_task_vtable_delete,
            run: release_pooled_chunks_task_vtable_run,
        },
    },
));
