// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/collection-barrier.cc, src/heap/collection-barrier.h
// What libv8.so has in another form than src/heap/collection_barrier.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, ScopedBlockingCall};
use crate::lib::memory::ConstructWithHeap_2;

unsafe extern "C" fn background_collection_interrupt_task_vtable_destroy(p0: *mut Task) {
    BackgroundCollectionInterruptTask::destroy(
        (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
            as *mut BackgroundCollectionInterruptTask,
    )
}

unsafe extern "C" fn background_collection_interrupt_task_vtable_delete(p0: *mut Task) {
    BackgroundCollectionInterruptTask::destroy(
        (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
            as *mut BackgroundCollectionInterruptTask,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task)) as *mut rt::c_void
    );
}

unsafe extern "C" fn background_collection_interrupt_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<BackgroundCollectionInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCollectionInterruptTaskVtable {
            destroy: BackgroundCollectionInterruptTask::destroy,
            delete: |p0| unsafe {
                BackgroundCollectionInterruptTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: BackgroundCollectionInterruptTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BackgroundCollectionInterruptTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: background_collection_interrupt_task_vtable_destroy,
            delete: background_collection_interrupt_task_vtable_delete,
            run: background_collection_interrupt_task_vtable_run,
        },
    },
));

rt::forward!(BackgroundCollectionInterruptTask as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl AwaitCollectionBackgroundClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Notify Chromium that this thread is about to block. This allows the
        // thread_pool to spawn a new thread to prevent starvation.
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(rt::same_bytes::<
            _,
            unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
        >(((**(object as *const *const PlatformVtable))
            .create_blocking_scope)(
            object, BlockingType::WillBlock as i32
        )));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).this_).mutex));
        while CollectionRequest::has(&raw const (*(*this).this_).collection_request, (*this).kind) {
            if (*(*this).this_).shutdown_requested {
                *(*this).collection_performed = false;
                return;
            }
            ConditionVariable::wait(&raw mut (*(*this).this_).cv_wakeup, &raw mut (*(*this).this_).mutex);
        }
        // Collection may have been cancelled while blocking for it.
        *(*this).collection_performed = (*(*this).this_).collection_performed;
    }
}
