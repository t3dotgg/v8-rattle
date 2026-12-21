// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/collection-barrier.cc, src/heap/collection-barrier.h
// What libv8.so has in another form than src/heap/collection_barrier.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, ScopedBlockingCall};

unsafe extern "C" fn background_collection_interrupt_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
        .cast::<BackgroundCollectionInterruptTask>()
        .destroy()
}

unsafe extern "C" fn background_collection_interrupt_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
        .cast::<BackgroundCollectionInterruptTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn background_collection_interrupt_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<BackgroundCollectionInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundCollectionInterruptTaskVtable {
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
        offset_to_top: -(offset_of!(BackgroundCollectionInterruptTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: background_collection_interrupt_task_vtable_destroy,
            delete: background_collection_interrupt_task_vtable_delete,
            run: background_collection_interrupt_task_vtable_run,
        },
    },
));

impl AwaitCollectionBackgroundClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Notify Chromium that this thread is about to block. This allows the
        // thread_pool to spawn a new thread to prevent starvation.
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((*object.cast::<Ptr<PlatformVtable>>())
            .create_blocking_scope)(
            object.raw(), BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(self.this_.mutex.p()));
        while self.this_.collection_request.has(self.kind) {
            if self.this_.shutdown_requested {
                *self.collection_performed.m() = false;
                return;
            }
            self.this_.cv_wakeup.wait(self.this_.mutex.p());
        }
        // Collection may have been cancelled while blocking for it.
        *self.collection_performed.m() = self.this_.collection_performed;
    }
}
