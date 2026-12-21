// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-batch-compiler.cc, src/baseline/baseline-batch-compiler.h
// What libv8.so has in another form than src/baseline/baseline_batch_compiler.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};

impl JobDispatcher {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        while !self.incoming_queue.is_empty()
            && !((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw())
        {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            if !self.incoming_queue.dequeue(job.p()) {
                break;
            }
            job.compile(local_isolate);
            self.outgoing_queue.enqueue(unique_ptr::new_move(job.p()));
        }
        self.isolate.stack_guard().request_install_baseline_code();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDispatcherVtable {
    pub destroy: unsafe extern "C" fn(*mut JobDispatcher),
    pub delete: unsafe extern "C" fn(*mut JobDispatcher),
    pub run: unsafe extern "C" fn(*mut JobDispatcher, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const JobDispatcher, usize) -> usize,
}

unsafe extern "C" fn job_dispatcher_vtable_destroy(p0: *mut JobDispatcher) { (*p0).destroy() }

unsafe extern "C" fn job_dispatcher_vtable_delete(p0: *mut JobDispatcher) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn job_dispatcher_vtable_run(p0: *mut JobDispatcher, p1: *mut JobDelegate) { (*p0).run(Ptr::new(p1)) }

unsafe extern "C" fn job_dispatcher_vtable_get_max_concurrency(p0: *const JobDispatcher, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static JOB_DISPATCHER_VTABLE: rt::Const<(rt::VTable<JobDispatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobDispatcherVtable {
        destroy: job_dispatcher_vtable_destroy,
        delete: job_dispatcher_vtable_delete,
        run: job_dispatcher_vtable_run,
        get_max_concurrency: job_dispatcher_vtable_get_max_concurrency,
    },
},));

impl ConcurrentBaselineCompiler {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.job_handle.to_bool() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
        self.outgoing_queue.destroy();
        self.incoming_queue.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn compile_batch(&self, task_queue: Handle_2<WeakFixedArray>, batch_size: i32) {
        self.incoming_queue.enqueue(make_unique::<
            _,
            unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
        >(BaselineBatchCompilerJob::new(
            self.isolate,
            DirectHandle::from_handle(task_queue),
            batch_size,
        )));
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
    }
}
