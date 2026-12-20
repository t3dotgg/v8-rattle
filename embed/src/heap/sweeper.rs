// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/sweeper.cc, src/heap/sweeper.h
// What libv8.so has in another form than src/heap/sweeper.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PageAllocatorVtable, PlatformVtable};

impl SweeperSweepingState<{ SweepingScope::Major as i32 }> {
    pub unsafe fn has_valid_job(this: *const Self) -> bool {
        (*this).job_handle.to_bool() && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        }
    }

    pub unsafe fn has_active_job(this: *const Self) -> bool {
        Self::has_valid_job(this) && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_active)(object)
        }
    }

    pub unsafe fn stop_concurrent_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        if V8_FLAGS.concurrent_sweeping.to_value() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>, job = make_unique::<_, unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>>(MajorSweeperJob::new(Heap::isolate((*(*this).sweeper).heap), (*this).sweeper)));
            let scope_id: ScopeId = if SweepingScope::Major == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MajorSweeperJob::MAX_TASKS
                .min(((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1));
            if vector::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector::emplace_back_with_arg(&raw mut (*this).concurrent_sweepers, (*this).sweeper);
                }
            }
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn join_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }

    pub unsafe fn pause(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).job_handle,
            ptr::null_mut(),
        );
    }
}

impl ConcurrentMajorSweeper {
    #[inline]
    pub unsafe fn concurrent_sweep_space(
        this: *mut Self,
        identity: AllocationSpace,
        delegate: *mut JobDelegate,
        is_main_thread: bool,
    ) -> bool {
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
            let page = Sweeper::get_sweeping_page_safe((*this).sweeper, identity);
            if page.is_null() {
                return true;
            }
            LocalSweeper::parallel_sweep_page(
                &raw mut (*this).local_sweeper,
                page,
                identity,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }
}

impl ConcurrentMinorSweeper {
    #[inline]
    pub unsafe fn concurrent_sweep_space(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) -> bool {
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
            let page = Sweeper::get_sweeping_page_safe((*this).sweeper, NEW_SPACE);
            if page.is_null() {
                return true;
            }
            LocalSweeper::parallel_sweep_page(
                &raw mut (*this).local_sweeper,
                page,
                NEW_SPACE,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
            );
        }
        false
    }
}

impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run_impl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
                && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }
}

impl MajorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MajorSweeperMainThread")
            } else {
                string_view::of(c"MajorSweeperBgThread")
            })
        );
        let offset = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32;
        let concurrent_sweeper = vector::index_mut((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::OLD_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        for i in 0..Self::NUMBER_OF_MAJOR_SWEEPING_SPACES {
            let space_id = AllocationSpace::from_raw(
                (AllocationSpace::FIRST_SWEEPABLE_SPACE as i32
                    + 1
                    + (offset + i) % Self::NUMBER_OF_MAJOR_SWEEPING_SPACES) as u32,
            );
            if !ConcurrentMajorSweeper::concurrent_sweep_space(concurrent_sweeper, space_id, delegate, is_main_thread) {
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

unsafe extern "C" fn major_sweeper_job_vtable_destroy(p0: *mut MajorSweeperJob) { MajorSweeperJob::destroy(p0) }

unsafe extern "C" fn major_sweeper_job_vtable_delete(p0: *mut MajorSweeperJob) {
    MajorSweeperJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn major_sweeper_job_vtable_run(p0: *mut MajorSweeperJob, p1: *mut JobDelegate) {
    MajorSweeperJob::run(p0, p1)
}

unsafe extern "C" fn major_sweeper_job_vtable_get_max_concurrency(p0: *const MajorSweeperJob, p1: usize) -> usize {
    MajorSweeperJob::get_max_concurrency(p0, p1)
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
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        Self::run_impl(
            this,
            delegate,
            ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
                && Heap::is_main_thread((*(*this).sweeper).heap),
        );
    }
}

impl MinorSweeperJob {
    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate, is_main_thread: bool) {
        let offset = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as i32;
        let concurrent_sweeper = vector::index_mut((*this).concurrent_sweepers, offset as usize);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            Sweeper::get_tracing_scope((*this).sweeper, AllocationSpace::NEW_SPACE, is_main_thread),
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).sweeper).heap)));
        synchronization_point!(
            (if is_main_thread {
                string_view::of(c"MinorSweeperMainThread")
            } else {
                string_view::of(c"MinorSweeperBgThread")
            })
        );
        if !ConcurrentMinorSweeper::concurrent_sweep_space(concurrent_sweeper, delegate, is_main_thread) {
            return;
        }
        ConcurrentMinorSweeper::concurrent_sweep_promoted_pages(concurrent_sweeper, delegate);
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

unsafe extern "C" fn minor_sweeper_job_vtable_destroy(p0: *mut MinorSweeperJob) { MinorSweeperJob::destroy(p0) }

unsafe extern "C" fn minor_sweeper_job_vtable_delete(p0: *mut MinorSweeperJob) {
    MinorSweeperJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn minor_sweeper_job_vtable_run(p0: *mut MinorSweeperJob, p1: *mut JobDelegate) {
    MinorSweeperJob::run(p0, p1)
}

unsafe extern "C" fn minor_sweeper_job_vtable_get_max_concurrency(p0: *const MinorSweeperJob, p1: usize) -> usize {
    MinorSweeperJob::get_max_concurrency(p0, p1)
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
    pub unsafe fn has_valid_job(this: *const Self) -> bool {
        (*this).job_handle.to_bool() && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        }
    }

    pub unsafe fn has_active_job(this: *const Self) -> bool {
        Self::has_valid_job(this) && {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_active)(object)
        }
    }

    pub unsafe fn stop_concurrent_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    pub unsafe fn start_concurrent_sweeping(this: *mut Self) {
        if V8_FLAGS.concurrent_sweeping.to_value() && !(*(*(*this).sweeper).heap).delay_sweeper_tasks_for_testing {
            rt::scoped!(unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>, job = make_unique::<_, unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>>(MinorSweeperJob::new(Heap::isolate((*(*this).sweeper).heap), (*this).sweeper)));
            let scope_id: ScopeId = if SweepingScope::Minor == SweepingScope::Minor {
                ScopeId::MINOR_MS_SWEEP_START_JOBS
            } else {
                ScopeId::MC_SWEEP_START_JOBS
            };
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).sweeper).heap),
                scope_id,
                ThreadKind::Main,
            ));
            let object = V8::get_current_platform();
            let max_concurrent_sweeper_count = MinorSweeperJob::MAX_TASKS
                .min(((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1));
            if vector::empty(&raw const (*this).concurrent_sweepers) {
                for _ in 0..max_concurrent_sweeper_count {
                    vector::emplace_back_with_arg(&raw mut (*this).concurrent_sweepers, (*this).sweeper);
                }
            }
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_751_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn join_sweeping(this: *mut Self) {
        if Self::has_valid_job(this) {
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }
}

impl LocalSweeper {
    /// Intended to be called either with a JobDelegate from a job. Returns true
    /// if iteration is finished.
    pub unsafe fn contribute_and_wait_for_promoted_pages_iteration_with_delegate(
        this: *mut Self,
        delegate: *mut JobDelegate,
    ) -> bool {
        Self::contribute_and_wait_for_promoted_pages_iteration_impl(this, move || {
            ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate)
        })
    }

    pub unsafe fn parallel_iterate_promoted_pages_with_delegate(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        Self::parallel_iterate_promoted_pages_impl(this, move || {
            ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate)
        })
    }
}

impl Sweeper {
    pub unsafe fn tear_down(this: *mut Self) {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::stop_concurrent_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::stop_concurrent_sweeping(
            &raw mut (*this).major_sweeping_state,
        );
    }
}

impl Sweeper {
    /// Finishes all major sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_major_jobs(this: *mut Self) {
        if !Self::major_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                if is_main_thread { ScopeId::MC_SWEEP } else { ScopeId::MC_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            Self::for_all_sweeping_spaces(this, move |space: AllocationSpace| {
                if matches!(space, AllocationSpace::NEW_SPACE) {
                    return;
                }
                LocalSweeper::parallel_sweep_space(
                    &raw mut (*this).main_thread_local_sweeper,
                    space,
                    SweepingMode::LazyOrConcurrent,
                    is_main_thread,
                    u32::MAX,
                );
            });
        }
        // Join all concurrent tasks.
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::join_sweeping(&raw mut (*this).major_sweeping_state);
        // All jobs are done but we still remain in sweeping state here.
        Self::for_all_sweeping_spaces(this, move |space: AllocationSpace| {
            if matches!(space, AllocationSpace::NEW_SPACE) {
                return;
            }
            check!(
                vector::empty(
                    (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                        .offset(Self::get_sweep_space_index(space) as isize)
                ),
                c"sweeping_list_[GetSweepSpaceIndex(space)].empty()"
            );
        });
    }

    /// Finishes all minor sweeping tasks/work without changing the sweeping state.
    pub unsafe fn finish_minor_jobs(this: *mut Self) {
        if !Self::minor_sweeping_in_progress(this) {
            return;
        }
        {
            let is_main_thread = Heap::is_main_thread((*this).heap);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                if is_main_thread { ScopeId::MINOR_MS_SWEEP } else { ScopeId::MINOR_MS_BACKGROUND_SWEEPING },
                if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
            ));
            LocalSweeper::parallel_sweep_space(
                &raw mut (*this).main_thread_local_sweeper,
                NEW_SPACE,
                SweepingMode::LazyOrConcurrent,
                is_main_thread,
                u32::MAX,
            );
            // Array buffer sweeper may have grabbed a page for iteration to contribute.
            // Wait until it has finished iterating.
            LocalSweeper::contribute_and_wait_for_promoted_pages_iteration(&raw mut (*this).main_thread_local_sweeper);
        }
        // Join all concurrent tasks.
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::join_sweeping(
            &raw mut (*this).minor_sweeping_state,
        );
        // All jobs are done but we still remain in sweeping state here.
        check!(
            vector::empty(
                (&raw mut (*this).sweeping_list as *mut vector<*mut NormalPage, allocator<*mut NormalPage>>)
                    .offset(Self::get_sweep_space_index(NEW_SPACE) as isize)
            ),
            c"sweeping_list_[GetSweepSpaceIndex(kNewSpace)].empty()"
        );
        check!(
            vector::empty(&raw const (*this).sweeping_list_for_promoted_page_iteration),
            c"sweeping_list_for_promoted_page_iteration_.empty()"
        );
    }

    pub unsafe fn are_minor_sweeper_tasks_running(this: *const Self) -> bool {
        SweeperSweepingState::<{ SweepingScope::Minor as i32 }, ConcurrentMinorSweeper>::has_active_job(
            &raw const (*this).minor_sweeping_state,
        )
    }

    pub unsafe fn are_major_sweeper_tasks_running(this: *const Self) -> bool {
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::has_active_job(&raw const (*this).major_sweeping_state)
    }

    pub unsafe fn using_major_sweeper_tasks(this: *const Self) -> bool {
        <SweeperSweepingState<{ SweepingScope::Major as i32 }>>::has_valid_job(&raw const (*this).major_sweeping_state)
    }

    pub unsafe fn zero_or_discard_unused_memory(this: *mut Self, page: *mut NormalPage, addr: usize, size: usize) {
        if size < size_of::<FreeSpace>() {
            return;
        }
        let unused_start = addr.wrapping_add(size_of::<FreeSpace>());
        let unused_end = addr.wrapping_add(size);
        rt::scoped!(OptionalRwxMemoryWriteScope, scope = OptionalRwxMemoryWriteScope::new());
        if BasePage::is_executable(page as *const BasePage) {
            OptionalRwxMemoryWriteScope::emplace_i8(&raw mut scope, rt::literal(b"For zeroing unused memory.\0"));
        }
        let discard_area = Self::compute_discard_memory_area(unused_start, unused_end);
        let discard_empty_pages = true;
        if discard_empty_pages && optional::to_bool_2(&raw const discard_area) {
            let page_allocator = MemoryAllocator::page_allocator(
                Heap::memory_allocator_mut((*this).heap),
                BasePage::owner_identity(page as *const BasePage),
            );
            check!(((**(page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(page_allocator, (*optional::arrow(&raw const discard_area)).begin() as *mut rt::c_void, (*optional::arrow(&raw const discard_area)).size()), c"page_allocator->DiscardSystemPages( reinterpret_cast<void*>(discard_area->begin()), discard_area->size())");
            if V8_FLAGS.zero_unused_memory.to_value() {
                // Now zero unused memory right before and after the discarded OS pages to
                // help with OS page compression.
                rt::memset(
                    unused_start as *mut rt::c_void,
                    0i32,
                    (*optional::arrow(&raw const discard_area)).begin().wrapping_sub(unused_start),
                );
                rt::memset(
                    (*optional::arrow(&raw const discard_area)).end() as *mut rt::c_void,
                    0i32,
                    unused_end.wrapping_sub((*optional::arrow(&raw const discard_area)).end()),
                );
            }
        } else if V8_FLAGS.zero_unused_memory.to_value() {
            // Unused memory does not span a full OS page. Simply clear all of the
            // unused memory. This helps with OS page compression.
            rt::memset(unused_start as *mut rt::c_void, 0i32, unused_end.wrapping_sub(unused_start));
        }
    }
}
