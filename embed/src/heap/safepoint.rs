// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.cc, src/heap/safepoint.h
// What libv8.so has in another form than src/heap/safepoint.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, ScopedBlockingCall};

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
        .cast::<GlobalSafepointInterruptTask>()
        .destroy()
}

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
        .cast::<GlobalSafepointInterruptTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn global_safepoint_interrupt_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GlobalSafepointInterruptTaskVtable {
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
        offset_to_top: -(offset_of!(GlobalSafepointInterruptTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: global_safepoint_interrupt_task_vtable_destroy,
            delete: global_safepoint_interrupt_task_vtable_delete,
            run: global_safepoint_interrupt_task_vtable_run,
        },
    },
));

impl IsolateSafepointBarrier {
    pub unsafe fn wait_in_safepoint(&self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((*object.cast::<Ptr<PlatformVtable>>())
            .create_blocking_scope)(
            object.raw(), BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        check!(self.is_armed(), c"IsArmed()");
        self.m().stopped = self.stopped.wrapping_add(1);
        self.cv_stopped.notify_one();
        while self.is_armed() {
            self.cv_resume.wait(self.mutex.p());
        }
    }

    pub unsafe fn wait_in_unpark(&self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((*object.cast::<Ptr<PlatformVtable>>())
            .create_blocking_scope)(
            object.raw(), BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        while self.is_armed() {
            self.cv_resume.wait(self.mutex.p());
        }
    }
}
