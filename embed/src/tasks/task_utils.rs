// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/task-utils.cc
// What libv8.so has in another form than src/tasks/task_utils.rs, or alone.

use super::*;
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::functional::__policy_func;

unsafe extern "C" fn cancelable_func_task_vtable_destroy(p0: *mut Task) {
    CancelableFuncTask::destroy(
        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut CancelableFuncTask
    )
}

unsafe extern "C" fn cancelable_func_task_vtable_delete(p0: *mut Task) {
    CancelableFuncTask::destroy(
        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut CancelableFuncTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn cancelable_func_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static CANCELABLE_FUNC_TASK_VTABLE: rt::Const<(rt::VTable<CancelableFuncTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableFuncTaskVtable {
                destroy: CancelableFuncTask::destroy,
                delete: |p0| unsafe {
                    CancelableFuncTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: CancelableFuncTask::run_internal,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTask {
    pub base: CancelableIdleTask,
    pub func: function<__policy_func<unsafe fn(*const __policy_storage, f64)>>,
}

impl CancelableIdleFuncTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>,
    ) {
        CancelableIdleTask::construct(this as *mut CancelableIdleTask, isolate);
        (*this).base.base_cancelable.vptr = rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE);
        (*this).base.base_idle_task.vptr = rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE, 1);
        (*this).func = function::new_move(func);
    }

    #[inline]
    pub unsafe fn construct_with_manager(
        this: *mut Self,
        manager: *mut CancelableTaskManager,
        func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>,
    ) {
        CancelableIdleTask::construct_from_cancelable_task_manager(this as *mut CancelableIdleTask, manager);
        (*this).base.base_cancelable.vptr = rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE);
        (*this).base.base_idle_task.vptr = rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE, 1);
        (*this).func = function::new_move(func);
    }
}

unsafe extern "C" fn cancelable_idle_func_task_vtable_destroy(p0: *mut IdleTask) {
    CancelableIdleFuncTask::destroy(
        (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task)) as *mut CancelableIdleFuncTask
    )
}

unsafe extern "C" fn cancelable_idle_func_task_vtable_delete(p0: *mut IdleTask) {
    CancelableIdleFuncTask::destroy(
        (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task)) as *mut CancelableIdleFuncTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task)) as *mut rt::c_void);
}

unsafe extern "C" fn cancelable_idle_func_task_vtable_run(p0: *mut IdleTask, p1: f64) {
    CancelableIdleTask::run(
        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut CancelableIdleTask,
        p1,
    )
}

pub static CANCELABLE_IDLE_FUNC_TASK_VTABLE: rt::Const<(
    rt::VTable<CancelableIdleFuncTaskVtable>,
    rt::VTable<IdleTaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CancelableIdleFuncTaskVtable {
            destroy: CancelableIdleFuncTask::destroy,
            delete: |p0| unsafe {
                CancelableIdleFuncTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { CancelableIdleTask::run(p0 as *mut CancelableIdleTask, p1) },
            run_internal: CancelableIdleFuncTask::run_internal,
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

rt::forward!(CancelableIdleFuncTask as ConstructWithIsolateAndFunc<Isolate, function<__policy_func<unsafe fn(*const __policy_storage, f64)>>>: construct(this: *mut Self, isolate: *mut Isolate, func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>) = Self::construct);

rt::forward!(CancelableIdleFuncTask as ConstructWithIsolateAndFunc<CancelableTaskManager, function<__policy_func<unsafe fn(*const __policy_storage, f64)>>>: construct(this: *mut Self, manager: *mut CancelableTaskManager, func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>) = Self::construct_with_manager);

pub unsafe fn make_cancelable_idle_task(
    isolate: *mut Isolate,
    func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>,
) -> unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::from_unique_ptr(
        &mut rt::scoped(make_unique_with_args_move_4::<CancelableIdleFuncTask, _, _>(isolate, func)).0,
    )
}

pub unsafe fn make_cancelable_idle_task_cancelable_task_manager(
    manager: *mut CancelableTaskManager,
    func: *mut function<__policy_func<unsafe fn(*const __policy_storage, f64)>>,
) -> unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::from_unique_ptr(
        &mut rt::scoped(make_unique_with_args_move_4::<CancelableIdleFuncTask, _, _>(manager, func)).0,
    )
}
