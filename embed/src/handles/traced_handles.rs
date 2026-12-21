// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/traced-handles-inl.h, src/handles/traced-handles.cc, src/handles/traced-handles.h
// What libv8.so has in another form than src/handles/traced_handles.rs, or alone.

use super::*;
use crate::include::v8_embedder_heap::EmbedderRootsHandlerVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandle, JobHandleVtable};
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrParallelWeakHandlesProcessorJob, UniquePtrParallelWeakHandlesProcessorJob_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_296_VALUE, SOURCE_LOCATION_IMPL_333_VALUE};

impl ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.heap().tracer(),
                ClearWeaknessProcessor::MAIN_THREAD_SCOPE,
                ThreadKind::Main,
            ));
            // is_main_thread=
            self.run_impl_is_main_thread(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.heap().tracer(),
                ClearWeaknessProcessor::BACKGROUND_THREAD_SCOPE,
                ThreadKind::Background,
            ));
            // is_main_thread=
            self.run_impl(delegate);
        }
    }

    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            self.derived.process_block_no_is_main_thread(block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }

    #[inline]
    pub unsafe fn run_impl_is_main_thread(&self, delegate: Ptr<JobDelegate>) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            self.derived.process_block_is_main_thread(block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }
}

impl ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.heap().tracer(),
                ComputeWeaknessProcessor::MAIN_THREAD_SCOPE,
                ThreadKind::Main,
            ));
            // is_main_thread=
            self.run_impl_is_main_thread(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.derived.heap().tracer(),
                ComputeWeaknessProcessor::BACKGROUND_THREAD_SCOPE,
                ThreadKind::Background,
            ));
            // is_main_thread=
            self.run_impl(delegate);
        }
    }

    #[inline]
    pub unsafe fn run_impl(&self, delegate: Ptr<JobDelegate>) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            self.derived.process_block(block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }

    #[inline]
    pub unsafe fn run_impl_is_main_thread(&self, delegate: Ptr<JobDelegate>) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate = rt::scoped(SetCurrentIsolateScope::new(self.derived.heap().isolate()));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let it = self.derived.young_blocks.begin();
        let mut current: usize = 0;
        let mut index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        while index < self.derived.num_young_blocks {
            while current < index {
                it.post_inc(0);
                current += 1;
            }
            let block = it.deref();
            self.derived.process_block(block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                return;
            }
            index = self.derived.processed_young_blocks.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelWeakHandlesProcessorJobVtable<Derived> {
    pub destroy: unsafe extern "C" fn(*mut ParallelWeakHandlesProcessorJob<Derived>),
    pub delete: unsafe extern "C" fn(*mut ParallelWeakHandlesProcessorJob<Derived>),
    pub run: unsafe extern "C" fn(*mut ParallelWeakHandlesProcessorJob<Derived>, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ParallelWeakHandlesProcessorJob<Derived>, usize) -> usize,
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_destroy(
    p0: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
) {
    (*p0).destroy()
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_delete(
    p0: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_run(
    p0: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_get_max_concurrency(
    p0: *const ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_CLEAR_WEAKNESS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessorJobVtable<ClearWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ClearWeaknessProcessor> {
        destroy: parallel_weak_handles_processor_job_clear_weakness_processor_vtable_destroy,
        delete: parallel_weak_handles_processor_job_clear_weakness_processor_vtable_delete,
        run: parallel_weak_handles_processor_job_clear_weakness_processor_vtable_run,
        get_max_concurrency: parallel_weak_handles_processor_job_clear_weakness_processor_vtable_get_max_concurrency,
    },
},));

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_destroy(
    p0: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
) {
    (*p0).destroy()
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_delete(
    p0: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_run(
    p0: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_get_max_concurrency(
    p0: *const ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static PARALLEL_WEAK_HANDLES_PROCESSOR_JOB_COMPUTE_WEAKNESS_PROCESSOR_VTABLE: rt::Const<(
    rt::VTable<ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParallelWeakHandlesProcessorJobVtable::<ComputeWeaknessProcessor> {
        destroy: parallel_weak_handles_processor_job_compute_weakness_processor_vtable_destroy,
        delete: parallel_weak_handles_processor_job_compute_weakness_processor_vtable_delete,
        run: parallel_weak_handles_processor_job_compute_weakness_processor_vtable_run,
        get_max_concurrency: parallel_weak_handles_processor_job_compute_weakness_processor_vtable_get_max_concurrency,
    },
},));

impl ParallelWeakHandlesProcessor<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(&self) {
        rt::temp!(t, UniquePtrParallelWeakHandlesProcessorJob);
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t_2 = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>>({
            *t.p().m() = make_unique(ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::new(self.p().cast()));
            t.live()
        }), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_296_VALUE.p() })));
        let object = t_2.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
}

impl ParallelWeakHandlesProcessor<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(&self) {
        rt::temp!(t, UniquePtrParallelWeakHandlesProcessorJob_2);
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, t_2 = V8::get_current_platform().create_job(TaskPriority::UserBlocking, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>>({
            *t.p().m() = make_unique(ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::new(self.p().cast()));
            t.live()
        }), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_333_VALUE.p() })));
        let object = t_2.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }
}

impl ClearWeaknessProcessor {
    #[inline]
    pub unsafe fn process_block_no_is_main_thread(&self, block: Ptr<TracedNodeBlock>) {
        let saved_used_nodes_in_block = block.used();
        {
            rt::local!(NodeIteratorImpl, mut begin = block.begin());
            rt::local!(NodeIteratorImpl, mut end = block.end());
            while begin.ne(end.p()) {
                'next: {
                    let node = begin.deref();
                    if !node.is_weak() {
                        break 'next;
                    }
                    let should_reset: bool =
                        rt::known(self.should_reset_handle)(self.heap().raw(), rt::same_bytes(node.location()));
                    if should_reset {
                        let mut slot = node.location();
                        let node_cleared: bool = ((*self.handler.cast::<Ptr<EmbedderRootsHandlerVtable>>())
                            .try_reset_root)(
                            self.handler.raw(), slot.p().raw() as *const TracedReference<Value>
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            node.set_raw_object_non_atomic(TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            block.set_reprocessing(true);
                        }
                    } else {
                        node.set_weak(false);
                        if !self.visitor.is_null() {
                            self.visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                        }
                    }
                }
                begin.inc();
            }
        }
        block.set_locally_freed(saved_used_nodes_in_block.wrapping_sub(block.used()) as u16);
    }

    #[inline]
    pub unsafe fn process_block_is_main_thread(&self, block: Ptr<TracedNodeBlock>) {
        let saved_used_nodes_in_block = block.used();
        {
            rt::local!(NodeIteratorImpl, mut begin = block.begin());
            rt::local!(NodeIteratorImpl, mut end = block.end());
            while begin.ne(end.p()) {
                'next: {
                    let node = begin.deref();
                    if !node.is_weak() {
                        break 'next;
                    }
                    let should_reset: bool =
                        rt::known(self.should_reset_handle)(self.heap().raw(), rt::same_bytes(node.location()));
                    if should_reset {
                        let mut slot = node.location();
                        let node_cleared = true;
                        ((*self.handler.cast::<Ptr<EmbedderRootsHandlerVtable>>()).reset_root)(
                            self.handler.raw(),
                            slot.p().raw() as *const TracedReference<Value>,
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            node.set_raw_object_non_atomic(TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            block.set_reprocessing(true);
                        }
                    } else {
                        node.set_weak(false);
                        if !self.visitor.is_null() {
                            self.visitor.dyn_visit_root_pointer(Root::TracedHandles, Ptr::null(), node.location());
                        }
                    }
                }
                begin.inc();
            }
        }
        block.set_locally_freed(saved_used_nodes_in_block.wrapping_sub(block.used()) as u16);
    }
}
