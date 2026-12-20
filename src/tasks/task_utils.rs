// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/task-utils.cc

use crate::include::v8_platform::{IdleTaskVtable, TaskVtable};
use crate::lib::functional::{__policy_storage, function, function_6};
use crate::lib::memory::{
    UniquePtrCancelableFuncTask, UniquePtrCancelableIdleFuncTask, UniquePtrCancelableIdleTask, UniquePtrCancelableTask,
    make_unique_with_args_fn_function_move,
};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask, CancelableTaskManager};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTask {
    pub base: CancelableTask,
    pub func: function_6,
}

impl CancelableFuncTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::destroy(&raw mut (*this).func);
        CancelableTask::destroy(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, func: *mut function_6) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = &raw const CANCELABLE_FUNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const CANCELABLE_FUNC_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).func = function_6::new_move(func);
    }

    #[inline]
    pub unsafe fn construct_with_manager(this: *mut Self, manager: *mut CancelableTaskManager, func: *mut function_6) {
        CancelableTask::construct_from_cancelable_task_manager(this as *mut CancelableTask, manager);
        (*this).base.base_cancelable.vptr = &raw const CANCELABLE_FUNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const CANCELABLE_FUNC_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).func = function_6::new_move(func);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) { function_6::call(&raw const (*this).func); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTaskVtable {
    pub destroy: unsafe fn(*mut CancelableFuncTask),
    pub delete: unsafe fn(*mut CancelableFuncTask),
    pub run: unsafe fn(*mut CancelableFuncTask),
    pub run_internal: unsafe fn(*mut CancelableFuncTask),
}

pub static CANCELABLE_FUNC_TASK_VTABLE: rt::Const<(rt::VTable<CancelableFuncTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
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
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    CancelableFuncTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut CancelableFuncTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableFuncTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut CancelableFuncTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

pub trait Construct<T, U>: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut T, func: *mut U);
}

impl Construct<Isolate, function_6> for CancelableFuncTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, func: *mut function_6) {
        CancelableFuncTask::construct(this, isolate, func)
    }
}

impl Construct<CancelableTaskManager, function_6> for CancelableFuncTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, manager: *mut CancelableTaskManager, func: *mut function_6) {
        CancelableFuncTask::construct_with_manager(this, manager, func)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTask {
    pub base: CancelableIdleTask,
    pub func: function<*const __policy_storage, f64>,
}

impl CancelableIdleFuncTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function::<*const __policy_storage, f64>::destroy(&raw mut (*this).func);
        CancelableIdleTask::destroy(this as *mut CancelableIdleTask);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, func: *mut function<*const __policy_storage, f64>) {
        CancelableIdleTask::construct(this as *mut CancelableIdleTask, isolate);
        (*this).base.base_cancelable.vptr = &raw const CANCELABLE_IDLE_FUNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_idle_task.vptr = &raw const CANCELABLE_IDLE_FUNC_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).func = function::<*const __policy_storage, f64>::new_move(func);
    }

    #[inline]
    pub unsafe fn construct_with_manager(
        this: *mut Self,
        manager: *mut CancelableTaskManager,
        func: *mut function<*const __policy_storage, f64>,
    ) {
        CancelableIdleTask::construct_from_cancelable_task_manager(this as *mut CancelableIdleTask, manager);
        (*this).base.base_cancelable.vptr = &raw const CANCELABLE_IDLE_FUNC_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_idle_task.vptr = &raw const CANCELABLE_IDLE_FUNC_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).func = function::<*const __policy_storage, f64>::new_move(func);
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self, deadline_in_seconds: f64) {
        function::<*const __policy_storage, f64>::call_3(&raw const (*this).func, deadline_in_seconds);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTaskVtable {
    pub destroy: unsafe fn(*mut CancelableIdleFuncTask),
    pub delete: unsafe fn(*mut CancelableIdleFuncTask),
    pub run: unsafe fn(*mut CancelableIdleFuncTask, f64),
    pub run_internal: unsafe fn(*mut CancelableIdleFuncTask, f64),
}

pub static CANCELABLE_IDLE_FUNC_TASK_VTABLE: rt::Const<(
    rt::VTable<CancelableIdleFuncTaskVtable>,
    rt::VTable<IdleTaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
        slots: IdleTaskVtable {
            destroy: |p0| unsafe {
                CancelableIdleFuncTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
                        as *mut CancelableIdleFuncTask,
                )
            },
            delete: |p0| unsafe {
                CancelableIdleFuncTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
                        as *mut CancelableIdleFuncTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task)) as *mut rt::c_void
                );
            },
            run: |p0, p1| unsafe {
                CancelableIdleTask::run(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut CancelableIdleTask,
                    p1,
                )
            },
        },
    },
));

impl Construct<Isolate, function<*const __policy_storage, f64>> for CancelableIdleFuncTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, func: *mut function<*const __policy_storage, f64>) {
        CancelableIdleFuncTask::construct(this, isolate, func)
    }
}

impl Construct<CancelableTaskManager, function<*const __policy_storage, f64>> for CancelableIdleFuncTask {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        manager: *mut CancelableTaskManager,
        func: *mut function<*const __policy_storage, f64>,
    ) {
        CancelableIdleFuncTask::construct_with_manager(this, manager, func)
    }
}

pub unsafe fn make_cancelable_task(isolate: *mut Isolate, func: *mut function_6) -> UniquePtrCancelableTask {
    UniquePtrCancelableTask::from_unique_ptr::<UniquePtrCancelableFuncTask, CancelableFuncTask>(
        &mut rt::scoped(make_unique_with_args_fn_function_move::<Isolate, function_6, CancelableFuncTask>(
            isolate, func,
        ))
        .0,
    )
}

pub unsafe fn make_cancelable_task_cancelable_task_manager(
    manager: *mut CancelableTaskManager,
    func: *mut function_6,
) -> UniquePtrCancelableTask {
    UniquePtrCancelableTask::from_unique_ptr::<UniquePtrCancelableFuncTask, CancelableFuncTask>(
        &mut rt::scoped(
            make_unique_with_args_fn_function_move::<CancelableTaskManager, function_6, CancelableFuncTask>(
                manager, func,
            ),
        )
        .0,
    )
}

pub unsafe fn make_cancelable_idle_task(
    isolate: *mut Isolate,
    func: *mut function<*const __policy_storage, f64>,
) -> UniquePtrCancelableIdleTask {
    UniquePtrCancelableIdleTask::from_unique_ptr::<UniquePtrCancelableIdleFuncTask, CancelableIdleFuncTask>(
        &mut rt::scoped(make_unique_with_args_fn_function_move::<
            Isolate,
            function<*const __policy_storage, f64>,
            CancelableIdleFuncTask,
        >(isolate, func))
        .0,
    )
}

pub unsafe fn make_cancelable_idle_task_cancelable_task_manager(
    manager: *mut CancelableTaskManager,
    func: *mut function<*const __policy_storage, f64>,
) -> UniquePtrCancelableIdleTask {
    UniquePtrCancelableIdleTask::from_unique_ptr::<UniquePtrCancelableIdleFuncTask, CancelableIdleFuncTask>(
        &mut rt::scoped(make_unique_with_args_fn_function_move::<
            CancelableTaskManager,
            function<*const __policy_storage, f64>,
            CancelableIdleFuncTask,
        >(manager, func))
        .0,
    )
}
