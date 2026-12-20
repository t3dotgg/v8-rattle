// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-compact-inl.h, src/heap/mark-compact.cc, src/heap/mark-compact.h
// What libv8.so has in another form than src/heap/mark_compact.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

pub unsafe fn number_of_available_cores() -> i32 {
    if NUM_CORES_GUARD.begin() {
        let object = V8::get_current_platform();
        *NUM_CORES.p() =
            ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    // This number of cores should be greater than zero and never change.
    *NUM_CORES.p()
}

impl MarkCompactCollector {
    /// Runs the linear-time ephemeron processing algorithm. It builds the
    /// key_to_values map for ephemeron pairs and uses it when draining the cppgc
    /// and V8 marking worklists. This phase doesn't support parallel marking.
    pub unsafe fn mark_transitive_closure_linear(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
            ThreadKind::Main,
        ));
        // This phase doesn't support parallel marking.
        // Update visitor to directly add new ephemerons to key_to_values.
        MarkingVisitorBase::<MainMarkingVisitor>::set_key_to_values(
            (*this).marking_visitor.arrow() as *mut MarkingVisitorBase<MainMarkingVisitor>,
            &raw mut (*this).key_to_values,
        );
        let mut ephemeron = Ephemeron::new();
        while WorklistLocal::<Ephemeron, 64>::pop(
            &raw mut (*Self::local_weak_objects(this)).next_ephemerons_local,
            &raw mut ephemeron,
        ) {
            if matches!(
                Self::apply_ephemeron_semantics(this, ephemeron.key, ephemeron.value),
                EphemeronResult::Unresolved
            ) {
                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_2::<
                    TaggedHeapObject,
                    RawHashSetIteratorHeapObject,
                    SmallVector<TaggedHeapObject, 1>,
                    pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                    FlatHashMapPolicyBase,
                    FlatHashMapPolicyBase,
                >(&raw mut (*this).key_to_values.base, &raw const ephemeron.key)
                .first;
                <SmallVector<TaggedHeapObject, 1>>::push_back(
                    &raw mut (*RawHashSetIteratorHeapObject::arrow(&raw const it)).second,
                    ephemeron.value,
                );
            }
        }
        Self::reach_transitive_closure_with_embedder_process_remembered_ephemerons(this);
        // Check post-conditions after reaching the final transitive closure.
        check!(
            WorklistLocal::<Ephemeron, 64>::is_local_and_global_empty(
                &raw const (*Self::local_weak_objects(this)).current_ephemerons_local
            ),
            c"local_weak_objects()->current_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(
            WorklistLocal::<Ephemeron, 64>::is_local_and_global_empty(
                &raw const (*Self::local_weak_objects(this)).next_ephemerons_local
            ),
            c"local_weak_objects()->next_ephemerons_local.IsLocalAndGlobalEmpty()"
        );
        check!(
            MarkingWorklistsLocal::is_empty((*this).local_marking_worklists.arrow()),
            c"local_marking_worklists_->IsEmpty()"
        );
        // Flush local ephemerons for main task to global pool.
        WorklistLocal::<Tagged<EphemeronHashTable>, 64>::publish(
            &raw mut (*Self::local_weak_objects(this)).ephemeron_hash_tables_local,
        );
    }
}

impl ParallelClearingJob {
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let item: *mut ParallelItem;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex));
            if vector::<*mut ParallelItem, allocator<*mut ParallelItem>>::empty(&raw const (*this).ready_items) {
                return;
            }
            item = *vector::<*mut ParallelItem, allocator<*mut ParallelItem>>::back_mut(&raw mut (*this).ready_items);
            check!(!ParallelItem::is_done(item), c"!item->is_done()");
            vector::<*mut ParallelItem, allocator<*mut ParallelItem>>::pop_back(&raw mut (*this).ready_items);
            let range = ParallelItem::predecessors(item);
            for dependency in rt::values(ParallelItemList::begin(range), ParallelItemList::end(range)) {
                check!(ParallelItem::is_done(dependency), c"dependency->is_done()");
            }
        }
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        ParallelItem::run(item, delegate);
        let mut added_to_ready = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).ready_items_mutex));
            ParallelItem::set_done(item);
            let range = ParallelItem::successors(item);
            for dependent_item in rt::values(ParallelItemList::begin(range), ParallelItemList::end(range)) {
                if ParallelItem::all_predecessor_finished(dependent_item) {
                    vector::<*mut ParallelItem, allocator<*mut ParallelItem>>::push_back_copy(
                        &raw mut (*this).ready_items,
                        dependent_item,
                    );
                    added_to_ready = true;
                }
            }
        }
        if added_to_ready {
            ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelClearingJobVtable {
    pub destroy: unsafe extern "C" fn(*mut ParallelClearingJob),
    pub delete: unsafe extern "C" fn(*mut ParallelClearingJob),
    pub run: unsafe extern "C" fn(*mut ParallelClearingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ParallelClearingJob, usize) -> usize,
}

unsafe extern "C" fn parallel_clearing_job_vtable_destroy(p0: *mut ParallelClearingJob) {
    ParallelClearingJob::destroy(p0)
}

unsafe extern "C" fn parallel_clearing_job_vtable_delete(p0: *mut ParallelClearingJob) {
    ParallelClearingJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn parallel_clearing_job_vtable_run(p0: *mut ParallelClearingJob, p1: *mut JobDelegate) {
    ParallelClearingJob::run(p0, p1)
}

unsafe extern "C" fn parallel_clearing_job_vtable_get_max_concurrency(
    p0: *const ParallelClearingJob,
    p1: usize,
) -> usize {
    ParallelClearingJob::get_max_concurrency(p0, p1)
}

pub static PARALLEL_CLEARING_JOB_VTABLE: rt::Const<(rt::VTable<ParallelClearingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParallelClearingJobVtable {
            destroy: parallel_clearing_job_vtable_destroy,
            delete: parallel_clearing_job_vtable_delete,
            run: parallel_clearing_job_vtable_run,
            get_max_concurrency: parallel_clearing_job_vtable_get_max_concurrency,
        },
    },));

impl MarkCompactCollector {
    /// Clear non-live references in weak cells, transition and descriptor arrays,
    /// and deoptimize dependent code of non-live maps.
    pub unsafe fn clear_non_live_references(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_CLEAR,
            ThreadKind::Main,
        ));
        rt::scoped!(unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>, parallel_clearing_job = make_unique_parallel_clearing_job(this));
        let isolate = Heap::isolate((*this).heap);
        let mut string_table_removed_count = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context =
            TaggedObject::from_tagged_impl(Isolate::topmost_script_having_context(isolate).base.base);
        if maybe_caller_context.base.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                (*this).heap,
                (*this).marking_state,
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(maybe_caller_context),
            )
        {
            Isolate::clear_topmost_script_having_context(isolate);
        }
        // Clear the enqueue_microtask cache if the NativeContext is not alive.
        let cached_context = Isolate::current_microtask_native_context(isolate);
        if cached_context.base.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                (*this).heap,
                (*this).marking_state,
                cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(cached_context),
            )
        {
            Isolate::set_current_microtask_native_context(isolate, TaggedObject::from_tagged_impl(Smi::zero().base));
            IsolateData::set_current_microtask_queue(
                Isolate::isolate_data_mut(isolate),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
        }
        if Isolate::owns_string_tables(isolate) {
            let string_table = Isolate::string_table(isolate);
            StringTable::drop_old_data(string_table);
            // Splitting the string table into chunks for parallel processing. Never
            // choose more than kMaxStringTableChunks and each chunk should have at
            // least kMinStringTableChunkSize entries.
            let max_string_table_chunks: i32 = 8;
            let min_string_table_chunk_size: i32 = 1024;
            let capacity = StringTable::capacity(string_table);
            let target_chunk_count =
                capacity.wrapping_add(min_string_table_chunk_size).wrapping_sub(1) / min_string_table_chunk_size;
            let chunk_count = max_string_table_chunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start = chunk.wrapping_mul(chunk_size);
                let end = capacity.min(start.wrapping_add(chunk_size));
                {
                    rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
                    rt::temp!(t_2, ParallelItemBuilder);
                    make_parallel_item(t_2.p(), c"ClearStringTable".as_ptr(), {
                        function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                            MarkCompactCollectorClearNonLiveReferencesClosure,
                        >(
                            t.p(),
                            MarkCompactCollectorClearNonLiveReferencesClosure {
                                this_: this,
                                isolate,
                                start,
                                end,
                                string_table_removed_count: &raw mut string_table_removed_count,
                            },
                        );
                        t.live()
                    });
                    ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
                }
            }
        }
        let clear_external_string_table: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearExternalStringTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_2,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_2 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        let clear_weak_global_handles: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearWeakGlobalHandles".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_16,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_16 { this_: this, isolate });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // We depend on `iterate_weak_roots_for_phantom_handles()` being called
        // before `process_old_code_candidates()` in order to identify flushed
        // bytecode in the CPU profiler.
        let process_old_code_candidates_item: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessOldCodeCandidates".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_3,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_3 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), clear_weak_global_handles, true),
                &raw const parallel_clearing_job,
            )
        };
        let mark_dependent_code_for_deopt: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"MarkDependentCodeForDeoptimization".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_4,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_4 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // mark_dependent_code_for_deoptimization updates dispatch table entries.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepJSDispatchTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_17,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_17 { this_: this, isolate });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), mark_dependent_code_for_deopt, true),
                &raw const parallel_clearing_job,
            );
        }
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::sweep.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearFlushedJsFunctions".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_5,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_5 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        let process_all_weak_references: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessAllWeakReferences".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_6,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_6 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        let clear_maps_items: *mut ParallelItem = {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearMaps".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_7,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_7 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job)
        };
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearTrivialWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_8,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_8 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearTrustedWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_9,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_9 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Do not run before these items finished, these may change
        // the value of weak references.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearNonTrivialWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_10,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_10 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(
                        ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                        process_all_weak_references,
                        true,
                    ),
                    clear_maps_items,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // The external string table needs to be processed first. Dropping
        // external strings also updates their entries in the external pointer
        // table.
        // collect_phantom_callback_data() accesses the external pointer table for
        // embedder fields.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepExternalPointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_11,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_11 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(
                    ParallelItemBuilder::depends_on(t_2.live(), clear_external_string_table, true),
                    clear_weak_global_handles,
                    true,
                ),
                &raw const parallel_clearing_job,
            );
        }
        // Flushing old SFIs modifies trusted pointer table.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepTrustedPointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_12,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_12 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), process_old_code_candidates_item, true),
                &raw const parallel_clearing_job,
            );
        }
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"SweepWasmCodePointerTable".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_13,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_13 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ClearWeakCollections".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_14,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_14 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(t_2.live(), &raw const parallel_clearing_job);
        }
        // Both tasks access the dirty_js_finalization_registries_list.
        // process_all_weak_references() iterates/updates it and process_js_weak_refs()
        // loads it for posting the cleanup task.
        {
            rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
            rt::temp!(t_2, ParallelItemBuilder);
            make_parallel_item(t_2.p(), c"ProcessJSWeakRefs".as_ptr(), {
                function_5::<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>::construct::<
                    MarkCompactCollectorClearNonLiveReferencesClosure_15,
                >(t.p(), MarkCompactCollectorClearNonLiveReferencesClosure_15 { this_: this });
                t.live()
            });
            ParallelItemBuilder::enqueue(
                ParallelItemBuilder::depends_on(t_2.live(), process_all_weak_references, true),
                &raw const parallel_clearing_job,
            );
        }
        if V8_FLAGS.print_gc_clearing_dependency_graph.to_bool() {
            ParallelClearingJob::dump_graph(parallel_clearing_job.arrow());
        }
        {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_CLEAR_JOIN_JOB,
                ThreadKind::Main,
            ));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job = Platform::create_job(V8::get_current_platform(), TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>, ParallelClearingJob>(&raw mut parallel_clearing_job), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_592_VALUE.p() })));
            let object = job.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if Isolate::owns_string_tables(isolate) {
            let removed = __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
                &raw const string_table_removed_count.base.base,
                MEMORY_ORDER_RELAXED,
            );
            if removed > 0 {
                StringTable::notify_elements_removed(Isolate::string_table(isolate), removed);
            }
        }
        Logger::weak_code_clear_event(Isolate::logger(Heap::isolate((*this).heap)));
        if FlagValues::STICKY_MARK_BITS.to_bool() {
            // TODO(333906585): Consider adjusting the dchecks that happen on clearing
            // and move this phase into MarkingBarrier::deactivate_all.
            Heap::deactivate_major_gc_in_progress_flag(Self::heap_mut(this));
        }
    }
}

impl PageEvacuationJob {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        let evacuator = (*VectorEvacuator::index_mut(
            (*this).evacuators,
            ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_EVACUATE_COPY_PARALLEL,
                ThreadKind::Main,
            ));
            Self::process_items(this, delegate, evacuator);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_COPY,
                ThreadKind::Background,
            ));
            Self::process_items(this, delegate, evacuator);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageEvacuationJobVtable {
    pub destroy: unsafe extern "C" fn(*mut PageEvacuationJob),
    pub delete: unsafe extern "C" fn(*mut PageEvacuationJob),
    pub run: unsafe extern "C" fn(*mut PageEvacuationJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const PageEvacuationJob, usize) -> usize,
}

unsafe extern "C" fn page_evacuation_job_vtable_destroy(p0: *mut PageEvacuationJob) { PageEvacuationJob::destroy(p0) }

unsafe extern "C" fn page_evacuation_job_vtable_delete(p0: *mut PageEvacuationJob) {
    PageEvacuationJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn page_evacuation_job_vtable_run(p0: *mut PageEvacuationJob, p1: *mut JobDelegate) {
    PageEvacuationJob::run(p0, p1)
}

unsafe extern "C" fn page_evacuation_job_vtable_get_max_concurrency(p0: *const PageEvacuationJob, p1: usize) -> usize {
    PageEvacuationJob::get_max_concurrency(p0, p1)
}

pub static PAGE_EVACUATION_JOB_VTABLE: rt::Const<(rt::VTable<PageEvacuationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageEvacuationJobVtable {
            destroy: page_evacuation_job_vtable_destroy,
            delete: page_evacuation_job_vtable_delete,
            run: page_evacuation_job_vtable_run,
            get_max_concurrency: page_evacuation_job_vtable_get_max_concurrency,
        },
    },));

pub unsafe fn create_and_execute_evacuation_tasks(
    mut heap: *mut Heap,
    collector: *mut MarkCompactCollector,
    evacuation_items: *mut VectorParallelWorkItem,
) -> usize {
    rt::scoped!(OptionalProfilingMigrationObserver, profiling_observer = OptionalProfilingMigrationObserver::new());
    if Isolate::log_object_relocation(Heap::isolate(heap)) {
        OptionalProfilingMigrationObserver::emplace_ref_0::<Heap>(&raw mut profiling_observer, &raw mut heap);
    }
    rt::scoped!(VectorEvacuator, evacuators = VectorEvacuator::new());
    let wanted_num_tasks = number_of_parallel_compaction_tasks(heap);
    for _ in 0..wanted_num_tasks {
        rt::scoped!(unique_ptr<Evacuator, default_delete<Evacuator>>, evacuator = make_unique_heap::<Evacuator>(heap));
        if OptionalProfilingMigrationObserver::to_bool(&raw const profiling_observer) {
            Evacuator::add_observer(
                evacuator.arrow(),
                OptionalProfilingMigrationObserver::value_mut(&raw mut profiling_observer) as *mut MigrationObserver,
            );
        }
        VectorEvacuator::push_back(&raw mut evacuators, &raw mut evacuator);
    }
    rt::scoped!(unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>, page_evacuation_job = make_unique_page_evacuation_job(Heap::isolate(heap), collector, &raw mut evacuators, evacuation_items));
    {
        rt::temp!(t, unique_ptr<JobHandle, default_delete<JobHandle>>);
        *t.p() = Platform::create_job(
            V8::get_current_platform(),
            TaskPriority::UserBlocking,
            unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>,
                PageEvacuationJob,
            >(&raw mut page_evacuation_job),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() }),
        );
        let object = (*t.live()).arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }
    for evacuator in
        rt::each(VectorEvacuator::begin_mut(&raw mut evacuators).__i, VectorEvacuator::end_mut(&raw mut evacuators).__i)
    {
        Evacuator::finalize((*evacuator).arrow());
    }
    wanted_num_tasks as usize
}

pub unsafe fn trace_evacuation(
    isolate: *mut Isolate,
    pages_count: usize,
    wanted_num_tasks: usize,
    live_bytes: usize,
    aborted_pages: usize,
) {
    print_isolate(isolate as *mut rt::c_void, c"%8.0f ms: evacuation-summary: parallel=%s pages=%zu wanted_tasks=%zu cores=%d live_bytes=%ld compaction_speed=%.f aborted=%zu\n".as_ptr(), rt::va!(Isolate::time_millis_since_init(isolate), if V8_FLAGS.parallel_compaction.to_bool() { c"yes".as_ptr() } else { c"no".as_ptr() }, pages_count, wanted_num_tasks, ({
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object)
    }).wrapping_add(1), live_bytes, optional::<f64>::value_or_move_f64(&mut GCTracer::compaction_speed_in_bytes_per_millisecond(Heap::tracer(Isolate::heap_mut(isolate))), &mut 0), aborted_pages));
}

impl PointersUpdatingJob {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(MarkCompactCollector::heap_mut((*this).collector))));
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
                ThreadKind::Main,
            ));
            Self::update_pointers(this, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                (*this).tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
                ThreadKind::Background,
            ));
            Self::update_pointers(this, delegate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointersUpdatingJobVtable {
    pub destroy: unsafe extern "C" fn(*mut PointersUpdatingJob),
    pub delete: unsafe extern "C" fn(*mut PointersUpdatingJob),
    pub run: unsafe extern "C" fn(*mut PointersUpdatingJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const PointersUpdatingJob, usize) -> usize,
}

unsafe extern "C" fn pointers_updating_job_vtable_destroy(p0: *mut PointersUpdatingJob) {
    PointersUpdatingJob::destroy(p0)
}

unsafe extern "C" fn pointers_updating_job_vtable_delete(p0: *mut PointersUpdatingJob) {
    PointersUpdatingJob::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn pointers_updating_job_vtable_run(p0: *mut PointersUpdatingJob, p1: *mut JobDelegate) {
    PointersUpdatingJob::run(p0, p1)
}

unsafe extern "C" fn pointers_updating_job_vtable_get_max_concurrency(
    p0: *const PointersUpdatingJob,
    p1: usize,
) -> usize {
    PointersUpdatingJob::get_max_concurrency(p0, p1)
}

pub static POINTERS_UPDATING_JOB_VTABLE: rt::Const<(rt::VTable<PointersUpdatingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PointersUpdatingJobVtable {
            destroy: pointers_updating_job_vtable_destroy,
            delete: pointers_updating_job_vtable_delete,
            run: pointers_updating_job_vtable_run,
            get_max_concurrency: pointers_updating_job_vtable_get_max_concurrency,
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn update_pointers_after_evacuation(this: *mut Self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_EVACUATE_UPDATE_POINTERS,
            ThreadKind::Main,
        ));
        {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
                ThreadKind::Main,
            ));
            // The external string table is updated at the end.
            let mut updating_visitor = PointersUpdatingVisitor::new((*this).heap);
            Heap::iterate_roots_including_clients(
                (*this).heap,
                &raw mut updating_visitor.base_root_visitor,
                EnumSet::<SkipRoot, i32> { bits: 769, _of: std::marker::PhantomData },
            );
        }
        {
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            Self::update_pointers_in_client_heaps(this);
        }
        {
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
                ThreadKind::Main,
            ));
            rt::scoped!(VectorUpdatingItem, updating_items = VectorUpdatingItem::new());
            collect_remembered_set_updating_items::<OldSpace, PagedSpaceBase, NormalPage>(
                &raw mut updating_items,
                Heap::old_space((*this).heap),
            );
            collect_remembered_set_updating_items::<CodeSpace, PagedSpaceBase, NormalPage>(
                &raw mut updating_items,
                Heap::code_space((*this).heap),
            );
            if !Heap::shared_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<SharedSpace, PagedSpaceBase, NormalPage>(
                    &raw mut updating_items,
                    Heap::shared_space((*this).heap),
                );
            }
            collect_remembered_set_updating_items::<OldLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw mut updating_items,
                Heap::lo_space((*this).heap),
            );
            collect_remembered_set_updating_items::<CodeLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw mut updating_items,
                Heap::code_lo_space((*this).heap),
            );
            if !Heap::shared_lo_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<SharedLargeObjectSpace, LargeObjectSpace, LargePage>(
                    &raw mut updating_items,
                    Heap::shared_lo_space((*this).heap),
                );
            }
            collect_remembered_set_updating_items::<TrustedSpace, PagedSpaceBase, NormalPage>(
                &raw mut updating_items,
                Heap::trusted_space((*this).heap),
            );
            collect_remembered_set_updating_items::<TrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
                &raw mut updating_items,
                Heap::trusted_lo_space((*this).heap),
            );
            if !Heap::shared_trusted_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<SharedTrustedSpace, PagedSpaceBase, NormalPage>(
                    &raw mut updating_items,
                    Heap::shared_trusted_space((*this).heap),
                );
            }
            if !Heap::shared_trusted_lo_space((*this).heap).is_null() {
                collect_remembered_set_updating_items::<SharedTrustedLargeObjectSpace, LargeObjectSpace, LargePage>(
                    &raw mut updating_items,
                    Heap::shared_trusted_lo_space((*this).heap),
                );
            }
            for page in rt::values(
                vector::<*mut NormalPage, allocator<*mut NormalPage>>::begin_mut(
                    &raw mut (*this).new_space_evacuation_pages,
                )
                .__i,
                vector::<*mut NormalPage, allocator<*mut NormalPage>>::end_mut(
                    &raw mut (*this).new_space_evacuation_pages,
                )
                .__i,
            ) {
                if BasePage::evacuation_was_aborted(page as *const BasePage)
                    && MutablePage::contains_any_slots(page as *const MutablePage)
                {
                    VectorUpdatingItem::emplace_back_remembered_set_updating_item(
                        &raw mut updating_items,
                        &mut rt::scoped(make_unique::<
                            RememberedSetUpdatingItem,
                            unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>,
                        >(RememberedSetUpdatingItem::new(
                            (*this).heap,
                            page as *mut MutablePage,
                        )))
                        .0,
                    );
                }
            }
            // Iterating to space may require a valid body descriptor for e.g.
            // WasmStruct which races with updating a slot in Map. Since to space is
            // empty after a full GC, such races can't happen.
            rt::scoped!(unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>, pointers_updating_job = make_unique_pointers_updating_job(Heap::isolate((*this).heap), this, &raw mut updating_items));
            {
                rt::temp!(t, unique_ptr<JobHandle, default_delete<JobHandle>>);
                *t.p() = Platform::create_job(
                    V8::get_current_platform(),
                    TaskPriority::UserBlocking,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>,
                        PointersUpdatingJob,
                    >(&raw mut pointers_updating_job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_630_VALUE.p() }),
                );
                let object = (*t.live()).arrow();
                ((**(object as *const *const JobHandleVtable)).join)(object);
            }
        }
        {
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK,
                ThreadKind::Main,
            ));
            // Update pointers from external string table.
            ExternalStringTable::update_references(
                &raw mut (*(*this).heap).external_string_table,
                Some(update_reference_in_external_string_table_entry_plain),
            );
            let mut evacuation_object_retainer = EvacuationWeakObjectRetainer::new();
            Heap::process_weak_list_roots((*this).heap, &raw mut evacuation_object_retainer as *mut WeakObjectRetainer);
        }
        {
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*this).heap),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
                ThreadKind::Main,
            ));
            Self::update_pointers_in_pointer_tables(this);
        }
        // Flush the inner_pointer_to_code_cache which may now have stale contents.
        InnerPointerToCodeCache::flush(Isolate::inner_pointer_to_code_cache(Heap::isolate((*this).heap)));
    }
}
