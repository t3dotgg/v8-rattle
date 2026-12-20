// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-concurrent-dispatcher.cc, src/maglev/maglev-concurrent-dispatcher.h
// What libv8.so has in another form than src/maglev/maglev_concurrent_dispatcher.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, TracingControllerVtable};

pub unsafe fn create_pipeline_statistics(
    isolate: *mut Isolate,
    compilation_info: *mut MaglevCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut MaglevPipelineStatistics {
    let mut pipeline_stats: *mut MaglevPipelineStatistics = ptr::null_mut();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC94.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.maglev".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC94.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.maglev_stats.to_value() || V8_FLAGS.maglev_stats_nvp.to_value() {
        let p = Malloced::operator_new(size_of::<MaglevPipelineStatistics>()) as *mut MaglevPipelineStatistics;
        MaglevPipelineStatistics::construct(p, compilation_info, Isolate::get_maglev_statistics(isolate), zone_stats);
        pipeline_stats = p;
    }
    pipeline_stats
}

impl MaglevConcurrentDispatcherJobTask {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        if LockedQueue::is_empty(Self::incoming_queue(this)) && LockedQueue::is_empty(Self::destruction_queue(this)) {
            return;
        }
        rt::object!(
            local_isolate = LocalIsolate::construct(
                Self::isolate(this),
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _job_to_destruct =
            rt::scoped(unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::dequeue(Self::incoming_queue(this), &raw mut job) {
                let status = OptimizedCompilationJob::execute_job(
                    job.arrow() as *mut OptimizedCompilationJob,
                    LocalIsolate::runtime_call_stats(local_isolate),
                    local_isolate,
                );
                // A retry leaves the job in ReadyToExecute, which finalization cannot
                // handle, so it must never reach the outgoing queue.
                let _cmp = cmp_ne_impl_compilation_job_status(status, CompilationJobStatus::RETRY_ON_MAIN_THREAD);
                rt::check!(_cmp, v8_fatal, c"status != CompilationJob::RETRY_ON_MAIN_THREAD");
                LockedQueue::enqueue_unique_ptr(Self::outgoing_queue(this), unique_ptr::new_move(&raw mut job));
                // Requests the interrupt that finalizes the job on the main thread,
                // which happens even in case of failure.
                // TODO(victorgomes): Consider renaming this to
                // RequestMaglevJobFinalization.
                StackGuard::request_install_maglev_code(Isolate::stack_guard(Self::isolate(this)));
            } else if LockedQueue::dequeue(Self::destruction_queue(this), &raw mut job) {
                // Maglev jobs aren't cheap to destruct, so destroy them here in the
                // background thread rather than on the main thread.
                unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::reset_ptr::<(), (), ()>(
                    &raw mut job,
                    ptr::null_mut(),
                );
            } else {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcherJobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevConcurrentDispatcherJobTask),
    pub delete: unsafe extern "C" fn(*mut MaglevConcurrentDispatcherJobTask),
    pub run: unsafe extern "C" fn(*mut MaglevConcurrentDispatcherJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const MaglevConcurrentDispatcherJobTask, usize) -> usize,
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_destroy(p0: *mut MaglevConcurrentDispatcherJobTask) {
    MaglevConcurrentDispatcherJobTask::destroy(p0)
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_delete(p0: *mut MaglevConcurrentDispatcherJobTask) {
    MaglevConcurrentDispatcherJobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_run(
    p0: *mut MaglevConcurrentDispatcherJobTask,
    p1: *mut JobDelegate,
) {
    MaglevConcurrentDispatcherJobTask::run(p0, p1)
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_get_max_concurrency(
    p0: *const MaglevConcurrentDispatcherJobTask,
    p1: usize,
) -> usize {
    MaglevConcurrentDispatcherJobTask::get_max_concurrency(p0, p1)
}

pub static MAGLEV_CONCURRENT_DISPATCHER_JOB_TASK_VTABLE: rt::Const<(
    rt::VTable<MaglevConcurrentDispatcherJobTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevConcurrentDispatcherJobTaskVtable {
        destroy: maglev_concurrent_dispatcher_job_task_vtable_destroy,
        delete: maglev_concurrent_dispatcher_job_task_vtable_delete,
        run: maglev_concurrent_dispatcher_job_task_vtable_run,
        get_max_concurrency: maglev_concurrent_dispatcher_job_task_vtable_get_max_concurrency,
    },
},));

impl MaglevConcurrentDispatcher {
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_enabled(this) && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
        LockedQueue::destroy(&raw mut (*this).destruction_queue);
        LockedQueue::destroy(&raw mut (*this).outgoing_queue);
        LockedQueue::destroy(&raw mut (*this).incoming_queue);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    /// Called from the main thread.
    pub unsafe fn enqueue_job(
        this: *mut Self,
        job: *mut unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>,
    ) {
        LockedQueue::enqueue_unique_ptr(&raw mut (*this).incoming_queue, unique_ptr::new_move(job));
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
    }

    /// Called from the main thread.
    pub unsafe fn finalize_finished_jobs(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        while !LockedQueue::is_empty(&raw const (*this).outgoing_queue) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            LockedQueue::dequeue(&raw mut (*this).outgoing_queue, &raw mut job);
            Compiler::finalize_maglev_compilation_job(job.get(), (*this).isolate);
            MaglevCompilationJob::dispose_on_main_thread(job.arrow(), (*this).isolate);
            if V8_FLAGS.maglev_destroy_on_background.to_value() {
                // Maglev jobs aren't cheap to destruct, so re-enqueue them for
                // destruction on a background thread.
                LockedQueue::enqueue_unique_ptr(&raw mut (*this).destruction_queue, unique_ptr::new_move(&raw mut job));
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
            } else {
                unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::reset_ptr::<(), (), ()>(
                    &raw mut job,
                    ptr::null_mut(),
                );
            }
        }
    }
}

impl AwaitCompileJobsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let object = (*(*this).this_).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }
}

impl MaglevConcurrentDispatcher {
    pub unsafe fn flush(this: *mut Self, behavior: BlockingBehavior) {
        while !LockedQueue::is_empty(&raw const (*this).incoming_queue) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::dequeue(&raw mut (*this).incoming_queue, &raw mut job) {
                Compiler::dispose_maglev_compilation_job(job.get(), (*this).isolate);
            }
        }
        while !LockedQueue::is_empty(&raw const (*this).destruction_queue) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            LockedQueue::dequeue(&raw mut (*this).destruction_queue, &raw mut job);
        }
        if matches!(behavior, BlockingBehavior::Block) && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        } {
            Self::await_compile_jobs(this);
        }
        while !LockedQueue::is_empty(&raw const (*this).outgoing_queue) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::dequeue(&raw mut (*this).outgoing_queue, &raw mut job) {
                Compiler::dispose_maglev_compilation_job(job.get(), (*this).isolate);
            }
        }
    }
}
