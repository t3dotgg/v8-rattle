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

unsafe extern "C" fn scavenger_job_task_vtable_destroy(p0: *mut ScavengerJobTask) { (*p0).destroy() }

unsafe extern "C" fn scavenger_job_task_vtable_delete(p0: *mut ScavengerJobTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn scavenger_job_task_vtable_run(p0: *mut ScavengerJobTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn scavenger_job_task_vtable_get_max_concurrency(p0: *const ScavengerJobTask, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static SCAVENGER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<ScavengerJobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScavengerJobTaskVtable {
        destroy: scavenger_job_task_vtable_destroy,
        delete: scavenger_job_task_vtable_delete,
        run: scavenger_job_task_vtable_run,
        get_max_concurrency: scavenger_job_task_vtable_get_max_concurrency,
    },
},));

impl ScavengerJobTask {
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        self.estimate_concurrency.fetch_add(1, MEMORY_ORDER_RELAXED);
        let scavenger = self
            .scavengers
            .index_mut(((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as usize)
            .get();
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            AtomicBaseFalse::<MainThreadState, __cxx_atomic_base_impl<MainThreadState>>::store(
                &self.main_thread_state,
                MainThreadState::Joined,
                MEMORY_ORDER_RELAXED,
            );
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL,
                ThreadKind::Main,
            ));
            self.process_items(delegate, scavenger);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                ThreadKind::Background,
            ));
            self.process_items(delegate, scavenger);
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

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_destroy(p0: *mut QuarantinedPageSweeperJobTask) {
    (*p0).destroy()
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_delete(p0: *mut QuarantinedPageSweeperJobTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_run(
    p0: *mut QuarantinedPageSweeperJobTask,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn quarantined_page_sweeper_job_task_vtable_get_max_concurrency(
    p0: *const QuarantinedPageSweeperJobTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static QUARANTINED_PAGE_SWEEPER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<QuarantinedPageSweeperJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: QuarantinedPageSweeperJobTaskVtable {
            destroy: quarantined_page_sweeper_job_task_vtable_destroy,
            delete: quarantined_page_sweeper_job_task_vtable_delete,
            run: quarantined_page_sweeper_job_task_vtable_run,
            get_max_concurrency: quarantined_page_sweeper_job_task_vtable_get_max_concurrency,
        },
    },));

impl QuarantinedPageSweeperJobTask {
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        let is_main_thread = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw())
            && self.heap.is_main_thread();
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { ThreadKind::Main } else { ThreadKind::Background },
        ));
        if self.pinned_object_per_page.empty() {
            // Populate the per page map.
            for entry in rt::each(self.pinned_objects.begin_mut().__i, self.pinned_objects.end_mut().__i) {
                let chunk = MemoryChunk::from_address(entry.address);
                let objects_for_page = self.pinned_object_per_page.index_copy(chunk.p());
                objects_for_page
                    .emplace_back_with_2_args::<Ptr<usize>, Ptr<u32>, _, _>(entry.address, *entry.size.value());
            }
            // Initialize the iterator.
            self.m().next_page_iterator = self.pinned_object_per_page.begin_mut();
        }
        // Sweep all quarantined pages.
        while !eq(self.next_page_iterator, self.pinned_object_per_page.end_mut()) {
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return;
            }
            let chunk = self.next_page_iterator.first;
            let page = chunk.metadata_with_isolate_mut(self.heap.isolate()).cast::<NormalPage>();
            if matches!(page.owner_identity(), AllocationSpace::NEW_SPACE) {
                rt::object!(
                    t = function_9::<*mut Heap, usize, usize, bool>::construct(Some(
                        Self::create_filler_free_space_handler_plain
                    ))
                );
                self.sweep_page(t, chunk, page, self.next_page_iterator.second.p());
            } else {
                let _guard = rt::scoped(MutexGuard::from_mutex(page.mutex()));
                // If for some reason the page is swept twice, this DCHECK will fail.
                let filler_size_on_page: usize = {
                    rt::object!(
                        t = function_9::<*mut Heap, usize, usize, bool>::construct(Some(
                            Self::add_to_free_list_free_space_handler_plain
                        ))
                    );
                    self.sweep_page(t, chunk, page, self.next_page_iterator.second.p())
                };
                let old_space = page.owner().cast::<OldSpace>();
                old_space.relink_quarantined_page_free_list(page, filler_size_on_page);
            }
            self.next_page_iterator.post_inc(0);
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_done, true, MEMORY_ORDER_RELAXED);
        self.pinned_object_per_page.clear();
        self.pinned_objects.clear();
    }
}

impl QuarantinedPageSweeper {
    pub unsafe fn finish_sweeping(&self) {
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        self.job_handle.reset::<(), (), (), ()>(Ptr::null());
    }
}

/// `expected_size` is the size of the objects that are likely to be copied.
pub unsafe fn number_of_scavenge_tasks(heap: Ptr<Heap>, expected_size: usize, task_balance: f64) -> i32 {
    // From here on, more than 8 tasks have made the pauses shorter.
    if !V8_FLAGS.parallel_scavenge.to_value() {
        return 1;
    }
    let num_scavenge_tasks = SemiSpaceNewSpace::from(heap.new_space()).total_capacity() as i32 / MB + 1;
    let max_tasks: i32 = if task_balance < MIN_TASK_BALANCE {
        MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES
    } else {
        rt::clamp(
            (expected_size / MIN_SIZE_PER_TASK) as i32,
            MAX_SCAVENGER_TASKS_FOR_SMALL_SCAVENGES,
            MAX_SCAVENGER_TASKS,
        )
    };
    if NUM_CORES_GUARD.begin() {
        let object = V8::get_current_platform();
        *NUM_CORES.p().m() =
            ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    let mut tasks = num_scavenge_tasks.min(max_tasks).min(*NUM_CORES.p()).max(1);
    if !heap.can_promote_young_and_expand_old_generation(tasks.wrapping_mul(NormalPage::PAGE_SIZE) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

impl ScavengerCollector {
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn collect_garbage(&self) {
        let isolate = self.heap.isolate();
        rt::object!(collect_full_heap_dump_if_crash = ScopedFullHeapCrashKey::construct());
        let new_space = SemiSpaceNewSpace::from(self.heap.new_space());
        new_space.garbage_collection_prologue();
        new_space.swap_semi_spaces();
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        self.heap.new_lo_space().flip();
        rt::object!(empty_chunks = Worklist::<Ptr<MutablePage>, 64>::construct());
        rt::object!(copied_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(promoted_list = Worklist::<ScavengedObjectListEntry, 256>::construct());
        rt::object!(ephemeron_table_list = Worklist::<Tagged<EphemeronHashTable>, 128>::construct());
        rt::object!(js_weak_refs_list = Worklist::<Tagged<JSWeakRef>, 64>::construct());
        rt::object!(weak_cells_list = Worklist::<Tagged<WeakCell>, 64>::construct());
        rt::scoped!(PinnedObjects, pinned_objects = PinnedObjects::new());
        let stack_scan_mode = self.heap.conservative_stack_scanning_mode_for_minor_gc();
        let is_using_conservative_stack_scanning =
            !matches!(stack_scan_mode, StackScanMode::None) && self.heap.is_gc_with_stack();
        let is_using_precise_pinning = self.heap.should_use_precise_pinning_for_minor_gc();
        let should_handle_weak_objects_weakly = V8_FLAGS.handle_weak_ref_weakly_in_minor_gc.to_value()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        // What survived the last scavenge is a good estimate for this one.
        let num_scavenge_tasks = number_of_scavenge_tasks(self.heap, self.last_survived_size, self.task_balance);
        let is_logging = isolate.log_object_relocation();
        let promote_all_young_objects = should_promote_all_young_objects(self.heap);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::object!(
            main_thread_scavenger = Scavenger::construct(
                self.heap,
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
        scavengers.reserve(num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            scavengers.emplace_back_with_arg::<unique_ptr<Scavenger, default_delete<Scavenger>>, Ptr<unique_ptr<Scavenger, default_delete<Scavenger>>>>(Ptr::to(&mut rt::scoped(make_unique_scavenger(self.heap, is_logging, empty_chunks, copied_list, promoted_list, ephemeron_table_list, js_weak_refs_list, weak_cells_list, should_handle_weak_objects_weakly, promote_all_young_objects)).0));
        }
        {
            // Identify weak unmodified handles. Requires an unmodified graph.
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                ThreadKind::Main,
            ));
            isolate.traced_handles().compute_weakness_for_young_objects();
        }
        rt::scoped!(VectorParallelWorkItem, old_to_new_chunks = VectorParallelWorkItem::new());
        {
            // We must collect old-to-new pages before starting Scavenge because
            // promoted objects may add further pages.
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                ThreadKind::Main,
            ));
            rt::object!(
                vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
                pages = self.heap.get_old_to_new_pages()
            );
            old_to_new_chunks.reserve(pages.size());
            for page in rt::values(pages.begin().__i, pages.end().__i) {
                old_to_new_chunks.emplace_back_with_2_args::<ParallelWorkItem, Ptr<Ptr<MutablePage>>, _, _>(
                    ParallelWorkItem::new(),
                    page,
                );
            }
        }
        // Pinning objects must be the first step and must happen before
        // scavenging any objects. If we scavenge some object X
        // and move it before all stack-reachable objects are pinned, and we
        // later find that we need to pin X, it will be too late to undo the
        // moving.

        if is_using_conservative_stack_scanning {
            pin_objects_conservative(self.heap, main_thread_scavenger, pinned_objects.p(), stack_scan_mode);
        }
        if is_using_precise_pinning {
            pin_objects_precise(self.heap, main_thread_scavenger, pinned_objects.p());
        }
        {
            // Start the parallel scavenger job before iterating roots. This allows
            // background threads to start processing old_to_new pages while the main
            // thread iterates roots in parallel.
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                ThreadKind::Main,
            ));
            let mut estimate_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(0);
            rt::scoped!(unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>, job = make_unique_with_args_scavenger_job_task(self.heap, scavengers.p(), old_to_new_chunks.p(), copied_list, promoted_list, estimate_concurrency.p()));
            let job_task = job.get();
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().post_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() })));
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::SCAVENGER_SCAVENGE_ROOTS,
                    ThreadKind::Main,
                ));
                rt::object!(root_scavenge_visitor = RootScavengeVisitor::construct(main_thread_scavenger));
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let options = EnumSet::<SkipRoot, i32> { bits: 783, _of: PhantomData };
                if is_using_precise_pinning {
                    options.add_2(EnumSet::<SkipRoot, i32> { bits: 48, _of: PhantomData });
                }
                self.heap.iterate_roots(root_scavenge_visitor.cast(), options, IterateRootsMode::MainIsolate);
                isolate.global_handles().iterate_young_strong_and_dependent_roots(root_scavenge_visitor.cast());
                isolate.traced_handles().iterate_young_roots(root_scavenge_visitor.cast());
            }
            // The destructor of RootScavengeVisitor calls publish(), which publishes
            // the main thread scavenger's local copied and promoted lists to the global
            // worklists, making them available for processing by any worker thread.
            // main_thread_scavenger is not used from this point forward anymore.

            // Notify the job system that more work is available now that root scanning
            // is finished.
            let object = job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            job_task.main_thread_joins();
            let object_2 = job_handle.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).join)(object_2.raw());
            let estimated_concurrency = estimate_concurrency.load(MEMORY_ORDER_RELAXED);
            self.heap.tracer().sample_concurrency_esimate(if estimated_concurrency == 0 {
                1
            } else {
                estimated_concurrency
            });
        }
        {
            // Scavenge weak global handles.
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                ThreadKind::Main,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            isolate
                .global_handles()
                .process_weak_young_objects(visitor.p().cast(), Some(is_unscavenged_heap_object_slot_plain));
            isolate
                .traced_handles()
                .process_weak_young_objects(visitor.p().cast(), Some(is_unscavenged_heap_object_slot_plain));
        }
        let surviving_new_large_objects_size: usize = {
            // Finalize parallel scavenging.
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_FINALIZE,
                ThreadKind::Main,
            ));
            let balance = task_balance(scavengers.p());
            if balance.to_bool() {
                self.m().task_balance = (self.task_balance + *balance.deref()) / 2.0;
            }
            rt::scoped!(vector<UnorderedMapMap, allocator<UnorderedMapMap>>, surviving_new_large_objects = vector::<UnorderedMapMap, allocator<UnorderedMapMap>>::new());
            main_thread_scavenger.finalize(surviving_new_large_objects.p());
            for scavenger in rt::each(scavengers.begin_mut().__i, scavengers.end_mut().__i) {
                scavenger.finalize(surviving_new_large_objects.p());
            }
            scavengers.clear_2();
            // Sweep the external pointer table.
            isolate.external_pointer_table().sweep(self.heap.young_external_pointer_space(), isolate.counters());
            handle_surviving_new_large_objects(self.heap, surviving_new_large_objects.p())
        };
        ScavengerEphemeronProcessor::process(self.heap, ephemeron_table_list);
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::process(self.heap, js_weak_refs_list, weak_cells_list);
        }
        {
            let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                ThreadKind::Main,
            ));
            restore_pinned_objects(new_space, pinned_objects.p());
            quarantine_pinned_pages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        self.heap.allocator().new_space_allocator().free_linear_allocation_area();
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        self.heap.new_lo_space().free_dead_objects(Ptr::to(
            &mut rt::scoped::<function_2<*mut TaggedHeapObject>>(rt::function!(|_: *mut TaggedHeapObject| -> bool {
                true
            }))
            .0,
        ));
        new_space.garbage_collection_epilogue();
        // Start sweeping quarantined pages.
        if !pinned_objects.empty() {
            self.quarantined_page_sweeper.start_sweeping(pinned_objects.p());
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            self.heap.tracer().notify_young_sweeping_completed();
        }
        {
            let _gc_tracer_scope_8 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::SCAVENGER_FREE_REMEMBERED_SET,
                ThreadKind::Main,
            ));
            rt::scoped!(WorklistLocal<Ptr<MutablePage>, 64>, empty_chunks_local = WorklistLocal::new(empty_chunks));
            let mut chunk = Ptr::<MutablePage>::null();
            while empty_chunks_local.pop(chunk.p()) {
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::check_possibly_empty_buckets(chunk);
                RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::check_possibly_empty_buckets(
                    chunk,
                );
            }
        }
        sweep_array_buffer_extensions(self.heap);
        isolate.global_handles().update_list_of_young_nodes();
        isolate.traced_handles().update_list_of_young_nodes();
        // Update how much has survived scavenge.
        self.heap.increment_young_survivors_counter(self.heap.survived_young_object_size());
        // Large objects are not considered as they are not copied by the scavenger.
        self.m().last_survived_size =
            self.heap.survived_young_object_size().wrapping_sub(surviving_new_large_objects_size);
        self.heap.update_high_young_generation_survival_rate(self.last_survived_size);
        let _gc_tracer_scope_9 = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::SCAVENGER_RESIZE_NEW_SPACE,
            ThreadKind::Main,
        ));
        self.heap.resize_new_space();
    }
}

impl Scavenger {
    /// Wakes more tasks if not all of them are here.
    #[inline(never)]
    pub unsafe fn call_others(&self) {
        if !self.tasks.all_entered() {
            ((*self.delegate.cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(self.delegate.raw());
        }
    }
}

impl Scavenger {
    /// Makes sure that there is global work for idle tasks if possible.
    pub unsafe fn share_work(&self) {
        self.m().max_nesting = Self::MAX_NESTING;
        if !self.tasks.anyone_needs_work() {
            return;
        }
        if self.local_copied_list.is_global_empty()
            && self.local_promoted_list.is_global_empty()
            && !self.local_copied_list.share_oldest()
            && !self.local_promoted_list.share_oldest()
        {
            // Until the next call, all objects go to the lists.
            self.m().max_nesting = 0;
            return;
        }
        if !self.tasks.all_entered() {
            ((*self.delegate.cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(self.delegate.raw());
        }
    }
}
