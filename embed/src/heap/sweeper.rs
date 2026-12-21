// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h
// What libv8.so has in another form than src/heap/sweeper.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PageAllocatorVtable, PlatformVtable};

impl SweeperSweepingState<{ SweepingScope::Major as i32 }> {
    pub unsafe fn has_valid_job(&self) -> bool {
        self.job_handle.to_bool() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        }
    }

    pub unsafe fn has_active_job(&self) -> bool {
        self.has_valid_job() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_active)(object.raw())
        }
    }

    pub unsafe fn stop_concurrent_sweeping(&self) {
        if self.has_valid_job() {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
    }

    pub unsafe fn start_concurrent_sweeping(&self) {
        if V8_FLAGS.concurrent_sweeping.to_value() && !self.sweeper.heap.delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>, job = make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(MajorSweeperJob::new(self.sweeper.heap.isolate(), self.sweeper)));
            let scope_id: ScopeId = if SweepingScope::Major == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.sweeper.heap.tracer(), scope_id, ThreadKind::Main));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MajorSweeperJob::MAX_TASKS
                .min(((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()).wrapping_add(1));
            if self.concurrent_sweepers.empty() {
                for _ in 0..max_concurrent_sweeper_count {
                    self.concurrent_sweepers.emplace_back_with_arg::<Ptr<Ptr<Sweeper>>, _>(self.sweeper);
                }
            }
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_157_VALUE.p() }),
                ))
                .0,
            ));
        }
    }

    pub unsafe fn join_sweeping(&self) {
        if self.has_valid_job() {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        }
    }

    pub unsafe fn pause(&self) {
        if !self.job_handle.to_bool()
            || !{
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return;
        }
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        self.job_handle.reset::<(), (), (), ()>(Ptr::null());
    }
}

impl ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn concurrent_sweep_space(
        &self,
        identity: AllocationSpace,
        delegate: Ptr<JobDelegate>,
        is_main_thread: bool,
    ) -> bool {
        while !((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
            let page = self.sweeper.get_sweeping_page_safe(identity);
            if page.is_null() {
                return true;
            }
            self.local_sweeper.parallel_sweep_page(page, identity, SweepingMode::LazyOrConcurrent, is_main_thread);
        }
        false
    }
}

impl ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn concurrent_sweep_space(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) -> bool {
        while !((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
            let page = self.sweeper.get_sweeping_page_safe(NEW_SPACE);
            if page.is_null() {
                return true;
            }
            self.local_sweeper.parallel_sweep_page(page, NEW_SPACE, SweepingMode::LazyOrConcurrent, is_main_thread);
        }
        false
    }
}

impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        self.run_impl(
            delegate,
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw())
                && self.sweeper.heap.is_main_thread(),
        );
    }
}

impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.sweeper.heap.isolate()));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MajorSweeperMainThread")
            } else {
                string_view::of(c"MajorSweeperBgThread")
            })
        );
        let offset = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as i32;
        let concurrent_sweeper = self.concurrent_sweepers.index_mut(offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer,
            self.sweeper.get_tracing_scope(AllocationSpace::OLD_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        for i in 0..Self::NUMBER_OF_MAJOR_SWEEPING_SPACES {
            let space_id = AllocationSpace::from_raw(
                (AllocationSpace::FIRST_SWEEPABLE_SPACE as i32
                    + 1
                    + (offset + i) % Self::NUMBER_OF_MAJOR_SWEEPING_SPACES) as u32,
            );
            if !concurrent_sweeper.concurrent_sweep_space(space_id, delegate, is_main_thread) {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MajorSweeperJobVtable {
    pub destroy: unsafe extern "C" fn(*mut MajorSweeperJob),
    pub delete: unsafe extern "C" fn(*mut MajorSweeperJob),
    pub run: unsafe extern "C" fn(*mut MajorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const MajorSweeperJob, usize) -> usize,
}

unsafe extern "C" fn major_sweeper_job_vtable_destroy(p0: *mut MajorSweeperJob) { (*p0).destroy() }

unsafe extern "C" fn major_sweeper_job_vtable_delete(p0: *mut MajorSweeperJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn major_sweeper_job_vtable_run(p0: *mut MajorSweeperJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn major_sweeper_job_vtable_get_max_concurrency(p0: *const MajorSweeperJob, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static MAJOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MajorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MajorSweeperJobVtable {
        destroy: major_sweeper_job_vtable_destroy,
        delete: major_sweeper_job_vtable_delete,
        run: major_sweeper_job_vtable_run,
        get_max_concurrency: major_sweeper_job_vtable_get_max_concurrency,
    },
},));

impl MinorSweeperJob {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        self.run_impl(
            delegate,
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw())
                && self.sweeper.heap.is_main_thread(),
        );
    }
}

impl MinorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>, is_main_thread: bool) {
        let offset = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as i32;
        let concurrent_sweeper = self.concurrent_sweepers.index_mut(offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer,
            self.sweeper.get_tracing_scope(AllocationSpace::NEW_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.sweeper.heap.isolate()));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MinorSweeperMainThread")
            } else {
                string_view::of(c"MinorSweeperBgThread")
            })
        );
        if !concurrent_sweeper.concurrent_sweep_space(delegate, is_main_thread) {
            return;
        }
        concurrent_sweeper.concurrent_sweep_promoted_pages(delegate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorSweeperJobVtable {
    pub destroy: unsafe extern "C" fn(*mut MinorSweeperJob),
    pub delete: unsafe extern "C" fn(*mut MinorSweeperJob),
    pub run: unsafe extern "C" fn(*mut MinorSweeperJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const MinorSweeperJob, usize) -> usize,
}

unsafe extern "C" fn minor_sweeper_job_vtable_destroy(p0: *mut MinorSweeperJob) { (*p0).destroy() }

unsafe extern "C" fn minor_sweeper_job_vtable_delete(p0: *mut MinorSweeperJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn minor_sweeper_job_vtable_run(p0: *mut MinorSweeperJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn minor_sweeper_job_vtable_get_max_concurrency(p0: *const MinorSweeperJob, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static MINOR_SWEEPER_JOB_VTABLE: rt::Const<(rt::VTable<MinorSweeperJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorSweeperJobVtable {
        destroy: minor_sweeper_job_vtable_destroy,
        delete: minor_sweeper_job_vtable_delete,
        run: minor_sweeper_job_vtable_run,
        get_max_concurrency: minor_sweeper_job_vtable_get_max_concurrency,
    },
},));

impl SweeperSweepingState<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper> {
    pub unsafe fn has_valid_job(&self) -> bool {
        self.job_handle.to_bool() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        }
    }

    pub unsafe fn has_active_job(&self) -> bool {
        self.has_valid_job() && {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_active)(object.raw())
        }
    }

    pub unsafe fn stop_concurrent_sweeping(&self) {
        if self.has_valid_job() {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
    }

    pub unsafe fn start_concurrent_sweeping(&self) {
        if V8_FLAGS.concurrent_sweeping.to_value() && !self.sweeper.heap.delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>, job = make_unique::<_, unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>>(MinorSweeperJob::new(self.sweeper.heap.isolate(), self.sweeper)));
            let scope_id: ScopeId = if SweepingScope::Minor == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope =
                rt::scoped(GCTracerScope::with_thread_kind(self.sweeper.heap.tracer(), scope_id, ThreadKind::Main));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MinorSweeperJob::MAX_TASKS
                .min(((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()).wrapping_add(1));
            if self.concurrent_sweepers.empty() {
                for _ in 0..max_concurrent_sweeper_count {
                    self.concurrent_sweepers.emplace_back_with_arg::<Ptr<Ptr<Sweeper>>, _>(self.sweeper);
                }
            }
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_281_VALUE.p() }),
                ))
                .0,
            ));
        }
    }

    pub unsafe fn join_sweeping(&self) {
        if self.has_valid_job() {
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        }
    }
}

impl LocalSweeper {
    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_with_delegate(
        &self,
        delegate: Ptr<JobDelegate>,
    ) -> bool {
        self.contribute_and_wait_for_promoted_pages_iteration_impl(move || {
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw())
        })
    }

    pub unsafe fn parallel_iterate_promoted_pages_with_delegate(&self, delegate: Ptr<JobDelegate>) -> bool {
        self.parallel_iterate_promoted_pages_impl(move || {
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw())
        })
    }
}

impl Sweeper {
    pub unsafe fn zero_or_discard_unused_memory(&self, page: Ptr<NormalPage>, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        let unused_end = addr.wrapping_add(size);
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if page.is_executable() {
            scope.emplace_with_arg::<Ptr<[i8; 27]>, [i8; 27], ()>(Ptr::new(rt::literal(
                b"For zeroing unused memory.\0",
            )));
        }
        let discard_area = Self::compute_discard_memory_area(unused_start, unused_end);
        let discard_empty_pages = true;
        if discard_empty_pages && discard_area.to_bool_2() {
            let page_allocator = self.heap.memory_allocator_mut().page_allocator(page.owner_identity());
            check!(((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(page_allocator.raw(), Ptr::new(discard_area.begin() as *mut rt::c_void).raw(), discard_area.size()), c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if V8_FLAGS.zero_unused_memory.to_value() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    Ptr::new(unused_start as *mut rt::c_void),
                    0i32,
                    discard_area.begin().wrapping_sub(unused_start),
                );
                rt::memset(
                    Ptr::new(discard_area.end() as *mut rt::c_void),
                    0i32,
                    unused_end.wrapping_sub(discard_area.end()),
                );
            }
        } else if V8_FLAGS.zero_unused_memory.to_value() {
            // Unused memory does not span a full OS page. Simply clear all of the
            // unused memory. This helps with OS page compression.
            rt::memset(Ptr::new(unused_start as *mut rt::c_void), 0i32, unused_end.wrapping_sub(unused_start));
        }
    }
}
