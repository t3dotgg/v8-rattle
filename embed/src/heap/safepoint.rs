// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.cc, src/heap/safepoint.h
// What libv8.so has in another form than src/heap/safepoint.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, ScopedBlockingCall};
use crate::lib::memory::ConstructWithHeap_2;

rt::forward!(IsolateSafepoint as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_destroy(p0: *mut Task) {
    GlobalSafepointInterruptTask::destroy((p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
        as *mut GlobalSafepointInterruptTask)
}

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_delete(p0: *mut Task) {
    GlobalSafepointInterruptTask::destroy(
        (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
            as *mut GlobalSafepointInterruptTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalSafepointInterruptTaskVtable {
            destroy: GlobalSafepointInterruptTask::destroy,
            delete: |p0| unsafe {
                GlobalSafepointInterruptTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: GlobalSafepointInterruptTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GlobalSafepointInterruptTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: global_safepoint_interrupt_task_vtable_destroy,
            delete: global_safepoint_interrupt_task_vtable_delete,
            run: global_safepoint_interrupt_task_vtable_run,
        },
    },
));

rt::forward!(GlobalSafepointInterruptTask as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl IsolateSafepointBarrier {
    pub unsafe fn wait_in_safepoint(this: *mut Self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((**(object as *const *const PlatformVtable))
            .create_blocking_scope)(
            object, BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        check!(Self::is_armed(this), c"IsArmed()");
        (*this).stopped = (*this).stopped.wrapping_add(1);
        ConditionVariable::notify_one(&raw mut (*this).cv_stopped);
        while Self::is_armed(this) {
            ConditionVariable::wait(&raw mut (*this).cv_resume, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn wait_in_unpark(this: *mut Self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((**(object as *const *const PlatformVtable))
            .create_blocking_scope)(
            object, BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        while Self::is_armed(this) {
            ConditionVariable::wait(&raw mut (*this).cv_resume, &raw mut (*this).mutex);
        }
    }
}
