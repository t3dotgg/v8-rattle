// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-concurrent-dispatcher.cc, src/maglev/maglev-concurrent-dispatcher.h
// What libv8.so has in another form than src/maglev/maglev_concurrent_dispatcher.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, TracingControllerVtable};

pub unsafe fn create_pipeline_statistics(
    isolate: Ptr<Isolate>,
    compilation_info: Ptr<MaglevCompilationInfo>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<MaglevPipelineStatistics> {
    let mut pipeline_stats: Ptr<MaglevPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC95.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object.raw(), c"disabled-by-default-v8.maglev".as_ptr()
        ));
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC95.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.maglev_stats.to_value() || V8_FLAGS.maglev_stats_nvp.to_value() {
        let p = Malloced::operator_new(size_of::<MaglevPipelineStatistics>()).cast::<MaglevPipelineStatistics>();
        p.construct(compilation_info, isolate.get_maglev_statistics(), zone_stats);
        pipeline_stats = p;
    }
    pipeline_stats
}

impl MaglevConcurrentDispatcherJobTask {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        if self.incoming_queue().is_empty() && self.destruction_queue().is_empty() {
            return;
        }
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate(),
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _job_to_destruct =
            rt::scoped(unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
        while !((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.destruction_queue().dequeue(job.p()) {
                // Maglev jobs aren't cheap to destruct, so destroy them here in the
                // background thread rather than on the main thread. They go first:
                // that takes a small part of the time that a compilation does, and
                // each holds all of its memory until then. Behind the compilations,
                // hundreds of them pile up while the threads are busy.
                job.reset::<(), (), (), ()>(Ptr::null());
            } else if self.incoming_queue().dequeue(job.p()) {
                let status = job.execute_job(local_isolate.runtime_call_stats(), local_isolate);
                // A retry leaves the job in ReadyToExecute, which finalization cannot
                // handle, so it must never reach the outgoing queue.
                let _cmp = !matches!(status, CompilationJobStatus::RETRY_ON_MAIN_THREAD);
                rt::check!(_cmp, v8_fatal, c"status != CompilationJob::RETRY_ON_MAIN_THREAD");
                self.outgoing_queue().enqueue(unique_ptr::new_move(job.p()));
                // Requests the interrupt that finalizes the job on the main thread,
                // which happens even in case of failure.
                // TODO(victorgomes): Consider renaming this to
                // RequestMaglevJobFinalization.
                self.isolate().stack_guard().request_install_maglev_code();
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
    (*p0).destroy()
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_delete(p0: *mut MaglevConcurrentDispatcherJobTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_run(
    p0: *mut MaglevConcurrentDispatcherJobTask,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn maglev_concurrent_dispatcher_job_task_vtable_get_max_concurrency(
    p0: *const MaglevConcurrentDispatcherJobTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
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
    pub unsafe fn destroy(&self) {
        if self.is_enabled() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
        self.destruction_queue.destroy();
        self.outgoing_queue.destroy();
        self.incoming_queue.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    /// Called from the main thread.
    pub unsafe fn enqueue_job(&self, job: Ptr<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>) {
        self.incoming_queue.enqueue(unique_ptr::new_move(job));
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
    }

    /// Called from the main thread.
    pub unsafe fn finalize_finished_jobs(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        while !self.outgoing_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            self.outgoing_queue.dequeue(job.p());
            Compiler::finalize_maglev_compilation_job(job.get(), self.isolate);
            job.dispose_on_main_thread(self.isolate);
            if V8_FLAGS.maglev_destroy_on_background.to_value() {
                // Maglev jobs aren't cheap to destruct, so re-enqueue them for
                // destruction on a background thread.
                self.destruction_queue.enqueue(unique_ptr::new_move(job.p()));
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
            } else {
                job.reset::<(), (), (), ()>(Ptr::null());
            }
        }
    }
}

impl AwaitCompileJobsClosure {
    #[inline]
    pub unsafe fn call(&self) {
        let object = self.this_.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
}

impl MaglevConcurrentDispatcher {
    pub unsafe fn flush(&self, behavior: BlockingBehavior) {
        while !self.incoming_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.incoming_queue.dequeue(job.p()) {
                Compiler::dispose_maglev_compilation_job(job.get(), self.isolate);
            }
        }
        while !self.destruction_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            self.destruction_queue.dequeue(job.p());
        }
        if matches!(behavior, BlockingBehavior::Block) && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        } {
            self.await_compile_jobs();
        }
        while !self.outgoing_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.outgoing_queue.dequeue(job.p()) {
                Compiler::dispose_maglev_compilation_job(job.get(), self.isolate);
            }
        }
    }
}
