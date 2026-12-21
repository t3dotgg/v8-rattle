// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-reducer.cc, src/heap/memory-reducer.h
// What libv8.so has in another form than src/heap/memory_reducer.rs, or alone.

use super::*;

unsafe extern "C" fn memory_reducer_timer_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MemoryReducerTimerTask, base.base_task))
        .cast::<MemoryReducerTimerTask>()
        .destroy()
}

unsafe extern "C" fn memory_reducer_timer_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MemoryReducerTimerTask, base.base_task))
        .cast::<MemoryReducerTimerTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(MemoryReducerTimerTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn memory_reducer_timer_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryReducerTimerTaskVtable {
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
        offset_to_top: -(offset_of!(MemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: memory_reducer_timer_task_vtable_destroy,
            delete: memory_reducer_timer_task_vtable_delete,
            run: memory_reducer_timer_task_vtable_run,
        },
    },
));

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
        .cast::<LimitBasedMemoryReducerTimerTask>()
        .destroy()
}

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task))
        .cast::<LimitBasedMemoryReducerTimerTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn limit_based_memory_reducer_timer_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static LIMIT_BASED_MEMORY_REDUCER_TIMER_TASK_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTimerTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LimitBasedMemoryReducerTimerTaskVtable {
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
        offset_to_top: -(offset_of!(LimitBasedMemoryReducerTimerTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: limit_based_memory_reducer_timer_task_vtable_destroy,
            delete: limit_based_memory_reducer_timer_task_vtable_delete,
            run: limit_based_memory_reducer_timer_task_vtable_run,
        },
    },
));
