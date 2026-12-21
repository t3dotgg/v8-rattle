// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parallel-preparser.cc, src/parsing/parallel-preparser.h
// What libv8.so has in another form than src/parsing/parallel_preparser.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

/// Functions next to each other, for one thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserBatch {
    pub begin: Ptr<PreparsedFunction>,
    pub end: Ptr<PreparsedFunction>,
    pub next: AtomicPtr<Ptr<ParallelPreparserBatch>, __cxx_atomic_base_impl<Ptr<ParallelPreparserBatch>>>,
}

impl ParallelPreparserBatch {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            begin: Ptr::null(),
            end: Ptr::null(),
            next: AtomicPtr::<Ptr<Self>, __cxx_atomic_base_impl<Ptr<Self>>>::from_value(Ptr::null()),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelPreparserJobVtable {
    pub destroy: unsafe extern "C" fn(*mut ParallelPreparserJob),
    pub delete: unsafe extern "C" fn(*mut ParallelPreparserJob),
    pub run: unsafe extern "C" fn(*mut ParallelPreparserJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ParallelPreparserJob, usize) -> usize,
}

unsafe extern "C" fn parallel_preparser_job_vtable_destroy(p0: *mut ParallelPreparserJob) { (*p0).destroy() }

unsafe extern "C" fn parallel_preparser_job_vtable_delete(p0: *mut ParallelPreparserJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn parallel_preparser_job_vtable_run(p0: *mut ParallelPreparserJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn parallel_preparser_job_vtable_get_max_concurrency(
    p0: *const ParallelPreparserJob,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static PARALLEL_PREPARSER_JOB_VTABLE: rt::Const<(rt::VTable<ParallelPreparserJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParallelPreparserJobVtable {
            destroy: parallel_preparser_job_vtable_destroy,
            delete: parallel_preparser_job_vtable_delete,
            run: parallel_preparser_job_vtable_run,
            get_max_concurrency: parallel_preparser_job_vtable_get_max_concurrency,
        },
    },));

impl ParallelPreparser {
    /// Returns nullptr if there is nothing to gain, or if it isn't possible. There
    /// must not be a garbage collection until stop() is called, because the other
    /// threads read the source where it is.
    pub unsafe fn start(
        info: Ptr<ParseInfo>,
        source: Tagged<String>,
        has_module_in_scope_chain: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        if !V8_FLAGS.parallel_preparse.to_value() {
            return unique_ptr::new();
        }
        if source.length() < V8_FLAGS.parallel_preparse_min_size.to_value().wrapping_mul(KB as u32) {
            return unique_ptr::new();
        }
        // Others would have nothing to do.
        let flags = info.flags();
        if !flags.allow_lazy_compile() || !flags.allow_lazy_parsing() || flags.is_eager() {
            return unique_ptr::new();
        }
        // The text of the script isn't a program, or the PreParser would have to know
        // more about its surroundings.
        if info.is_wrapped_as_function()
            || !info.extension().is_null()
            || flags.is_repl_mode()
            || matches!(flags.parsing_while_debugging(), ParsingWhileDebugging::Yes)
        {
            return unique_ptr::new();
        }
        // These want to see what the main thread does with each function.
        if V8_FLAGS.log_function_events.to_value() {
            return unique_ptr::new();
        }
        let object = V8::get_current_platform();
        if ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()) < 2 {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(info, has_module_in_scope_chain);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, result = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        {
            rt::local!(FlatContent, mut content = source.get_flat_content(result.no_gc.deref_mut_2()));
            if !content.is_flat() {
                return unique_ptr::new();
            }
            if content.is_one_byte() {
                result.m().one_byte_source = content.to_one_byte_vector();
            } else {
                result.m().two_byte_source = content.to_uc16_vector();
            }
        }
        result.m().max_helpers =
            rt::clamp(source.length() as usize / Self::MIN_SIZE_FOR_HELPER, 1usize, Self::MAX_WORKERS) as i32;
        {
            rt::temp!(t, unique_ptr<ParallelPreparserJob, default_delete<ParallelPreparserJob>>);
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t_2 = V8::get_current_platform().post_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<ParallelPreparserJob>({
                *t.p().m() = make_unique(ParallelPreparserJob::new(result.get()));
                t.live()
            }), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_765_VALUE.p() })));
            result.job.assign_move::<(), (), ()>(t_2.p());
        }
        unique_ptr::new_move(result.p())
    }

    /// Waits until no other thread works for this any more. Of the results, only
    /// the preparse data stays valid.
    pub unsafe fn stop(&self) {
        if eq_unique_ptr(self.job, Ptr::null()) {
            return;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.stop, true, MEMORY_ORDER_RELAXED);
        let object = self.job.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        self.job.reset::<(), (), (), ()>(Ptr::null());
        for worker in rt::each_in(self.workers.p()) {
            worker.reset::<(), (), (), ()>(Ptr::null());
        }
        self.no_gc.base.reset();
    }

    /// The other threads.
    pub unsafe fn work(&self, delegate: Ptr<JobDelegate>) {
        let id = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as usize;
        let _cmp = id < Self::MAX_WORKERS;
        rt::check!(_cmp, v8_fatal, c"id < kMaxWorkers");
        if eq_unique_ptr(
            *self
                .workers
                .p()
                .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
                .add(id),
            Ptr::null(),
        ) {
            rt::scoped!(unique_ptr<Zone, default_delete<Zone>>, zone = make_unique_zone(self.allocator, c"parallel-preparser-results".p()));
            self.workers
                .p()
                .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
                .add(id)
                .assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_parallel_preparser_worker(self.p(), zone.get())).0,
                ));
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.zones.push_back(zone.p());
        }
        let worker = self
            .workers
            .p()
            .cast::<unique_ptr<ParallelPreparserWorker, default_delete<ParallelPreparserWorker>>>()
            .add(id)
            .get();
        worker.set_stack_limit(
            get_current_stack_position().wrapping_sub(V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize),
        );
        // Nobody waits for this one any more. More may have come than were expected.
        let mut expected = self.expected_workers.load(MEMORY_ORDER_RELAXED);
        while expected > 0
            && !self.expected_workers.compare_exchange_weak(
                expected.p(),
                expected.wrapping_sub(1),
                MEMORY_ORDER_RELAXED,
            )
        {}
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(&self.has_scout, true, MEMORY_ORDER_RELAXED)
        {
            worker.find_functions(delegate);
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &self.scout_is_done,
                true,
                MEMORY_ORDER_RELEASE,
            );
        }
        self.helpers.fetch_add(1, MEMORY_ORDER_RELAXED);
        loop {
            let batch = self.wait_for_batch_for_worker();
            if batch.is_null() {
                break;
            }
            let mut it = batch.begin;
            while it != batch.end {
                if self.is_stopped() {
                    break;
                }
                // If there is more to do than this, the next one has to come. That's not
                // left to the thread that finds the functions, since others wait for it,
                // and waking up a thread takes as long as to preparse a few functions.
                if self.batches_for_workers.load(MEMORY_ORDER_RELAXED)
                    > self.expected_workers.load(MEMORY_ORDER_RELAXED)
                {
                    self.wake_worker(delegate);
                }
                if it.try_claim() {
                    worker.preparse(it);
                }
                it = it.add(1);
            }
        }
        self.helpers.fetch_sub(1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn wake_worker(&self, delegate: Ptr<JobDelegate>) {
        if self.helpers.load(MEMORY_ORDER_RELAXED).wrapping_add(self.expected_workers.load(MEMORY_ORDER_RELAXED))
            >= self.max_helpers
        {
            return;
        }
        self.expected_workers.fetch_add(1, MEMORY_ORDER_RELAXED);
        ((*delegate.cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(delegate.raw());
    }
}
