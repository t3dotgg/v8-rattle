// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/task-utils.cc

use std::ptr;
use crate::include::v8_platform::{IdleTaskVtable, TaskVtable};
use crate::lib::functional::{__policy_storage, function, function_6};
use crate::lib::memory::{
    ConstructWithIsolateAndFunc, ConstructWithIsolateAndFunc_2, default_delete,
    make_unique_with_args_fn_function_cancelable_func_task,
    make_unique_with_args_fn_function_cancelable_idle_func_task, unique_ptr,
};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask, CancelableTaskManager};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTask {
    pub base: CancelableTask,
    pub func: function_6,
}

rt::derives!(CancelableFuncTask, base: CancelableTask);

impl CancelableFuncTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CancelableFuncTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.func.destroy();
        CancelableTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, func: Ptr<function_6>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_FUNC_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(CANCELABLE_FUNC_TASK_VTABLE, 1));
        self.m().func = function_6::new_move(func);
    }

    #[inline]
    pub unsafe fn construct_with_manager(&self, manager: Ptr<CancelableTaskManager>, func: Ptr<function_6>) {
        CancelableTask::construct_from_cancelable_task_manager(self, manager);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_FUNC_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(CANCELABLE_FUNC_TASK_VTABLE, 1));
        self.m().func = function_6::new_move(func);
    }

    #[inline]
    pub unsafe fn run_internal(&self) { self.func.call(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTaskVtable {
    pub destroy: unsafe fn(*mut CancelableFuncTask),
    pub delete: unsafe fn(*mut CancelableFuncTask),
    pub run: unsafe fn(*mut CancelableFuncTask),
    pub run_internal: unsafe fn(*mut CancelableFuncTask),
}

#[cfg(not(feature = "libv8.so"))]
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
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableFuncTask, base.base_task))
                        .cast::<CancelableFuncTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableFuncTask, base.base_task))
                        .cast::<CancelableFuncTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(CancelableFuncTask, base.base_task))
                            .cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

rt::forward!(CancelableFuncTask as ConstructWithIsolateAndFunc<Isolate>: construct(&self, isolate: Ptr<Isolate>, func: Ptr<function_6>) = Self::construct);
rt::forward!(CancelableFuncTask as ConstructWithIsolateAndFunc<CancelableTaskManager>: construct(&self, manager: Ptr<CancelableTaskManager>, func: Ptr<function_6>) = Self::construct_with_manager);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTask {
    pub base: CancelableIdleTask,
    pub func: function<*const __policy_storage, f64>,
}

rt::derives!(CancelableIdleFuncTask, base: CancelableIdleTask);

impl CancelableIdleFuncTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CancelableIdleFuncTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.func.destroy();
        CancelableIdleTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, func: Ptr<function<*const __policy_storage, f64>>) {
        CancelableIdleTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE));
        self.m().base_idle_task.vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE, 1));
        self.m().func = function::new_move(func);
    }

    #[inline]
    pub unsafe fn construct_with_manager(
        &self,
        manager: Ptr<CancelableTaskManager>,
        func: Ptr<function<*const __policy_storage, f64>>,
    ) {
        CancelableIdleTask::construct_from_cancelable_task_manager(self, manager);
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE));
        self.m().base_idle_task.vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_FUNC_TASK_VTABLE, 1));
        self.m().func = function::new_move(func);
    }

    #[inline]
    pub unsafe fn run_internal(&self, deadline_in_seconds: f64) { self.func.call(deadline_in_seconds); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTaskVtable {
    pub destroy: unsafe fn(*mut CancelableIdleFuncTask),
    pub delete: unsafe fn(*mut CancelableIdleFuncTask),
    pub run: unsafe fn(*mut CancelableIdleFuncTask, f64),
    pub run_internal: unsafe fn(*mut CancelableIdleFuncTask, f64),
}

#[cfg(not(feature = "libv8.so"))]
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
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
                    .cast::<CancelableIdleFuncTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
                    .cast::<CancelableIdleFuncTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableIdleFuncTask, base.base_idle_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CancelableIdleTask, base_idle_task))
                    .cast::<CancelableIdleTask>()
                    .run(p1)
            },
        },
    },
));

rt::forward!(CancelableIdleFuncTask as ConstructWithIsolateAndFunc_2<Isolate>: construct(&self, isolate: Ptr<Isolate>, func: Ptr<function<*const __policy_storage, f64>>) = Self::construct);
rt::forward!(CancelableIdleFuncTask as ConstructWithIsolateAndFunc_2<CancelableTaskManager>: construct(&self, manager: Ptr<CancelableTaskManager>, func: Ptr<function<*const __policy_storage, f64>>) = Self::construct_with_manager);

pub unsafe fn make_cancelable_task(
    isolate: Ptr<Isolate>,
    func: Ptr<function_6>,
) -> unique_ptr<CancelableTask, default_delete<CancelableTask>> {
    unique_ptr::<CancelableTask, default_delete<CancelableTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_fn_function_cancelable_func_task(isolate, func)).0,
    ))
}

pub unsafe fn make_cancelable_task_cancelable_task_manager(
    manager: Ptr<CancelableTaskManager>,
    func: Ptr<function_6>,
) -> unique_ptr<CancelableTask, default_delete<CancelableTask>> {
    unique_ptr::<CancelableTask, default_delete<CancelableTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_fn_function_cancelable_func_task(manager, func)).0,
    ))
}

pub unsafe fn make_cancelable_idle_task(
    isolate: Ptr<Isolate>,
    func: Ptr<function<*const __policy_storage, f64>>,
) -> unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_fn_function_cancelable_idle_func_task(isolate, func)).0,
    ))
}

pub unsafe fn make_cancelable_idle_task_cancelable_task_manager(
    manager: Ptr<CancelableTaskManager>,
    func: Ptr<function<*const __policy_storage, f64>>,
) -> unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>> {
    unique_ptr::<CancelableIdleTask, default_delete<CancelableIdleTask>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_fn_function_cancelable_idle_func_task(manager, func)).0,
    ))
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tasks/task_utils.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
