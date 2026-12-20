// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/task-utils.cc

use crate::include::v8_platform::{IdleTask_vtable, Task_vtable};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_d0930, __policy_storage};
use crate::lib::__memory::unique_ptr::{unique_ptr_CancelableIdleTask, unique_ptr_CancelableTask};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_58f3, make_unique_8850, make_unique_8c21, make_unique_92fa,
};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTask, CancelableTaskManager};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTask {
    pub base: CancelableTask,
    pub func_: __Cr_function_fn_d0930,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableFuncTask_vtable {
    pub destroy: unsafe fn(*mut CancelableFuncTask),
    pub delete: unsafe fn(*mut CancelableFuncTask),
    pub Run: unsafe fn(*mut CancelableFuncTask),
    pub RunInternal: unsafe fn(*mut CancelableFuncTask),
}

pub static CancelableFuncTask_VTABLE: rt::Const<(rt::VTable<CancelableFuncTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: CancelableFuncTask_vtable {
                destroy: CancelableFuncTask::dtor,
                delete: |p0| unsafe {
                    CancelableFuncTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: CancelableFuncTask::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableFuncTask, base.base_Task) as isize),
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    CancelableFuncTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_Task)) as *mut CancelableFuncTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableFuncTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_Task)) as *mut CancelableFuncTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(CancelableFuncTask, base.base_Task)) as *mut rt::c_void
                    );
                },
                Run: |p0| unsafe {
                    CancelableTask::Run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl CancelableFuncTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::dtor(&raw mut (*this).func_);
        CancelableTask::dtor(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, func: *mut __Cr_function_fn_d0930) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const CancelableFuncTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const CancelableFuncTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).func_ = __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(func);
    }

    #[inline]
    pub unsafe fn ctor_CancelableTaskManager_ptr(
        this: *mut Self,
        manager: *mut CancelableTaskManager,
        func: *mut __Cr_function_fn_d0930,
    ) {
        CancelableTask::ctor_CancelableTaskManager_ptr(this as *mut CancelableTask, manager);
        (*this).base.base_Cancelable.vptr = &raw const CancelableFuncTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const CancelableFuncTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).func_ = __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(func);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) { __Cr_function_fn_d0930::call(&raw const (*this).func_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTask {
    pub base: CancelableIdleTask,
    pub func_: __Cr_function_703b7<*const __policy_storage, f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleFuncTask_vtable {
    pub destroy: unsafe fn(*mut CancelableIdleFuncTask),
    pub delete: unsafe fn(*mut CancelableIdleFuncTask),
    pub Run: unsafe fn(*mut CancelableIdleFuncTask, f64),
    pub RunInternal: unsafe fn(*mut CancelableIdleFuncTask, f64),
}

pub static CancelableIdleFuncTask_VTABLE: rt::Const<(
    rt::VTable<CancelableIdleFuncTask_vtable>,
    rt::VTable<IdleTask_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CancelableIdleFuncTask_vtable {
            destroy: CancelableIdleFuncTask::dtor,
            delete: |p0| unsafe {
                CancelableIdleFuncTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { CancelableIdleTask::Run(p0 as *mut CancelableIdleTask, p1) },
            RunInternal: CancelableIdleFuncTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CancelableIdleFuncTask, base.base_IdleTask) as isize),
        type_info: std::ptr::null(),
        slots: IdleTask_vtable {
            destroy: |p0| unsafe {
                CancelableIdleFuncTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_IdleTask))
                        as *mut CancelableIdleFuncTask,
                )
            },
            delete: |p0| unsafe {
                CancelableIdleFuncTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_IdleTask))
                        as *mut CancelableIdleFuncTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleFuncTask, base.base_IdleTask)) as *mut rt::c_void
                );
            },
            Run: |p0, p1| unsafe {
                CancelableIdleTask::Run(
                    (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_IdleTask)) as *mut CancelableIdleTask,
                    p1,
                )
            },
        },
    },
));

impl CancelableIdleFuncTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_dtor_5b2b6(&raw mut (*this).func_);
        CancelableIdleTask::dtor(this as *mut CancelableIdleTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        func: *mut __Cr_function_703b7<*const __policy_storage, f64>,
    ) {
        CancelableIdleTask::ctor(this as *mut CancelableIdleTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const CancelableIdleFuncTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_IdleTask.vptr = &raw const CancelableIdleFuncTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).func_ = __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_function_fn_ref_ad4a7(func);
    }

    #[inline]
    pub unsafe fn ctor_CancelableTaskManager_ptr(
        this: *mut Self,
        manager: *mut CancelableTaskManager,
        func: *mut __Cr_function_703b7<*const __policy_storage, f64>,
    ) {
        CancelableIdleTask::ctor_CancelableTaskManager_ptr(this as *mut CancelableIdleTask, manager);
        (*this).base.base_Cancelable.vptr = &raw const CancelableIdleFuncTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_IdleTask.vptr = &raw const CancelableIdleFuncTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).func_ = __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_function_fn_ref_ad4a7(func);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self, deadline_in_seconds: f64) {
        __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_call_T_const_fdabb(
            &raw const (*this).func_,
            deadline_in_seconds,
        );
    }
}

pub unsafe fn MakeCancelableTask(
    isolate: *mut Isolate,
    func: *mut __Cr_function_fn_d0930,
) -> unique_ptr_CancelableTask {
    unique_ptr_CancelableTask::__Cr_new_T_192_5224d::<CancelableFuncTask>(
        &mut rt::scoped(make_unique_92fa(isolate, func)).0,
    )
}

pub unsafe fn MakeCancelableTask_CancelableTaskManager_ptr(
    manager: *mut CancelableTaskManager,
    func: *mut __Cr_function_fn_d0930,
) -> unique_ptr_CancelableTask {
    unique_ptr_CancelableTask::__Cr_new_T_192_5224d::<CancelableFuncTask>(
        &mut rt::scoped(make_unique_58f3(manager, func)).0,
    )
}

pub unsafe fn MakeCancelableIdleTask(
    isolate: *mut Isolate,
    func: *mut __Cr_function_703b7<*const __policy_storage, f64>,
) -> unique_ptr_CancelableIdleTask {
    unique_ptr_CancelableIdleTask::__Cr_new_T_192_5224d::<CancelableIdleFuncTask>(
        &mut rt::scoped(make_unique_8850(isolate, func)).0,
    )
}

pub unsafe fn MakeCancelableIdleTask_CancelableTaskManager_ptr(
    manager: *mut CancelableTaskManager,
    func: *mut __Cr_function_703b7<*const __policy_storage, f64>,
) -> unique_ptr_CancelableIdleTask {
    unique_ptr_CancelableIdleTask::__Cr_new_T_192_5224d::<CancelableIdleFuncTask>(
        &mut rt::scoped(make_unique_8c21(manager, func)).0,
    )
}
