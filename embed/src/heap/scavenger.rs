// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h
// What libv8.so has in another form than src/heap/scavenger.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut ScavengerJobTask),
    pub delete: unsafe extern "C" fn(*mut ScavengerJobTask),
    pub run: unsafe extern "C" fn(*mut ScavengerJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ScavengerJobTask, usize) -> usize,
}

unsafe extern "C" fn scavenger_job_task_vtable_destroy(p0: *mut ScavengerJobTask) { ScavengerJobTask::destroy(p0) }

unsafe extern "C" fn scavenger_job_task_vtable_delete(p0: *mut ScavengerJobTask) {
    ScavengerJobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn scavenger_job_task_vtable_run(p0: *mut ScavengerJobTask, p1: *mut JobDelegate) {
    ScavengerJobTask::run(p0, p1)
}

unsafe extern "C" fn scavenger_job_task_vtable_get_max_concurrency(p0: *const ScavengerJobTask, p1: usize) -> usize {
    ScavengerJobTask::get_max_concurrency(p0, p1)
}

pub static SCAVENGER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<ScavengerJobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerJobTaskVtable {
        destroy: scavenger_job_task_vtable_destroy,
        delete: scavenger_job_task_vtable_delete,
        run: scavenger_job_task_vtable_run,
        get_max_concurrency: scavenger_job_task_vtable_get_max_concurrency,
    },
},));

impl ScavengerJobTask {
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        AtomicBaseTrue::<usize>::fetch_add(
            (*this).estimate_concurrency as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_RELAXED,
        );
        let scavenger = (*VectorScavenger::index_mut(
            (*this).scavengers,
            ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL,
                ThreadKind::Main,
            ));
            Self::process_items(this, delegate, scavenger);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                ThreadKind::Background,
            ));
            Self::process_items(this, delegate, scavenger);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantinedPageSweeperJobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut QuarantinedPageSweeperJobTask),
    pub delete: unsafe extern "C" fn(*mut QuarantinedPageSweeperJobTask),
    pub run: unsafe extern "C" fn(*mut QuarantinedPageSweeperJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const QuarantinedPageSweeperJobTask, usize) -> usize,
}

impl QuarantinedPageSweeper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_sweeping(this) {
            Self::finish_sweeping(this);
        }
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(&raw mut (*this).job_handle);
    }
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_destroy(p0: *mut QuarantinedPageSweeperJobTask) {
    QuarantinedPageSweeperJobTask::destroy(p0)
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_delete(p0: *mut QuarantinedPageSweeperJobTask) {
    QuarantinedPageSweeperJobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_run(
    p0: *mut QuarantinedPageSweeperJobTask,
    p1: *mut JobDelegate,
) {
    QuarantinedPageSweeperJobTask::run(p0, p1)
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_get_max_concurrency(
    p0: *const QuarantinedPageSweeperJobTask,
    p1: usize,
) -> usize {
    QuarantinedPageSweeperJobTask::get_max_concurrency(p0, p1)
}

pub static QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<QuarantinedPageSweeperJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: QuarantinedPageSweeperJobTaskVtable {
            destroy: quarantined_page_sweeper_job_task_vtable_destroy,
            delete: quarantined_page_sweeper_job_task_vtable_delete,
            run: quarantined_page_sweeper_job_task_vtable_run,
            get_max_concurrency: quarantined_page_sweeper_job_task_vtable_get_max_concurrency,
        },
    },));

impl QuarantinedPageSweeperJobTask {
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        let is_main_thread = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate)
            && Heap::is_main_thread((*this).heap);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        if UnorderedMapUsizePair::empty(&raw const (*this).pinned_object_per_page) {
            // Populate the per page map.
            for entry in rt::each(
                PinnedObjects::begin_mut(&raw mut (*this).pinned_objects).__i,
                PinnedObjects::end_mut(&raw mut (*this).pinned_objects).__i,
            ) {
                let chunk = MemoryChunk::from_address((*entry).address);
                let objects_for_page =
                    UnorderedMapUsizePair::index_copy(&raw mut (*this).pinned_object_per_page, &raw const chunk);
                VectorUsizePairUsize::emplace_back::<usize, u32, *const usize, *const u32>(
                    objects_for_page,
                    (*entry).address,
                    *SafeHeapObjectSize::value(&raw const (*entry).size),
                );
            }
            // Initialize the iterator.
            (*this).next_page_iterator = UnorderedMapUsizePair::begin_mut(&raw mut (*this).pinned_object_per_page);
        }
        // Sweep all quarantined pages.
        while !eq::<*mut MemoryChunk, VectorUsizePairUsize>(
            (*this).next_page_iterator,
            UnorderedMapUsizePair::end_mut(&raw mut (*this).pinned_object_per_page),
        ) {
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            let chunk = (*(*this).next_page_iterator.arrow()).first;
            let page = MemoryChunk::metadata_with_isolate_mut(chunk, Heap::isolate((*this).heap)) as *mut NormalPage;
            if matches!(BasePage::owner_identity(page as *const BasePage), AllocationSpace::NEW_SPACE) {
                {
                    rt::temp!(t, function_9<*mut Heap, usize, usize, bool>);
                    function_9::<*mut Heap, usize, usize, bool>::construct(
                        t.p(),
                        Some(Self::create_filler_free_space_handler),
                    );
                    Self::sweep_page(
                        this,
                        t.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator.arrow()).second,
                    );
                }
            } else {
                let _guard = rt::scoped(MutexGuard::from_mutex(MutablePage::mutex(page as *mut MutablePage)));
                // If for some reason the page is swept twice, this DCHECK will fail.
                let filler_size_on_page: usize = {
                    rt::temp!(t, function_9<*mut Heap, usize, usize, bool>);
                    function_9::<*mut Heap, usize, usize, bool>::construct(
                        t.p(),
                        Some(Self::add_to_free_list_free_space_handler),
                    );
                    Self::sweep_page(this, t.live(), chunk, page, &raw mut (*(*this).next_page_iterator.arrow()).second)
                };
                let old_space = MutablePage::owner(page as *const MutablePage) as *mut OldSpace;
                OldSpace::relink_quarantined_page_free_list(old_space, page, filler_size_on_page);
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizePair>>::post_inc(
                &raw mut (*this).next_page_iterator,
                0,
            );
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).is_done.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
        UnorderedMapUsizePair::clear(&raw mut (*this).pinned_object_per_page);
        PinnedObjects::clear(&raw mut (*this).pinned_objects);
    }
}

impl QuarantinedPageSweeper {
    pub unsafe fn start_sweeping(this: *mut Self, pinned_objects: *const PinnedObjects) {
        rt::scoped!(unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>, job = make_unique_job_task((*this).heap, pinned_objects));
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>,
                    QuarantinedPageSweeperJobTask,
                >(&raw mut job),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_493_VALUE.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn finish_sweeping(this: *mut Self) {
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_job_handle(
            &raw mut (*this).job_handle,
            std::ptr::null_mut::<JobHandle>(),
        );
    }
}

pub unsafe fn number_of_scavenge_tasks(heap: *mut Heap) -> i32 {
    // The maximum number of scavenger tasks including the main thread. The actual
    // number of tasks is determined at runtime.
    if !V8_FLAGS.parallel_scavenge.to_bool() {
        return 1;
    }
    let num_scavenge_tasks =
        SemiSpaceNewSpace::total_capacity(SemiSpaceNewSpace::from(Heap::new_space(heap))) as i32 / MB + 1;
    if NUM_CORES_GUARD.begin() {
        let object = V8::get_current_platform();
        *NUM_CORES.p() =
            ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    let mut tasks = num_scavenge_tasks.min(MAX_SCAVENGER_TASKS).min(*NUM_CORES.p()).max(1);
    if !Heap::can_promote_young_and_expand_old_generation(heap, tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

impl ScavengerCollector {
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn collect_garbage(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        rt::object!(collect_full_heap_dump_if_crash = ScopedFullHeapCrashKey::construct());
        let new_space = SemiSpaceNewSpace::from(Heap::new_space((*this).heap));
        SemiSpaceNewSpace::garbage_collection_prologue(new_space);
        SemiSpaceNewSpace::swap_semi_spaces(new_space);
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        NewLargeObjectSpace::flip(Heap::new_lo_space((*this).heap));
        rt::object!(empty_chunks = Worklist::<*mut MutablePage, 64>::construct());
        rt::object!(copied_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(promoted_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(ephemeron_table_list = Worklist::<Tagged<EphemeronHashTable>, 128>::construct());
        rt::object!(js_weak_refs_list = Worklist::<Tagged<JSWeakRef>, 64>::construct());
        rt::object!(weak_cells_list = Worklist::<Tagged<WeakCell>, 64>::construct());
        rt::scoped!(PinnedObjects, pinned_objects = PinnedObjects::new());
        let stack_scan_mode = Heap::conservative_stack_scanning_mode_for_minor_gc((*this).heap);
        let is_using_conservative_stack_scanning =
            !matches!(stack_scan_mode, StackScanMode::None) && Heap::is_gc_with_stack((*this).heap);
        let is_using_precise_pinning = Heap::should_use_precise_pinning_for_minor_gc((*this).heap);
        let should_handle_weak_objects_weakly = V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_bool()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        let num_scavenge_tasks = number_of_scavenge_tasks((*this).heap);
        let is_logging = Isolate::log_object_relocation(isolate);
        let promote_all_young_objects = should_promote_all_young_objects((*this).heap);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::object!(
            main_thread_scavenger = Scavenger::construct(
                (*this).heap,
                is_logging,
                empty_chunks,
                copied_list,
                promoted_list,
                ephemeron_table_list,
                js_weak_refs_list,
                weak_cells_list,
                should_handle_weak_objects_weakly,
                promote_all_young_objects
            )
        );
        // Create scavengers for the parallel job (background threads + joining
        // thread).
        rt::scoped!(VectorScavenger, scavengers = VectorScavenger::new());
        VectorScavenger::reserve(&raw mut scavengers, num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            VectorScavenger::emplace_back_10::<*mut unique_ptr<Scavenger, default_delete<Scavenger>>>(
                &raw mut scavengers,
                &mut rt::scoped(make_unique_scavenger(
                    (*this).heap,
                    is_logging,
                    empty_chunks,
                    copied_list,
                    promoted_list,
                    ephemeron_table_list,
                    js_weak_refs_list,
                    weak_cells_list,
                    should_handle_weak_objects_weakly,
                    promote_all_young_objects,
                ))
                .0,
            );
        }
        {
            // Identify weak unmodified handles. Requires an unmodified graph.
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                ThreadKind::Main,
            ));
            TracedHandles::compute_weakness_for_young_objects(Isolate::traced_handles(isolate));
        }
        rt::scoped!(VectorParallelWorkItem, old_to_new_chunks = VectorParallelWorkItem::new());
        {
            // We must collect old-to-new pages before starting Scavenge because
            // pages could be removed from the old generation for allocation which
            // hides them from the iteration.
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                ThreadKind::Main,
            ));
            OldGenerationMemoryChunkIterator::for_all((*this).heap, {
                let old_to_new_chunks = &raw mut old_to_new_chunks;
                move |chunk: *mut MutablePage| {
                    if !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(chunk).is_null()
                        || !MutablePage::typed_slot_set::<{ RememberedSetType::OLD_TO_NEW as u32 }>(chunk).is_null()
                        || !MutablePage::slot_set::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>(chunk)
                            .is_null()
                    {
                        VectorParallelWorkItem::emplace_back::<
                            ParallelWorkItem,
                            *mut MutablePage,
                            ParallelWorkItem,
                            *mut *mut MutablePage,
                        >(old_to_new_chunks, ParallelWorkItem::new(), chunk);
                    }
                }
            });
        }
        // Pinning objects must be the first step and must happen before
        // scavenging any objects. If we scavenge some object X
        // and move it before all stack-reachable objects are pinned, and we
        // later find that we need to pin X, it will be too late to undo the
        // moving.

        if is_using_conservative_stack_scanning {
            pin_objects_conservative((*this).heap, main_thread_scavenger, &raw mut pinned_objects, stack_scan_mode);
        }
        if is_using_precise_pinning {
            pin_objects_precise((*this).heap, main_thread_scavenger, &raw mut pinned_objects);
        }
        {
            // Start the parallel scavenger job before iterating roots. This allows
            // background threads to start processing old_to_new pages while the main
            // thread iterates roots in parallel.
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                ThreadKind::Main,
            ));
            let mut estimate_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
            rt::scoped!(unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>, job = make_unique_scavenger_job_task((*this).heap, &raw mut scavengers, &raw mut old_to_new_chunks, copied_list, promoted_list, &raw mut estimate_concurrency));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = Platform::post_job(V8::get_current_platform(), TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>, ScavengerJobTask>(&raw mut job), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() })));
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::SCAVENGER_SCAVENGE_ROOTS,
                    ThreadKind::Main,
                ));
                rt::object!(root_scavenge_visitor = RootScavengeVisitor::construct(main_thread_scavenger));
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let mut options = EnumSet::<SkipRoot, i32> { bits: 783, _of: std::marker::PhantomData };
                if is_using_precise_pinning {
                    <EnumSet<SkipRoot>>::add_2(
                        &raw mut options,
                        EnumSet::<SkipRoot, i32> { bits: 48, _of: std::marker::PhantomData },
                    );
                }
                Heap::iterate_roots(
                    (*this).heap,
                    root_scavenge_visitor as *mut RootVisitor,
                    options,
                    IterateRootsMode::MainIsolate,
                );
                GlobalHandles::iterate_young_strong_and_dependent_roots(
                    Isolate::global_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
                TracedHandles::iterate_young_roots(
                    Isolate::traced_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
            }
            // The destructor of RootScavengeVisitor calls publish(), which publishes
            // the main thread scavenger's local copied and promoted lists to the global
            // worklists, making them available for processing by any worker thread.
            // main_thread_scavenger is not used from this point forward anymore.

            // Notify the job system that more work is available now that root scanning
            // is finished.
            let object = job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            let object_2 = job_handle.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).join)(object_2);
            let estimated_concurrency = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const estimate_concurrency.base.base,
                MEMORY_ORDER_RELAXED,
            );
            GCTracer::sample_concurrency_esimate(
                Heap::tracer((*this).heap),
                if estimated_concurrency == 0 { 1 } else { estimated_concurrency },
            );
        }
        {
            // Scavenge weak global handles.
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                ThreadKind::Main,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            GlobalHandles::process_weak_young_objects(
                Isolate::global_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(is_unscavenged_heap_object_slot_plain),
            );
            TracedHandles::process_weak_young_objects(
                Isolate::traced_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(is_unscavenged_heap_object_slot_plain),
            );
        }
        let surviving_new_large_objects_size: usize = {
            // Finalize parallel scavenging.
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_FINALIZE,
                ThreadKind::Main,
            ));
            rt::scoped!(vector<UnorderedMapMap, allocator<UnorderedMapMap>>, surviving_new_large_objects = vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::new());
            Scavenger::finalize(main_thread_scavenger, &raw mut surviving_new_large_objects);
            for scavenger in rt::each(
                VectorScavenger::begin_mut(&raw mut scavengers).__i,
                VectorScavenger::end_mut(&raw mut scavengers).__i,
            ) {
                Scavenger::finalize((*scavenger).arrow(), &raw mut surviving_new_large_objects);
            }
            VectorScavenger::clear_3(&raw mut scavengers);
            // Sweep the external pointer table.
            ExternalPointerTable::sweep(
                Isolate::external_pointer_table(isolate),
                Heap::young_external_pointer_space((*this).heap),
                Isolate::counters(isolate),
            );
            handle_surviving_new_large_objects((*this).heap, &raw const surviving_new_large_objects)
        };
        ScavengerEphemeronProcessor::process((*this).heap, ephemeron_table_list);
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::process((*this).heap, js_weak_refs_list, weak_cells_list);
        }
        {
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                ThreadKind::Main,
            ));
            restore_pinned_objects(new_space, &raw const pinned_objects);
            quarantine_pinned_pages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        MainAllocator::free_linear_allocation_area(HeapAllocator::new_space_allocator(Heap::allocator((*this).heap)));
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        {
            rt::temp!(t, function_3<*mut TaggedHeapObject>);
            NewLargeObjectSpace::free_dead_objects(Heap::new_lo_space((*this).heap), {
                <function_3<*mut TaggedHeapObject>>::construct_2::<ScavengerCollectorCollectGarbageClosure>(
                    t.p(),
                    ScavengerCollectorCollectGarbageClosure { _empty: 0 },
                );
                t.live()
            });
        }
        SemiSpaceNewSpace::garbage_collection_epilogue(new_space);
        // Start sweeping quarantined pages.
        if !PinnedObjects::empty(&raw const pinned_objects) {
            QuarantinedPageSweeper::start_sweeping((*this).quarantined_page_sweeper.arrow(), &raw const pinned_objects);
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            GCTracer::notify_young_sweeping_completed(Heap::tracer((*this).heap));
        }
        {
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_FREE_REMEMBERED_SET,
                ThreadKind::Main,
            ));
            rt::scoped!(
                WorklistLocal<*mut MutablePage, 64>,
                empty_chunks_local = WorklistLocal::<*mut MutablePage, 64>::new(empty_chunks)
            );
            let mut chunk = std::ptr::null_mut::<MutablePage>();
            while WorklistLocal::<*mut MutablePage, 64>::pop(&raw mut empty_chunks_local, &raw mut chunk) {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::check_possibly_empty_buckets(chunk);
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::check_possibly_empty_buckets(
                    chunk,
                );
            }
        }
        sweep_array_buffer_extensions((*this).heap);
        GlobalHandles::update_list_of_young_nodes(Isolate::global_handles(isolate));
        TracedHandles::update_list_of_young_nodes(Isolate::traced_handles(isolate));
        // Update how much has survived scavenge.
        Heap::increment_young_survivors_counter((*this).heap, Heap::survived_young_object_size((*this).heap));
        // Large objects are not considered as they are not copied by the scavenger.
        Heap::update_high_young_generation_survival_rate(
            (*this).heap,
            Heap::survived_young_object_size((*this).heap).wrapping_sub(surviving_new_large_objects_size),
        );
        {
            let _gc_tracer_scope_9 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::SCAVENGER_RESIZE_NEW_SPACE,
                ThreadKind::Main,
            ));
            Heap::resize_new_space((*this).heap);
        }
    }
}

impl Scavenger {
    /// Processes remaining work (=objects) after single objects have been
    /// manually scavenged using scavenge_object or check_and_scavenge_object.
    pub unsafe fn process(this: *mut Self, delegate: *mut JobDelegate) {
        let mut copied_object_visitor = ScavengerCopiedObjectVisitor::new(this);
        let mut promoted_object_visitor = ScavengerPromotedObjectVisitor::new(this);
        let mut done = false;
        let mut objects: usize = 0;
        loop {
            done = true;
            let mut entry = ScavengedObjectListEntry::new();
            while !Self::should_eagerly_process_promoted_list(this)
                && WorklistLocal::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
                    &raw mut (*this).local_copied_list,
                    &raw mut entry,
                )
            {
                HeapVisitor::<ScavengerCopiedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
                    &raw mut copied_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::INTERRUPT_THRESHOLD as usize
                    == 0
                {
                    if !WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty(
                        &raw const (*this).local_copied_list,
                    ) {
                        ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
                    }
                }
            }
            while WorklistLocal::<ScavengedObjectListEntry, 256>::pop_scavenged_object_list_entry(
                &raw mut (*this).local_promoted_list,
                &raw mut entry,
            ) {
                HeapVisitor::<ScavengerPromotedObjectVisitor>::visit_map_with_object_size_safe_heap_object_size(
                    &raw mut promoted_object_visitor.base.base.base.base,
                    entry.map,
                    entry.heap_object,
                    entry.size,
                );
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::INTERRUPT_THRESHOLD as usize
                    == 0
                {
                    if !WorklistLocal::<ScavengedObjectListEntry, 256>::is_global_empty(
                        &raw const (*this).local_promoted_list,
                    ) {
                        ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
                    }
                }
            }
            if done {
                break;
            }
        }
    }
}
