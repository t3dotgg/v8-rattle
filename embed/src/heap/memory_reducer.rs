// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-reducer.cc, src/heap/memory-reducer.h
// What libv8.so has in another form than src/heap/memory_reducer.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithHeap_2;

unsafe extern "C" fn memory_reducer_timer_task_vtable_destroy(p0: *mut Task) {
    MemoryReducerTimerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task)) as *mut MemoryReducerTimerTask
    )
}

unsafe extern "C" fn memory_reducer_timer_task_vtable_delete(p0: *mut Task) {
    MemoryReducerTimerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task)) as *mut MemoryReducerTimerTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn memory_reducer_timer_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerTimerTaskVtable {
            destroy: MemoryReducerTimerTask::destroy,
            delete: |p0| unsafe {
                MemoryReducerTimerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: MemoryReducerTimerTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MemoryReducerTimerTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: memory_reducer_timer_task_vtable_destroy,
            delete: memory_reducer_timer_task_vtable_delete,
            run: memory_reducer_timer_task_vtable_run,
        },
    },
));

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_destroy(p0: *mut Task) {
    LimitBasedMemoryReducerTimerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
            as *mut LimitBasedMemoryReducerTimerTask,
    )
}

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_delete(p0: *mut Task) {
    LimitBasedMemoryReducerTimerTask::destroy(
        (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
            as *mut LimitBasedMemoryReducerTimerTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LimitBasedMemoryReducerTimerTaskVtable {
            destroy: LimitBasedMemoryReducerTimerTask::destroy,
            delete: |p0| unsafe {
                LimitBasedMemoryReducerTimerTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: LimitBasedMemoryReducerTimerTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: limit_based_memory_reducer_timer_task_vtable_destroy,
            delete: limit_based_memory_reducer_timer_task_vtable_delete,
            run: limit_based_memory_reducer_timer_task_vtable_run,
        },
    },
));

rt::forward!(MemoryReducer as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

rt::forward!(LimitBasedMemoryReducer as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
