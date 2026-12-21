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
        *NUM_CORES.p().m() =
            ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw()).wrapping_add(1);
        NUM_CORES_GUARD.end();
    }
    // This number of cores should be greater than zero and never change.
    *NUM_CORES.p()
}

impl ParallelClearingJob {
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let item: Ptr<ParallelItem>;
        {
            let _guard = rt::scoped(MutexGuard::new(self.ready_items_mutex.p()));
            if self.ready_items.empty() {
                return;
            }
            item = *self.ready_items.back_mut();
            check!(!item.is_done(), c"!item->is_done()");
            self.ready_items.pop_back();
            let range = item.predecessors();
            for dependency in rt::values(range.begin(), range.end()) {
                check!(dependency.is_done(), c"dependency->is_done()");
            }
        }
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        item.run(delegate);
        let mut added_to_ready = false;
        {
            let _guard = rt::scoped(MutexGuard::new(self.ready_items_mutex.p()));
            item.set_done();
            let range = item.successors();
            for dependent_item in rt::values(range.begin(), range.end()) {
                if dependent_item.all_predecessor_finished() {
                    self.ready_items.push_back_copy(dependent_item);
                    added_to_ready = true;
                }
            }
        }
        if added_to_ready {
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(delegate.raw());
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

unsafe extern "C" fn parallel_clearing_job_vtable_destroy(p0: *mut ParallelClearingJob) { (*p0).destroy() }

unsafe extern "C" fn parallel_clearing_job_vtable_delete(p0: *mut ParallelClearingJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn parallel_clearing_job_vtable_run(p0: *mut ParallelClearingJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn parallel_clearing_job_vtable_get_max_concurrency(
    p0: *const ParallelClearingJob,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static PARALLEL_CLEARING_JOB_VTABLE: rt::Const<(rt::VTable<ParallelClearingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub unsafe fn clear_non_live_references(&self) {
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_CLEAR, ThreadKind::Main));
        rt::scoped!(unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>, parallel_clearing_job = make_unique_parallel_clearing_job(self.p()));
        let isolate = self.heap.isolate();
        let mut string_table_removed_count = atomic::<i32, __atomic_base<i32>>::from_value(0);
        // Clear Isolate::topmost_script_having_context slot if it's not alive.
        let maybe_caller_context = TaggedObject::from_tagged_impl(isolate.topmost_script_having_context().base.base);
        if maybe_caller_context.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                self.heap,
                self.marking_state,
                cast::<HeapObject, Object, _, _>(maybe_caller_context),
            )
        {
            isolate.clear_topmost_script_having_context();
        }
        // Clear the enqueue_microtask cache if the NativeContext is not alive.
        let cached_context = isolate.current_microtask_native_context();
        if cached_context.is_heap_object_strong()
            && MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                self.heap,
                self.marking_state,
                cast::<HeapObject, Object, _, _>(cached_context),
            )
        {
            isolate.set_current_microtask_native_context(TaggedObject::from_tagged_impl(Smi::zero().base));
            isolate.isolate_data_mut().set_current_microtask_queue(Ptr::null());
        }
        if isolate.owns_string_tables() {
            let string_table = isolate.string_table();
            string_table.drop_old_data();
            // Splitting the string table into chunks for parallel processing. Never
            // choose more than kMaxStringTableChunks and each chunk should have at
            // least kMinStringTableChunkSize entries.
            let max_string_table_chunks: i32 = 8;
            let min_string_table_chunk_size: i32 = 1024;
            let capacity = string_table.capacity();
            let target_chunk_count =
                capacity.wrapping_add(min_string_table_chunk_size).wrapping_sub(1) / min_string_table_chunk_size;
            let chunk_count = max_string_table_chunks.min(target_chunk_count).max(1);
            let chunk_size: i32 = rt::div(capacity.wrapping_add(chunk_count).wrapping_sub(1), chunk_count);
            for chunk in 0..chunk_count {
                let start = chunk.wrapping_mul(chunk_size);
                let end = capacity.min(start.wrapping_add(chunk_size));
                rt::temp!(t, function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>);
                rt::temp!(t_2, ParallelItemBuilder);
                ({
                    let string_table_removed_count = string_table_removed_count.p();
                    *t.p().m() = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                        let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::new(
                            self.heap_mut().tracer(),
                            ScopeId::MC_CLEAR_STRING_TABLE,
                            delegate,
                        ));
                        // Prune the string table removing all strings only pointed to
                        // by the string table.  Cannot use string_table() here because
                        // the string table is marked.
                        let string_table = isolate.string_table();
                        let mut internalized_visitor = InternalizedStringTableCleaner::new(self.heap_mut());
                        string_table.iterate_elements_range(internalized_visitor.p().cast(), start, end);
                        let removed = internalized_visitor.pointers_removed();
                        if removed > 0 {
                            string_table_removed_count.fetch_add(removed, MEMORY_ORDER_RELAXED);
                        }
                    });
                    make_parallel_item(t_2.p(), c"ClearStringTable".p(), t.live());
                    t_2.live()
                })
                .enqueue(parallel_clearing_job.p());
            }
        }
        let clear_external_string_table: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_EXTERNAL_STRING_TABLE,
                        delegate,
                    ));
                    let mut external_visitor = ExternalStringTableCleanerVisitor::new(self.heap);
                    self.heap.external_string_table.iterate(external_visitor.p().cast());
                    self.heap.external_string_table.clean_up();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearExternalStringTable".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        let clear_weak_global_handles: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_WEAK_GLOBAL_HANDLES,
                        delegate,
                    ));
                    isolate
                        .global_handles()
                        .iterate_weak_roots_for_phantom_handles(Some(Self::is_unmarked_heap_object_plain));
                    isolate.traced_handles().reset_dead_nodes(Some(Self::is_unmarked_heap_object_plain));
                    if isolate.is_shared_space_isolate() {
                        isolate.global_safepoint().iterate_client_isolates(|client: Ptr<Isolate>| {
                            client.global_handles().iterate_weak_roots_for_phantom_handles(Some(
                                Self::is_unmarked_shared_heap_object_plain,
                            ));
                            // No need to reset traced handles since they are always strong.
                        });
                    }
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearWeakGlobalHandles".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        // We depend on `iterate_weak_roots_for_phantom_handles()` being called
        // before `process_old_code_candidates()` in order to identify flushed
        // bytecode in the CPU profiler.
        let process_old_code_candidates_item: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_FLUSHABLE_BYTECODE,
                        delegate,
                    ));
                    self.process_old_code_candidates();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessOldCodeCandidates".p(), t.p()));
            t_2.depends_on(clear_weak_global_handles, true).enqueue(parallel_clearing_job.p())
        };
        let mark_dependent_code_for_deopt: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    // This method may be called from within a DisallowDeoptimizations
                    // scope. Temporarily allow deopts for marking code for deopt. This
                    // is not doing the deopt yet and the actual deopts will be bailed
                    // out on later if the current safepoint is not safe for deopts.
                    // TODO(357636610): Reconsider whether the DisallowDeoptimization
                    // scopes are truly needed.
                    rt::object!(
                        allow_deoptimization = AllowDeoptimization::construct_with_isolate(self.heap.isolate())
                    );
                    self.mark_dependent_code_for_deoptimization();
                })
            );
            rt::object!(
                ParallelItemBuilder,
                t_2 = make_parallel_item(c"MarkDependentCodeForDeoptimization".p(), t.p())
            );
            t_2.enqueue(parallel_clearing_job.p())
        };
        // mark_dependent_code_for_deoptimization updates dispatch table entries.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_JS_DISPATCH_TABLE,
                        delegate,
                    ));
                    let jdt = isolate.js_dispatch_table();
                    let compile_lazy = self.heap.isolate().builtins().code(builtin::CompileLazy);
                    let mark_flushed = self.heap.isolate().builtins().code(builtin::MarkFlushed);
                    jdt.sweep(
                        self.heap.js_dispatch_table_space(),
                        self.heap.isolate().counters(),
                        move |entry: Ptr<JSDispatchEntry>| {
                            let code = entry.get_code();
                            if MarkingHelper::is_unmarked_and_not_always_live_marking_state(
                                self.heap,
                                self.marking_state,
                                code.base,
                            ) {
                                // Baseline flushing: if the Code object is no longer
                                // alive, it must have been flushed and so we replace it
                                // with the compile_lazy builtin. Once we use leaptiering
                                // on all platforms, we can probably simplify the other
                                // code related to baseline flushing.

                                // Currently, we can also see optimized code here. This
                                // happens when a FeedbackCell for which no JSFunctions
                                // remain references optimized code. However, in that
                                // case we probably do want to delete the optimized code,
                                // so that is working as intended. It does mean, however,
                                // that we cannot DCHECK here that we only see baseline
                                // code.
                                entry.set_code_and_entrypoint_pointer(
                                    compile_lazy.base.base.ptr(),
                                    mark_flushed.instruction_start(),
                                    isolate,
                                );
                            }
                        },
                    );
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepJSDispatchTable".p(), t.p()));
            t_2.depends_on(mark_dependent_code_for_deopt, true).enqueue(parallel_clearing_job.p());
        }
        // TODO(olivf, 42204201): If we make the bytecode accessible from the dispatch
        // table this could also be implemented during JSDispatchTable::sweep.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_7 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_FLUSHED_JS_FUNCTIONS,
                        delegate,
                    ));
                    self.clear_flushed_js_functions();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearFlushedJsFunctions".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        let process_all_weak_references: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_8 =
                        rt::scoped(GCTracerScope::new(self.heap.tracer(), ScopeId::MC_CLEAR_WEAK_LISTS, delegate));
                    // Process the weak references.
                    let mut mark_compact_object_retainer =
                        MarkCompactWeakObjectRetainer::new(self.p(), self.marking_state);
                    self.heap.process_all_weak_references(mark_compact_object_retainer.p().cast());
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessAllWeakReferences".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        let clear_maps_items: Ptr<ParallelItem> = {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_9 =
                        rt::scoped(GCTracerScope::new(self.heap.tracer(), ScopeId::MC_CLEAR_MAPS, delegate));
                    // clear_full_map_transitions must be called before weak references are
                    // cleared.
                    self.clear_full_map_transitions();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearMaps".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p())
        };
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_10 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_TRIVIAL,
                        delegate,
                    ));
                    self.clear_trivial_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearTrivialWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_11 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_TRUSTED,
                        delegate,
                    ));
                    self.clear_trusted_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearTrustedWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        {
            // Do not run before these items finished, these may change
            // the value of weak references.
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |item: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_12 = rt::scoped(GCTracerScope::new(
                        self.heap_mut().tracer(),
                        ScopeId::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL,
                        delegate,
                    ));
                    self.clear_non_trivial_weak_references();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearNonTrivialWeakRefs".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true)
                .depends_on(process_all_weak_references, true)
                .depends_on(clear_maps_items, true)
                .enqueue(parallel_clearing_job.p());
        }
        // The external string table needs to be processed first. Dropping
        // external strings also updates their entries in the external pointer
        // table.
        // collect_phantom_callback_data() accesses the external pointer table for
        // embedder fields.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_13 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE,
                        delegate,
                    ));
                    let isolate = self.heap.isolate();
                    // External pointer table sweeping needs to happen before evacuating
                    // live objects as it may perform table compaction, which requires
                    // objects to still be at the same location as during marking.
                    //
                    // Note we explicitly do NOT run sweep_and_compact on
                    // read_only_external_pointer_space since these entries are all immortal
                    // by definition.
                    isolate.external_pointer_table().evacuate_and_sweep_and_compact(
                        isolate.heap_mut().old_external_pointer_space(),
                        isolate.heap_mut().young_external_pointer_space(),
                        isolate.counters(),
                    );
                    isolate.heap_mut().young_external_pointer_space().assert_empty();
                    if isolate.owns_shareable_data() {
                        isolate
                            .shared_external_pointer_table()
                            .sweep_and_compact(isolate.shared_external_pointer_space(), isolate.counters());
                    }
                    isolate
                        .cpp_heap_pointer_table()
                        .sweep_and_compact(isolate.heap_mut().cpp_heap_pointer_space(), isolate.counters());
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepExternalPointerTable".p(), t.p()));
            t_2.depends_on(clear_external_string_table, true)
                .depends_on(clear_weak_global_handles, true)
                .enqueue(parallel_clearing_job.p());
        }
        // Flushing old SFIs modifies trusted pointer table.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_14 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE,
                        delegate,
                    ));
                    let isolate = self.heap.isolate();
                    isolate.trusted_pointer_table().sweep(self.heap.trusted_pointer_space(), isolate.counters());
                    if isolate.owns_shareable_data() {
                        isolate
                            .shared_trusted_pointer_table()
                            .sweep(isolate.shared_trusted_pointer_space(), isolate.counters());
                    }
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepTrustedPointerTable".p(), t.p()));
            t_2.depends_on(process_old_code_candidates_item, true).enqueue(parallel_clearing_job.p());
        }
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_15 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE,
                        delegate,
                    ));
                    get_process_wide_wasm_code_pointer_table().sweep_segments(
                        2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT,
                    );
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"SweepWasmCodePointerTable".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_16 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_WEAK_COLLECTIONS,
                        delegate,
                    ));
                    self.clear_weak_collections();
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ClearWeakCollections".p(), t.p()));
            t_2.enqueue(parallel_clearing_job.p());
        }
        // Both tasks access the dirty_js_finalization_registries_list.
        // process_all_weak_references() iterates/updates it and process_js_weak_refs()
        // loads it for posting the cleanup task.
        {
            rt::scoped!(
                function_5<*const __policy_storage, *mut ParallelItem, *mut JobDelegate>,
                t = rt::function!(move |_: Ptr<ParallelItem>, delegate: Ptr<JobDelegate>| {
                    let _gc_tracer_scope_17 = rt::scoped(GCTracerScope::new(
                        self.heap.tracer(),
                        ScopeId::MC_CLEAR_JS_WEAK_REFERENCES,
                        delegate,
                    ));
                    self.process_js_weak_refs(delegate);
                })
            );
            rt::object!(ParallelItemBuilder, t_2 = make_parallel_item(c"ProcessJSWeakRefs".p(), t.p()));
            t_2.depends_on(process_all_weak_references, true).enqueue(parallel_clearing_job.p());
        }
        if V8_FLAGS.print_gc_clearing_dependency_graph.to_value() {
            parallel_clearing_job.dump_graph();
        }
        {
            let _gc_tracer_scope_18 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_CLEAR_JOIN_JOB,
                ThreadKind::Main,
            ));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(parallel_clearing_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() })));
            let object = job.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        }
        // Finish clearing the string table after all parallel jobs have completed.
        if isolate.owns_string_tables() {
            let removed = string_table_removed_count.load(MEMORY_ORDER_RELAXED);
            if removed > 0 {
                isolate.string_table().notify_elements_removed(removed);
            }
        }
        self.heap.isolate().logger().weak_code_clear_event();
        if FlagValues::STICKY_MARK_BITS.to_value() {
            // TODO(333906585): Consider adjusting the dchecks that happen on clearing
            // and move this phase into MarkingBarrier::deactivate_all.
            self.heap_mut().deactivate_major_gc_in_progress_flag();
        }
    }
}

impl PageEvacuationJob {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        let evacuator = self
            .evacuators
            .index_mut(((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as usize)
            .get();
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_EVACUATE_COPY_PARALLEL,
                ThreadKind::Main,
            ));
            self.process_items(delegate, evacuator);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_COPY,
                ThreadKind::Background,
            ));
            self.process_items(delegate, evacuator);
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

unsafe extern "C" fn page_evacuation_job_vtable_destroy(p0: *mut PageEvacuationJob) { (*p0).destroy() }

unsafe extern "C" fn page_evacuation_job_vtable_delete(p0: *mut PageEvacuationJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn page_evacuation_job_vtable_run(p0: *mut PageEvacuationJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn page_evacuation_job_vtable_get_max_concurrency(p0: *const PageEvacuationJob, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static PAGE_EVACUATION_JOB_VTABLE: rt::Const<(rt::VTable<PageEvacuationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageEvacuationJobVtable {
            destroy: page_evacuation_job_vtable_destroy,
            delete: page_evacuation_job_vtable_delete,
            run: page_evacuation_job_vtable_run,
            get_max_concurrency: page_evacuation_job_vtable_get_max_concurrency,
        },
    },));

pub unsafe fn create_and_execute_evacuation_tasks(
    mut heap: Ptr<Heap>,
    collector: Ptr<MarkCompactCollector>,
    evacuation_items: Ptr<VectorParallelWorkItem>,
) -> usize {
    rt::scoped!(OptionalProfilingMigrationObserver, profiling_observer = OptionalProfilingMigrationObserver::new());
    if heap.isolate().log_object_relocation() {
        profiling_observer.emplace_with_arg_2::<Ptr<Ptr<Heap>>, Ptr<Heap>>(heap.p());
    }
    rt::scoped!(VectorEvacuator, evacuators = VectorEvacuator::new());
    let wanted_num_tasks = number_of_parallel_compaction_tasks(heap);
    for _ in 0..wanted_num_tasks {
        rt::scoped!(unique_ptr<Evacuator, default_delete<Evacuator>>, evacuator = make_unique_evacuator(heap));
        if profiling_observer.to_bool() {
            evacuator.add_observer(profiling_observer.value_mut().cast());
        }
        evacuators.push_back(evacuator.p());
    }
    rt::scoped!(unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>, page_evacuation_job = make_unique_with_args_page_evacuation_job(heap.isolate(), collector, evacuators.p(), evacuation_items));
    {
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(page_evacuation_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() })));
        let object = t.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
    for evacuator in rt::each(evacuators.begin_mut().__i, evacuators.end_mut().__i) {
        evacuator.finalize();
    }
    wanted_num_tasks as usize
}

pub unsafe fn trace_evacuation(
    isolate: Ptr<Isolate>,
    pages_count: usize,
    wanted_num_tasks: usize,
    live_bytes: usize,
    aborted_pages: usize,
) {
    print_isolate(isolate.cast(), c"%8.0f ms: evacuation-summary: parallel=%s pages=%zu wanted_tasks=%zu cores=%d live_bytes=%ld compaction_speed=%.f aborted=%zu\n".p(), rt::va!(isolate.time_millis_since_init(), if V8_FLAGS.parallel_compaction.to_value() { c"yes".p() } else { c"no".p() }, pages_count, wanted_num_tasks, ({
        let object = V8::get_current_platform();
        ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw())
    }).wrapping_add(1), live_bytes, Ptr::to(&mut isolate.heap_mut().tracer().compaction_speed_in_bytes_per_millisecond()).value_or_move_i32(Ptr::to(&mut 0)), aborted_pages));
}

impl PointersUpdatingJob {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.collector.heap_mut().isolate()));
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
                ThreadKind::Main,
            ));
            self.update_pointers(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.tracer,
                ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
                ThreadKind::Background,
            ));
            self.update_pointers(delegate);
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

unsafe extern "C" fn pointers_updating_job_vtable_destroy(p0: *mut PointersUpdatingJob) { (*p0).destroy() }

unsafe extern "C" fn pointers_updating_job_vtable_delete(p0: *mut PointersUpdatingJob) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn pointers_updating_job_vtable_run(p0: *mut PointersUpdatingJob, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn pointers_updating_job_vtable_get_max_concurrency(
    p0: *const PointersUpdatingJob,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static POINTERS_UPDATING_JOB_VTABLE: rt::Const<(rt::VTable<PointersUpdatingJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PointersUpdatingJobVtable {
            destroy: pointers_updating_job_vtable_destroy,
            delete: pointers_updating_job_vtable_delete,
            run: pointers_updating_job_vtable_run,
            get_max_concurrency: pointers_updating_job_vtable_get_max_concurrency,
        },
    },));

impl MarkCompactCollector {
    pub unsafe fn update_pointers_after_evacuation(&self) {
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::MC_EVACUATE_UPDATE_POINTERS,
            ThreadKind::Main,
        ));
        {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
                ThreadKind::Main,
            ));
            // The external string table is updated at the end.
            let mut updating_visitor = PointersUpdatingVisitor::new(self.heap);
            self.heap.iterate_roots_including_clients(
                updating_visitor.base_root_visitor.p(),
                EnumSet::<SkipRoot, i32> { bits: 769, _of: PhantomData },
            );
        }
        {
            let _gc_tracer_scope_3 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
                ThreadKind::Main,
            ));
            self.update_pointers_in_client_heaps();
        }
        {
            let _gc_tracer_scope_4 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
                ThreadKind::Main,
            ));
            rt::scoped!(VectorUpdatingItem, updating_items = VectorUpdatingItem::new());
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.old_space());
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.code_space());
            if !self.heap.shared_space().is_null() {
                collect_remembered_set_updating_items_2(updating_items.p(), self.heap.shared_space());
            }
            collect_remembered_set_updating_items(updating_items.p(), self.heap.lo_space());
            collect_remembered_set_updating_items(updating_items.p(), self.heap.code_lo_space());
            if !self.heap.shared_lo_space().is_null() {
                collect_remembered_set_updating_items(updating_items.p(), self.heap.shared_lo_space());
            }
            collect_remembered_set_updating_items_2(updating_items.p(), self.heap.trusted_space());
            collect_remembered_set_updating_items(updating_items.p(), self.heap.trusted_lo_space());
            if !self.heap.shared_trusted_space().is_null() {
                collect_remembered_set_updating_items_2(updating_items.p(), self.heap.shared_trusted_space());
            }
            if !self.heap.shared_trusted_lo_space().is_null() {
                collect_remembered_set_updating_items(updating_items.p(), self.heap.shared_trusted_lo_space());
            }
            for page in rt::values(
                self.new_space_evacuation_pages.begin_mut().__i,
                self.new_space_evacuation_pages.end_mut().__i,
            ) {
                if page.evacuation_was_aborted() && page.contains_any_slots() {
                    updating_items.emplace_back_with_arg::<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>, Ptr<unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<RememberedSetUpdatingItem, default_delete<RememberedSetUpdatingItem>>>(RememberedSetUpdatingItem::new(self.heap, page.cast()))).0));
                }
            }
            // Iterating to space may require a valid body descriptor for e.g.
            // WasmStruct which races with updating a slot in Map. Since to space is
            // empty after a full GC, such races can't happen.
            rt::scoped!(unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>, pointers_updating_job = make_unique_with_args_pointers_updating_job(self.heap.isolate(), self.p(), updating_items.p()));
            rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(pointers_updating_job.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() })));
            let object = t.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        }
        {
            let _gc_tracer_scope_5 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK,
                ThreadKind::Main,
            ));
            // Update pointers from external string table.
            self.heap
                .external_string_table
                .update_references(Some(update_reference_in_external_string_table_entry_plain));
            let mut evacuation_object_retainer = EvacuationWeakObjectRetainer::new();
            self.heap.process_weak_list_roots(evacuation_object_retainer.p().cast());
        }
        {
            let _gc_tracer_scope_6 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap.tracer(),
                ScopeId::MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
                ThreadKind::Main,
            ));
            self.update_pointers_in_pointer_tables();
        }
        // Flush the inner_pointer_to_code_cache which may now have stale contents.
        self.heap.isolate().inner_pointer_to_code_cache().flush();
    }
}
