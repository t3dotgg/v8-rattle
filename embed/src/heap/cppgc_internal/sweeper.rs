// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/sweeper.cc, src/heap/cppgc-internal/sweeper.h
// What libv8.so has in another form than src/heap/cppgc_internal/sweeper.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PageAllocatorVtable, TaskRunnerVtable};

impl DiscardingFreeHandler {
    #[inline]
    pub unsafe fn free(&self, block: FreeListBlock) {
        let unused_range = self.free_list.add_returning_unused_bounds(block);
        let aligned_begin_unused = round_up_usize(
            unused_range.first.raw() as usize,
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(self.page_allocator.raw())
                as isize,
        );
        let aligned_end_unused = round_down_usize(
            unused_range.second.raw() as usize,
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(self.page_allocator.raw())
                as isize,
        );
        if aligned_begin_unused < aligned_end_unused {
            let discarded_size = aligned_end_unused.wrapping_sub(aligned_begin_unused);
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(
                self.page_allocator.raw(),
                Ptr::new(aligned_begin_unused as *mut rt::c_void).raw(),
                aligned_end_unused.wrapping_sub(aligned_begin_unused),
            );
            self.page.increment_discarded_memory(discarded_size);
            self.page.space().raw_heap().heap().stats_collector().increment_discarded_memory(discarded_size);
        }
    }
}

impl SweepFinalizer {
    #[inline]
    pub unsafe fn finalize_page(&self, page_state: Ptr<SweptPageState>) {
        let page = page_state.page;
        // Call finalizers.
        let finalize_header = |header: Ptr<HeapObjectHeader>| {
            let size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
            header.finalize();
            set_memory_inaccessible(header.cast(), size);
        };
        let cage_base = CageBaseGlobal::get();
        let mut next_unfinalized: Ptr<HeapObjectHeader> = Ptr::null();
        let mut unfinalized_header = page_state.unfinalized_objects_head;
        while !unfinalized_header.is_null() {
            next_unfinalized = unfinalized_header.get_next_unfinalized(cage_base);
            finalize_header(unfinalized_header);
            unfinalized_header = next_unfinalized;
        }
        // Unmap page if empty.
        if page_state.is_empty {
            if matches!(self.empty_page_handling, EmptyPageHandling::Destroy) {
                if !page.is_large() {
                    *self.unused_destroyed_normal_pages.m() = (*self.unused_destroyed_normal_pages).wrapping_add(1);
                } else {
                    // Normal pages are added to the page pool when destroyed and thus
                    // cannot be used for a large page allocation.
                    self.m().largest_consecutive_block =
                        LargePage::from_mut(page).payload_size().max(self.largest_consecutive_block);
                }
                BasePage::destroy_with_page(page);
                return;
            }
            // Otherwise, we currently sweep on allocation. Reinitialize the empty
            // page and return it right away.
            let normal_page = NormalPage::from_mut(page);
            // If a space has been assigned to the finalizer, then repurpose empty
            // pages for that space. Otherwise just retain the current space for an
            // empty page.
            if !self.space.is_null() {
                normal_page.change_owner(self.space);
            }
            page_state.cached_free_list.clear();
            page_state.cached_free_list.add(FreeListBlock {
                address: normal_page.payload_start_mut().cast(),
                size: NormalPage::payload_size(),
            });
            page_state.unfinalized_free_list.clear();
            page_state.m().largest_new_free_list_entry = NormalPage::payload_size();
        }
        // We either swept a non-empty page for which the space should already match
        // or we swept an empty page for which the owner was changed.
        // Merge freelists without finalizers.
        let space_freelist = NormalPageSpace::from_mut(page.space()).free_list_mut();
        space_freelist.append(page_state.cached_free_list.p());
        // Merge freelist with finalizers.
        if !page_state.unfinalized_free_list.empty() {
            rt::scoped!(unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>>, handler = if should_discard_memory(self.free_memory_handling) { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_ptr(rt::new_at(rt::operator_new(size_of::<DiscardingFreeHandler>()).cast::<DiscardingFreeHandler>(), DiscardingFreeHandler::new(Ptr::new(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.platform.raw())), space_freelist, page)).cast()) } else { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_ptr(rt::new_at(rt::operator_new(size_of::<RegularFreeHandler>()).cast::<RegularFreeHandler>(), RegularFreeHandler::new(Ptr::new(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.platform.raw())), space_freelist, page)).cast()) });
            handler.free_free_list(page_state.unfinalized_free_list.p());
        }
        self.m().largest_consecutive_block = page_state.largest_new_free_list_entry.max(self.largest_consecutive_block);
        // After the page was fully finalized and freelists have been merged, verify
        // that the bitmap is consistent.
        // Add the page to the space.
        page.space().add_page(page);
    }
}

impl MutatorThreadSweeper {
    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        if should_discard_memory(self.free_memory_handling) {
            page.reset_discarded_memory();
        }
        rt::local!(result, InlinedFinalizationBuilderBaseResultType);
        if should_discard_memory(self.free_memory_handling) {
            sweep_normal_page_inlined_finalization_builder::<DiscardingFreeHandler>(
                result,
                page,
                Ptr::new(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.platform.raw())),
                self.sticky_bits,
            );
        } else {
            sweep_normal_page_inlined_finalization_builder::<RegularFreeHandler>(
                result,
                page,
                Ptr::new(((*self.platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.platform.raw())),
                self.sticky_bits,
            );
        }
        if result.is_empty && matches!(self.empty_page_handling, EmptyPageHandling::Destroy) {
            NormalPage::destroy_with_page(page);
            *self.unused_destroyed_normal_pages.m() = (*self.unused_destroyed_normal_pages).wrapping_add(1);
        } else {
            if !self.space.is_null() {
                page.change_owner(self.space);
            }
            let target_space = NormalPageSpace::from_mut(page.space());
            target_space.add_page(page.cast());
            if result.is_empty {
                (*target_space.free_list_mut())
                    .add(FreeListBlock { address: page.payload_start_mut().cast(), size: NormalPage::payload_size() });
            } else {
                target_space.free_list_mut().append(result.free_list.p());
            }
            // Verify that the bitmap is consistent with headers.
            self.m().largest_consecutive_block =
                (if result.is_empty { NormalPage::payload_size() } else { result.largest_new_free_list_entry })
                    .max(self.largest_consecutive_block);
        }
        true
    }
}

impl ConcurrentSweepTask {
    #[inline]
    pub unsafe fn new(
        platform: Ptr<Platform>,
        heap: Ptr<HeapBase>,
        space_states: Ptr<SpaceStates>,
        empty_normal_pages: Ptr<SweepingState>,
        empty_large_pages: Ptr<SweepingState>,
        free_memory_handling: FreeMemoryHandling,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap,
            page_allocator: Ptr::new(((*platform.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(platform.raw())),
            space_states,
            empty_normal_pages,
            empty_large_pages,
            current_sweeping_state: Ptr::null(),
            is_completed: AtomicBool::from_value(false),
            free_memory_handling,
            sticky_bits: heap.sticky_bits(),
        };
        this.vptr = Ptr::new(rt::table!(CONCURRENT_SWEEP_TASK_VTABLE));
        this
    }

    /// Returns true if sweeping completed, or false if it yielded.
    #[inline]
    pub unsafe fn sweep_state_or_yield(&self, delegate: Ptr<JobDelegate>, state: Ptr<SweepingState>) -> bool {
        self.m().current_sweeping_state = state;
        loop {
            let page = state.unswept_pages.pop();
            if !page.to_bool() {
                break;
            }
            self.p().cast::<HeapVisitor<Self>>().traverse_base_page_concurrent_sweep_task(*page.deref_mut());
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return false;
            }
        }
        self.m().current_sweeping_state = Ptr::null();
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSweepTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut ConcurrentSweepTask),
    pub delete: unsafe extern "C" fn(*mut ConcurrentSweepTask),
    pub run: unsafe extern "C" fn(*mut ConcurrentSweepTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ConcurrentSweepTask, usize) -> usize,
}

unsafe extern "C" fn concurrent_sweep_task_vtable_destroy(p0: *mut ConcurrentSweepTask) { (*p0).destroy() }

unsafe extern "C" fn concurrent_sweep_task_vtable_delete(p0: *mut ConcurrentSweepTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn concurrent_sweep_task_vtable_run(p0: *mut ConcurrentSweepTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn concurrent_sweep_task_vtable_get_max_concurrency(
    p0: *const ConcurrentSweepTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static CONCURRENT_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentSweepTaskVtable {
            destroy: concurrent_sweep_task_vtable_destroy,
            delete: concurrent_sweep_task_vtable_delete,
            run: concurrent_sweep_task_vtable_run,
            get_max_concurrency: concurrent_sweep_task_vtable_get_max_concurrency,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalSweepTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut IncrementalSweepTask),
    pub delete: unsafe extern "C" fn(*mut IncrementalSweepTask),
    pub run: unsafe extern "C" fn(*mut IncrementalSweepTask),
}

impl SweeperImpl {
    #[inline]
    pub unsafe fn start(&self, config: SweepingConfig) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.stats_collector, StatsCollectorScopeId::AtomicSweep));
        self.m().is_in_progress = true;
        self.m().config = config;
        if !self.foreground_task_runner.to_bool() {
            // The sweeper is already initialized when the platform may not be able to
            // return a foreground task runner. Lazily initialize the runners on first
            // sweep.
            self.foreground_task_runner.assign_move(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<_, shared_ptr<TaskRunner>>(((*self
                    .platform
                    .cast::<Ptr<PlatformVtable>>())
                .get_foreground_task_runner_2)(
                    self.platform.raw(),
                    FOREGROUND_REGULAR_PRIORITY as u8,
                )))
                .0,
            ));
            self.low_priority_foreground_task_runner.assign_move(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<_, shared_ptr<TaskRunner>>(((*self
                    .platform
                    .cast::<Ptr<PlatformVtable>>())
                .get_foreground_task_runner_2)(
                    self.platform.raw(),
                    FOREGROUND_LOW_PRIORITY as u8,
                )))
                .0,
            ));
            // Having a low priority runner implies having a regular runner as well.
            rt::check!(
                self.low_priority_foreground_task_runner.get().is_null()
                    || !self.foreground_task_runner.get().is_null(),
                v8_fatal,
                c"low_priority_foreground_task_runner_.get() implies foreground_task_runner_.get()"
            );
            let supports_non_nestable_tasks = |runner: Ptr<shared_ptr<TaskRunner>>| {
                runner.to_bool()
                    && {
                        let object = runner.arrow();
                        ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw())
                    }
                    && {
                        let object = runner.arrow();
                        ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_delayed_tasks_enabled)(object.raw())
                    }
            };
            if !supports_non_nestable_tasks(self.foreground_task_runner.p())
                || !supports_non_nestable_tasks(self.low_priority_foreground_task_runner.p())
            {
                self.foreground_task_runner.reset();
                self.low_priority_foreground_task_runner.reset();
            }
        }
        if should_discard_memory(self.config.free_memory_handling) {
            // The discarded counter will be recomputed.
            self.heap.heap().stats_collector().reset_discarded_memory();
        }
        Ptr::to(&mut PrepareForSweepVisitor::new(
            self.heap.heap(),
            self.space_states.p(),
            self.empty_normal_pages.p(),
            self.empty_large_pages.p(),
            config.compactable_space_handling,
        ))
        .run(self.heap);
        if config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8 {
            self.schedule_low_priority_incremental_sweeping(optional_3::new());
            self.schedule_incremental_sweeping(optional_3::from_value_2(
                Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS,
            ));
        }
        if config.sweeping_type as u8 >= HeapSweepingType::IncrementalAndConcurrent as u8 {
            self.schedule_concurrent_sweeping();
        }
    }

    #[inline]
    pub unsafe fn finish_if_running(&self) -> bool {
        if !self.is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if self.is_sweeping_on_mutator_thread {
            return false;
        }
        {
            rt::scoped!(
                optional<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >,
                stats_scope = optional::<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >::new()
            );
            if !matches!(self.config.sweeping_type, HeapSweepingType::Atomic) {
                stats_scope.emplace_with_2_args_2::<StatsCollector, StatsCollectorScopeId>(
                    self.stats_collector.p(),
                    Ptr::to(&mut StatsCollectorScopeId::IncrementalSweep),
                );
            }
            let _inner_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(self.stats_collector, StatsCollectorScopeId::SweepFinish));
            if self.concurrent_sweeper_handle.to_bool()
                && {
                    let object = self.concurrent_sweeper_handle.arrow();
                    ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
                }
                && {
                    let object = self.concurrent_sweeper_handle.arrow();
                    ((*object.cast::<Ptr<JobHandleVtable>>()).update_priority_enabled)(object.raw())
                }
            {
                let object = self.concurrent_sweeper_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).update_priority)(
                    object.raw(),
                    BACKGROUND_BOOSTED_PRIORITY as u8,
                );
            }
            self.finish();
        }
        self.notify_done();
        true
    }

    #[inline]
    pub unsafe fn is_concurrent_sweeping_done(&self) -> bool {
        !self.concurrent_sweeper_handle.to_bool()
            || !{
                let object = self.concurrent_sweeper_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
            || !{
                let object = self.concurrent_sweeper_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_active)(object.raw())
            }
    }

    #[inline]
    pub unsafe fn finish_if_out_of_work(&self) {
        if !self.is_in_progress || self.is_sweeping_on_mutator_thread {
            return;
        }
        // We only finish through this method if concurrent sweeping is enabled but
        // not running anymore. All other paths finish sweeping through incremental
        // steps.
        if !self.concurrent_sweeper_handle.to_bool()
            || !{
                let object = self.concurrent_sweeper_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
            || {
                let object = self.concurrent_sweeper_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_active)(object.raw())
            }
        {
            return;
        }
        // At this point we know that the concurrent sweeping task has run
        // out-of-work: all pages are swept. The main thread still needs to finalize
        // swept pages.
        if any_of_ptr(self.space_states.begin_mut(), self.space_states.end_mut(), |state: Ptr<SweepingState>| {
            !state.swept_unfinalized_pages.is_empty()
        }) {
            return;
        }
        if !self.empty_normal_pages.swept_unfinalized_pages.is_empty()
            || !self.empty_large_pages.swept_unfinalized_pages.is_empty()
        {
            return;
        }
        // All pages have also been finalized. Finalizing pages likely occurred on
        // allocation, in which sweeping is not finalized even though all work is
        // done.
        {
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.stats_collector, StatsCollectorScopeId::SweepFinishIfOutOfWork
            ));
            self.finalize_sweep();
        }
        self.notify_done();
    }

    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping_for_testing(&self) {
        if self.concurrent_sweeper_handle.to_bool() {
            let object = self.concurrent_sweeper_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        }
    }
}

unsafe extern "C" fn incremental_sweep_task_vtable_destroy(p0: *mut IncrementalSweepTask) { (*p0).destroy() }

unsafe extern "C" fn incremental_sweep_task_vtable_delete(p0: *mut IncrementalSweepTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn incremental_sweep_task_vtable_run(p0: *mut IncrementalSweepTask) { (*p0).run() }

pub static INCREMENTAL_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalSweepTaskVtable {
            destroy: incremental_sweep_task_vtable_destroy,
            delete: incremental_sweep_task_vtable_delete,
            run: incremental_sweep_task_vtable_run,
        },
    },));

impl SweeperImpl {
    #[inline]
    pub unsafe fn schedule_concurrent_sweeping(&self) {
        self.concurrent_sweeper_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(((*self
                .platform
                .cast::<Ptr<
                PlatformVtable,
            >>(
            ))
            .post_job)(
                self.platform.raw(),
                BACKGROUND_REGULAR_PRIORITY as u8,
                rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>,
                    >(ConcurrentSweepTask::new(
                        self.platform,
                        self.heap.heap(),
                        self.space_states.p(),
                        self.empty_normal_pages.p(),
                        self.empty_large_pages.p(),
                        self.config.free_memory_handling,
                    )))
                    .0,
                ))),
            )))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn cancel_all_sweeping_tasks(&self) {
        if self.incremental_sweeper_handle.to_bool() {
            self.incremental_sweeper_handle.cancel();
        }
        if self.incremental_sweeper_low_priority_handle.to_bool() {
            self.incremental_sweeper_low_priority_handle.cancel();
        }
        if self.concurrent_sweeper_handle.to_bool() && {
            let object = self.concurrent_sweeper_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        } {
            let object = self.concurrent_sweeper_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        }
    }
}
