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
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        while !LockedQueue::is_empty((*this).incoming_queue)
            && !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate)
        {
            rt::scoped!(unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>, job = unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::new());
            if !LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::dequeue_baseline_batch_compiler_job((*this).incoming_queue, &raw mut job) {
                break;
            }
            BaselineBatchCompilerJob::compile(job.arrow(), local_isolate);
            LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::enqueue_baseline_batch_compiler_job((*this).outgoing_queue, unique_ptr::new_move(&raw mut job));
        }
        StackGuard::request_install_baseline_code(Isolate::stack_guard((*this).isolate));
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

unsafe extern "C" fn job_dispatcher_vtable_destroy(p0: *mut JobDispatcher) { JobDispatcher::destroy(p0) }

unsafe extern "C" fn job_dispatcher_vtable_delete(p0: *mut JobDispatcher) {
    JobDispatcher::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn job_dispatcher_vtable_run(p0: *mut JobDispatcher, p1: *mut JobDelegate) {
    JobDispatcher::run(p0, p1)
}

unsafe extern "C" fn job_dispatcher_vtable_get_max_concurrency(p0: *const JobDispatcher, p1: usize) -> usize {
    JobDispatcher::get_max_concurrency(p0, p1)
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
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).job_handle.to_bool() && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
        LockedQueue::destroy(&raw mut (*this).outgoing_queue);
        LockedQueue::destroy(&raw mut (*this).incoming_queue);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    #[inline]
    pub unsafe fn compile_batch(this: *mut Self, task_queue: Handle<WeakFixedArray>, batch_size: i32) {
        LockedQueue::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::enqueue_baseline_batch_compiler_job(&raw mut (*this).incoming_queue, make_unique(BaselineBatchCompilerJob::new((*this).isolate, DirectHandle::from_handle(task_queue), batch_size)));
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
    }
}
