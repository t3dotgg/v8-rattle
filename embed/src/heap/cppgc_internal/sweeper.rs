// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/sweeper.cc, src/heap/cppgc-internal/sweeper.h
// What libv8.so has in another form than src/heap/cppgc_internal/sweeper.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PageAllocatorVtable, TaskRunnerVtable};
use crate::lib::memory::ConstructWithHeap_2;

impl DiscardingFreeHandler {
    #[inline]
    pub unsafe fn free(this: *mut Self, block: FreeListBlock) {
        let unused_range = FreeList::add_returning_unused_bounds((*this).free_list, block);
        let aligned_begin_unused = round_up_usize(
            unused_range.first as usize,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).commit_page_size)((*this).page_allocator)
                as isize,
        );
        let aligned_end_unused = round_down_usize(
            unused_range.second as usize,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).commit_page_size)((*this).page_allocator)
                as isize,
        );
        if aligned_begin_unused < aligned_end_unused {
            let discarded_size = aligned_end_unused.wrapping_sub(aligned_begin_unused);
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).discard_system_pages)(
                (*this).page_allocator,
                aligned_begin_unused as *mut rt::c_void,
                aligned_end_unused.wrapping_sub(aligned_begin_unused),
            );
            BasePage::increment_discarded_memory((*this).page, discarded_size);
            StatsCollector::increment_discarded_memory(
                HeapBase::stats_collector(RawHeap::heap(BaseSpace::raw_heap(BasePage::space((*this).page)))),
                discarded_size,
            );
        }
    }
}

impl SweepFinalizer {
    #[inline]
    pub unsafe fn finalize_page(this: *mut Self, page_state: *mut SweptPageState) {
        let page = (*page_state).page;
        // Call finalizers.
        let finalize_header = |header: *mut HeapObjectHeader| {
            let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
            HeapObjectHeader::finalize(header);
            set_memory_inaccessible(header as *mut rt::c_void, size);
        };
        let cage_base = CageBaseGlobal::get();
        let mut next_unfinalized: *mut HeapObjectHeader = std::ptr::null_mut::<HeapObjectHeader>();
        let mut unfinalized_header = (*page_state).unfinalized_objects_head;
        while !unfinalized_header.is_null() {
            next_unfinalized = (*unfinalized_header).get_next_unfinalized(cage_base);
            finalize_header(unfinalized_header);
            unfinalized_header = next_unfinalized;
        }
        // Unmap page if empty.
        if (*page_state).is_empty {
            if matches!((*this).empty_page_handling, EmptyPageHandling::Destroy) {
                if !BasePage::is_large(page) {
                    *(*this).unused_destroyed_normal_pages = (*(*this).unused_destroyed_normal_pages).wrapping_add(1);
                } else {
                    // Normal pages are added to the page pool when destroyed and thus
                    // cannot be used for a large page allocation.
                    (*this).largest_consecutive_block =
                        LargePage::payload_size(LargePage::from_mut(page)).max((*this).largest_consecutive_block);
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
            if !(*this).space.is_null() {
                BasePage::change_owner(normal_page as *mut BasePage, (*this).space);
            }
            FreeList::clear(&raw mut (*page_state).cached_free_list);
            FreeList::add(
                &raw mut (*page_state).cached_free_list,
                FreeListBlock {
                    address: NormalPage::payload_start_mut(normal_page) as *mut rt::c_void,
                    size: NormalPage::payload_size(),
                },
            );
            vector::<FreeListBlock, allocator<FreeListBlock>>::clear(&raw mut (*page_state).unfinalized_free_list);
            (*page_state).largest_new_free_list_entry = NormalPage::payload_size();
        }
        // We either swept a non-empty page for which the space should already match
        // or we swept an empty page for which the owner was changed.
        // Merge freelists without finalizers.
        let space_freelist = NormalPageSpace::free_list_mut(NormalPageSpace::from_mut(BasePage::space(page)));
        FreeList::append(space_freelist, &raw mut (*page_state).cached_free_list);
        // Merge freelist with finalizers.
        if !vector::<FreeListBlock, allocator<FreeListBlock>>::empty(&raw const (*page_state).unfinalized_free_list) {
            rt::scoped!(unique_ptr<FreeHandlerBase, default_delete<FreeHandlerBase>>, handler = if should_discard_memory((*this).free_memory_handling) { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_p(rt::new_at(rt::operator_new(size_of::<DiscardingFreeHandler>()) as *mut DiscardingFreeHandler, DiscardingFreeHandler::new(((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform), space_freelist, page)) as *mut FreeHandlerBase) } else { unique_ptr::<FreeHandlerBase, default_delete<FreeHandlerBase>>::with_p(rt::new_at(rt::operator_new(size_of::<RegularFreeHandler>()) as *mut RegularFreeHandler, RegularFreeHandler::new(((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform), space_freelist, page)) as *mut FreeHandlerBase) });
            FreeHandlerBase::free_free_list(handler.arrow(), &raw mut (*page_state).unfinalized_free_list);
        }
        (*this).largest_consecutive_block =
            (*page_state).largest_new_free_list_entry.max((*this).largest_consecutive_block);
        // After the page was fully finalized and freelists have been merged, verify
        // that the bitmap is consistent.
        // Add the page to the space.
        BaseSpace::add_page(BasePage::space(page), page);
    }
}

impl MutatorThreadSweeper {
    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        if should_discard_memory((*this).free_memory_handling) {
            BasePage::reset_discarded_memory(page as *mut BasePage);
        }
        rt::local!(result, InlinedFinalizationBuilderBaseResultType);
        if should_discard_memory((*this).free_memory_handling) {
            sweep_normal_page_inlined_finalization_builder::<DiscardingFreeHandler>(
                result,
                page,
                ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform),
                (*this).sticky_bits,
            );
        } else {
            sweep_normal_page_inlined_finalization_builder::<RegularFreeHandler>(
                result,
                page,
                ((**((*this).platform as *const *const PlatformVtable)).get_page_allocator)((*this).platform),
                (*this).sticky_bits,
            );
        }
        if (*result).is_empty && matches!((*this).empty_page_handling, EmptyPageHandling::Destroy) {
            NormalPage::destroy_with_page(page);
            *(*this).unused_destroyed_normal_pages = (*(*this).unused_destroyed_normal_pages).wrapping_add(1);
        } else {
            if !(*this).space.is_null() {
                BasePage::change_owner(page as *mut BasePage, (*this).space);
            }
            let target_space = NormalPageSpace::from_mut(BasePage::space(page as *const BasePage));
            BaseSpace::add_page(target_space as *mut BaseSpace, page as *mut BasePage);
            if (*result).is_empty {
                FreeList::add(
                    NormalPageSpace::free_list_mut(target_space),
                    FreeListBlock {
                        address: NormalPage::payload_start_mut(page) as *mut rt::c_void,
                        size: NormalPage::payload_size(),
                    },
                );
            } else {
                FreeList::append(NormalPageSpace::free_list_mut(target_space), &raw mut (*result).free_list);
            }
            // Verify that the bitmap is consistent with headers.
            (*this).largest_consecutive_block =
                (if (*result).is_empty { NormalPage::payload_size() } else { (*result).largest_new_free_list_entry })
                    .max((*this).largest_consecutive_block);
        }
        true
    }
}

impl ConcurrentSweepTask {
    #[inline]
    pub unsafe fn new(
        platform: *mut Platform,
        heap: *mut HeapBase,
        space_states: *mut SpaceStates,
        empty_normal_pages: *mut SweepingState,
        empty_large_pages: *mut SweepingState,
        free_memory_handling: FreeMemoryHandling,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            heap,
            page_allocator: ((**(platform as *const *const PlatformVtable)).get_page_allocator)(platform),
            space_states,
            empty_normal_pages,
            empty_large_pages,
            current_sweeping_state: std::ptr::null_mut::<SweepingState>(),
            is_completed: AtomicBool::from_d(false),
            free_memory_handling,
            sticky_bits: HeapBase::sticky_bits(heap),
        };
        this.base.vptr = rt::table!(CONCURRENT_SWEEP_TASK_VTABLE);
        this
    }

    /// Returns true if sweeping completed, or false if it yielded.
    #[inline]
    pub unsafe fn sweep_state_or_yield(this: *mut Self, delegate: *mut JobDelegate, state: *mut SweepingState) -> bool {
        (*this).current_sweeping_state = state;
        loop {
            let mut page = ThreadSafeStack::<*mut BasePage>::pop(&raw mut (*state).unswept_pages);
            if !page.to_bool() {
                break;
            }
            HeapVisitor::<Self>::traverse_base_page(
                this as *mut HeapVisitor<Self>,
                *optional::<*mut BasePage>::deref_mut(&raw mut page),
            );
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return false;
            }
        }
        (*this).current_sweeping_state = std::ptr::null_mut::<SweepingState>();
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

unsafe extern "C" fn concurrent_sweep_task_vtable_destroy(p0: *mut ConcurrentSweepTask) {
    ConcurrentSweepTask::destroy(p0)
}

unsafe extern "C" fn concurrent_sweep_task_vtable_delete(p0: *mut ConcurrentSweepTask) {
    ConcurrentSweepTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn concurrent_sweep_task_vtable_run(p0: *mut ConcurrentSweepTask, p1: *mut JobDelegate) {
    ConcurrentSweepTask::run(p0, p1)
}

unsafe extern "C" fn concurrent_sweep_task_vtable_get_max_concurrency(
    p0: *const ConcurrentSweepTask,
    p1: usize,
) -> usize {
    ConcurrentSweepTask::get_max_concurrency(p0, p1)
}

pub static CONCURRENT_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub unsafe fn destroy(this: *mut Self) {
        Self::cancel_all_sweeping_tasks(this);
        vector::<*mut SweepingOnMutatorThreadObserver, allocator<*mut SweepingOnMutatorThreadObserver>>::destroy(
            &raw mut (*this).mutator_thread_sweeping_observers,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(
            &raw mut (*this).concurrent_sweeper_handle,
        );
        SingleThreadedHandle::destroy(&raw mut (*this).incremental_sweeper_low_priority_handle);
        SingleThreadedHandle::destroy(&raw mut (*this).incremental_sweeper_handle);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).low_priority_foreground_task_runner);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
        SweepingState::destroy(&raw mut (*this).empty_large_pages);
        SweepingState::destroy(&raw mut (*this).empty_normal_pages);
        SpaceStates::destroy_2(&raw mut (*this).space_states);
    }

    #[inline]
    pub unsafe fn start(this: *mut Self, config: SweepingConfig) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new((*this).stats_collector, StatsCollectorScopeId::AtomicSweep));
        (*this).is_in_progress = true;
        (*this).config = config;
        if !(*this).foreground_task_runner.to_bool() {
            // The sweeper is already initialized when the platform may not be able to
            // return a foreground task runner. Lazily initialize the runners on first
            // sweep.
            <shared_ptr<TaskRunner>>::assign_move(
                &raw mut (*this).foreground_task_runner,
                &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner_2)(
                    (*this).platform,
                    FOREGROUND_REGULAR_PRIORITY as u8,
                ))
                .0,
            );
            <shared_ptr<TaskRunner>>::assign_move(
                &raw mut (*this).low_priority_foreground_task_runner,
                &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner_2)(
                    (*this).platform,
                    FOREGROUND_LOW_PRIORITY as u8,
                ))
                .0,
            );
            // Having a low priority runner implies having a regular runner as well.
            rt::check!(
                (*this).low_priority_foreground_task_runner.get().is_null()
                    || !(*this).foreground_task_runner.get().is_null(),
                v8_fatal,
                c"low_priority_foreground_task_runner_.get() implies foreground_task_runner_.get()"
            );
            let supports_non_nestable_tasks = |runner: *const shared_ptr<TaskRunner>| {
                (*runner).to_bool()
                    && {
                        let object = (*runner).arrow() as *const TaskRunner;
                        ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
                    }
                    && {
                        let object = (*runner).arrow() as *const TaskRunner;
                        ((**(object as *const *const TaskRunnerVtable)).non_nestable_delayed_tasks_enabled)(object)
                    }
            };
            if !supports_non_nestable_tasks(&raw const (*this).foreground_task_runner)
                || !supports_non_nestable_tasks(&raw const (*this).low_priority_foreground_task_runner)
            {
                <shared_ptr<TaskRunner>>::reset(&raw mut (*this).foreground_task_runner);
                <shared_ptr<TaskRunner>>::reset(&raw mut (*this).low_priority_foreground_task_runner);
            }
        }
        if should_discard_memory((*this).config.free_memory_handling) {
            // The discarded counter will be recomputed.
            StatsCollector::reset_discarded_memory(HeapBase::stats_collector(RawHeap::heap((*this).heap)));
        }
        PrepareForSweepVisitor::run(
            &mut PrepareForSweepVisitor::new(
                RawHeap::heap((*this).heap),
                &raw mut (*this).space_states,
                &raw mut (*this).empty_normal_pages,
                &raw mut (*this).empty_large_pages,
                config.compactable_space_handling,
            ),
            (*this).heap,
        );
        if config.sweeping_type as u8 >= HeapSweepingType::Incremental as u8 {
            Self::schedule_low_priority_incremental_sweeping(this, optional::<TimeDelta>::new());
            Self::schedule_incremental_sweeping(
                this,
                optional::<TimeDelta>::from_v_2(Self::DELAY_WHILE_LOW_PRIORITY_SWEEPING_MAKES_PROGRESS),
            );
        }
        if config.sweeping_type as u8 >= HeapSweepingType::IncrementalAndConcurrent as u8 {
            Self::schedule_concurrent_sweeping(this);
        }
    }

    #[inline]
    pub unsafe fn finish_if_running(this: *mut Self) -> bool {
        if !(*this).is_in_progress {
            return false;
        }
        // Bail out for recursive sweeping calls. This can happen when finalizers
        // allocate new memory.
        if (*this).is_sweeping_on_mutator_thread {
            return false;
        }
        {
            rt::scoped!(
                optional_2<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >,
                stats_scope = optional_2::<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >::new()
            );
            if !matches!((*this).config.sweeping_type, HeapSweepingType::Atomic) {
                optional_2::<
                    InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>,
                    OptionalMoveBaseInternalScope,
                >::emplace_0_move::<*mut StatsCollector, StatsCollectorScopeId>(
                    &raw mut stats_scope,
                    &raw const (*this).stats_collector,
                    &mut StatsCollectorScopeId::IncrementalSweep,
                );
            }
            let _inner_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                (*this).stats_collector, StatsCollectorScopeId::SweepFinish
            ));
            if (*this).concurrent_sweeper_handle.to_bool()
                && {
                    let object = (*this).concurrent_sweeper_handle.arrow();
                    ((**(object as *const *const JobHandleVtable)).is_valid)(object)
                }
                && {
                    let object = (*this).concurrent_sweeper_handle.arrow() as *const JobHandle;
                    ((**(object as *const *const JobHandleVtable)).update_priority_enabled)(object)
                }
            {
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).update_priority)(
                    object,
                    BACKGROUND_BOOSTED_PRIORITY as u8,
                );
            }
            Self::finish(this);
        }
        Self::notify_done(this);
        true
    }

    #[inline]
    pub unsafe fn is_concurrent_sweeping_done(this: *const Self) -> bool {
        !(*this).concurrent_sweeper_handle.to_bool()
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_active)(object)
            }
    }

    #[inline]
    pub unsafe fn finish_if_out_of_work(this: *mut Self) {
        if !(*this).is_in_progress || (*this).is_sweeping_on_mutator_thread {
            return;
        }
        // We only finish through this method if concurrent sweeping is enabled but
        // not running anymore. All other paths finish sweeping through incremental
        // steps.
        if !(*this).concurrent_sweeper_handle.to_bool()
            || !{
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
            || {
                let object = (*this).concurrent_sweeper_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_active)(object)
            }
        {
            return;
        }
        // At this point we know that the concurrent sweeping task has run
        // out-of-work: all pages are swept. The main thread still needs to finalize
        // swept pages.
        if any_of_sweeping_state(
            SpaceStates::begin_mut(&raw mut (*this).space_states),
            SpaceStates::end_mut(&raw mut (*this).space_states),
            |state: *const SweepingState| {
                !ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*state).swept_unfinalized_pages)
            },
        ) {
            return;
        }
        if !ThreadSafeStack::<SweptPageState>::is_empty(&raw const (*this).empty_normal_pages.swept_unfinalized_pages)
            || !ThreadSafeStack::<SweptPageState>::is_empty(
                &raw const (*this).empty_large_pages.swept_unfinalized_pages,
            )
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
                (*this).stats_collector, StatsCollectorScopeId::SweepFinishIfOutOfWork
            ));
            Self::finalize_sweep(this);
        }
        Self::notify_done(this);
    }

    #[inline]
    pub unsafe fn wait_for_concurrent_sweeping_for_testing(this: *mut Self) {
        if (*this).concurrent_sweeper_handle.to_bool() {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }
}

unsafe extern "C" fn incremental_sweep_task_vtable_destroy(p0: *mut IncrementalSweepTask) {
    IncrementalSweepTask::destroy(p0)
}

unsafe extern "C" fn incremental_sweep_task_vtable_delete(p0: *mut IncrementalSweepTask) {
    IncrementalSweepTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn incremental_sweep_task_vtable_run(p0: *mut IncrementalSweepTask) { IncrementalSweepTask::run(p0) }

pub static INCREMENTAL_SWEEP_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalSweepTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalSweepTaskVtable {
            destroy: incremental_sweep_task_vtable_destroy,
            delete: incremental_sweep_task_vtable_delete,
            run: incremental_sweep_task_vtable_run,
        },
    },));

impl SweeperImpl {
    #[inline]
    pub unsafe fn schedule_concurrent_sweeping(this: *mut Self) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
            &raw mut (*this).concurrent_sweeper_handle,
            &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(
                ((**((*this).platform as *const *const PlatformVtable)).post_job)(
                    (*this).platform,
                    BACKGROUND_REGULAR_PRIORITY as u8,
                    rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>,
                        ConcurrentSweepTask,
                    >(
                        &mut rt::scoped(make_unique::<
                            ConcurrentSweepTask,
                            unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>,
                        >(ConcurrentSweepTask::new(
                            (*this).platform,
                            RawHeap::heap((*this).heap),
                            &raw mut (*this).space_states,
                            &raw mut (*this).empty_normal_pages,
                            &raw mut (*this).empty_large_pages,
                            (*this).config.free_memory_handling,
                        )))
                        .0,
                    )),
                ),
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn cancel_all_sweeping_tasks(this: *mut Self) {
        if (*this).incremental_sweeper_handle.to_bool() {
            SingleThreadedHandle::cancel(&raw mut (*this).incremental_sweeper_handle);
        }
        if (*this).incremental_sweeper_low_priority_handle.to_bool() {
            SingleThreadedHandle::cancel(&raw mut (*this).incremental_sweeper_low_priority_handle);
        }
        if (*this).concurrent_sweeper_handle.to_bool() && {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        } {
            let object = (*this).concurrent_sweeper_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }
}

rt::forward!(SweeperImpl as ConstructWithHeap_2<HeapBase>: construct(this: *mut Self, heap: *mut HeapBase) = Self::construct);
