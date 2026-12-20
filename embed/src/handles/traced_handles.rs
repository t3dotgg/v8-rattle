// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/traced-handles-inl.h, src/handles/traced-handles.cc, src/handles/traced-handles.h
// What libv8.so has in another form than src/handles/traced_handles.rs, or alone.

use super::*;
use crate::include::v8_embedder_heap::EmbedderRootsHandlerVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};
use crate::lib::memory::{UniquePtrParallelWeakHandlesProcessorJob, UniquePtrParallelWeakHandlesProcessorJob_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_523_VALUE, SOURCE_LOCATION_IMPL_533_VALUE};

impl ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
                )),
                ClearWeaknessProcessor::MAIN_THREAD_SCOPE,
                ThreadKind::Main,
            ));
            // is_main_thread=
            Self::run_impl_is_main_thread(this, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
                )),
                ClearWeaknessProcessor::BACKGROUND_THREAD_SCOPE,
                ThreadKind::Background,
            ));
            // is_main_thread=
            Self::run_impl(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::heap(
                (*this).derived as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::begin(
            (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>)).young_blocks,
        );
        let mut current: usize = 0;
        let mut index = AtomicBaseTrue::fetch_add(
            &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>))
                .processed_young_blocks
                .base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        while index < (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>)).num_young_blocks
        {
            while current < index {
                DoublyThreadedListIterator::post_inc(&raw mut it, 0);
                current += 1;
            }
            let block = DoublyThreadedListIterator::deref(&raw mut it);
            ClearWeaknessProcessor::process_block_no_is_main_thread((*this).derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            index = AtomicBaseTrue::fetch_add(
                &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>))
                    .processed_young_blocks
                    .base,
                1,
                MEMORY_ORDER_RELAXED,
            );
        }
    }

    #[inline]
    pub unsafe fn run_impl_is_main_thread(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::heap(
                (*this).derived as *const ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::begin(
            (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>)).young_blocks,
        );
        let mut current: usize = 0;
        let mut index = AtomicBaseTrue::fetch_add(
            &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>))
                .processed_young_blocks
                .base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        while index < (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>)).num_young_blocks
        {
            while current < index {
                DoublyThreadedListIterator::post_inc(&raw mut it, 0);
                current += 1;
            }
            let block = DoublyThreadedListIterator::deref(&raw mut it);
            ClearWeaknessProcessor::process_block_is_main_thread((*this).derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            index = AtomicBaseTrue::fetch_add(
                &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>))
                    .processed_young_blocks
                    .base,
                1,
                MEMORY_ORDER_RELAXED,
            );
        }
    }
}

impl ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
                )),
                ComputeWeaknessProcessor::MAIN_THREAD_SCOPE,
                ThreadKind::Main,
            ));
            // is_main_thread=
            Self::run_impl_is_main_thread(this, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(ParallelWeakHandlesProcessor::heap(
                    (*this).derived as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
                )),
                ComputeWeaknessProcessor::BACKGROUND_THREAD_SCOPE,
                ThreadKind::Background,
            ));
            // is_main_thread=
            Self::run_impl(this, delegate);
        }
    }

    #[inline]
    pub unsafe fn run_impl(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::heap(
                (*this).derived as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::begin(
            (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>)).young_blocks,
        );
        let mut current: usize = 0;
        let mut index = AtomicBaseTrue::fetch_add(
            &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>))
                .processed_young_blocks
                .base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        while index
            < (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>)).num_young_blocks
        {
            while current < index {
                DoublyThreadedListIterator::post_inc(&raw mut it, 0);
                current += 1;
            }
            let block = DoublyThreadedListIterator::deref(&raw mut it);
            ComputeWeaknessProcessor::process_block((*this).derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            index = AtomicBaseTrue::fetch_add(
                &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>))
                    .processed_young_blocks
                    .base,
                1,
                MEMORY_ORDER_RELAXED,
            );
        }
    }

    #[inline]
    pub unsafe fn run_impl_is_main_thread(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the isolate to the heap isolate which is being processed. The
        // handle processor may call the isolate sandbox-checks.
        let _set_current_isolate =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate(ParallelWeakHandlesProcessor::heap(
                (*this).derived as *const ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
            ))));
        // The following logic parallelizes the handling of the doubly-linked
        // list. We basically race through the list from begin() with acquiring
        // exclusive access by incrementing a single counter.
        let mut it = DoublyThreadedList::begin(
            (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>)).young_blocks,
        );
        let mut current: usize = 0;
        let mut index = AtomicBaseTrue::fetch_add(
            &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>))
                .processed_young_blocks
                .base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        while index
            < (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>)).num_young_blocks
        {
            while current < index {
                DoublyThreadedListIterator::post_inc(&raw mut it, 0);
                current += 1;
            }
            let block = DoublyThreadedListIterator::deref(&raw mut it);
            ComputeWeaknessProcessor::process_block((*this).derived, block);
            // TracedNodeBlock is the minimum granularity of processing.
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                return;
            }
            index = AtomicBaseTrue::fetch_add(
                &raw mut (*((*this).derived as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>))
                    .processed_young_blocks
                    .base,
                1,
                MEMORY_ORDER_RELAXED,
            );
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
    ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::destroy(p0)
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_delete(
    p0: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
) {
    ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_run(
    p0: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    p1: *mut JobDelegate,
) {
    ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::run(p0, p1)
}

unsafe extern "C" fn parallel_weak_handles_processor_job_clear_weakness_processor_vtable_get_max_concurrency(
    p0: *const ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    p1: usize,
) -> usize {
    ParallelWeakHandlesProcessorJob::get_max_concurrency(p0, p1)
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
    ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::destroy(p0)
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_delete(
    p0: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
) {
    ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_run(
    p0: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    p1: *mut JobDelegate,
) {
    ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::run(p0, p1)
}

unsafe extern "C" fn parallel_weak_handles_processor_job_compute_weakness_processor_vtable_get_max_concurrency(
    p0: *const ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    p1: usize,
) -> usize {
    ParallelWeakHandlesProcessorJob::get_max_concurrency(p0, p1)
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
    pub unsafe fn run(this: *mut Self) {
        {
            rt::temp!(t, UniquePtrParallelWeakHandlesProcessorJob);
            rt::temp!(t_2, unique_ptr<JobHandle, default_delete<JobHandle>>);
            *t_2.p() = Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserBlocking,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
                    UniquePtrParallelWeakHandlesProcessorJob,
                >({
                    *t.p() = make_unique(ParallelWeakHandlesProcessorJob::<ClearWeaknessProcessor>::new(
                        this as *mut ClearWeaknessProcessor,
                    ));
                    t.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_533_VALUE.p() }),
            );
            let object = (*t_2.live()).arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }
}

impl ParallelWeakHandlesProcessor<ComputeWeaknessProcessor> {
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            rt::temp!(t, UniquePtrParallelWeakHandlesProcessorJob_2);
            rt::temp!(t_2, unique_ptr<JobHandle, default_delete<JobHandle>>);
            *t_2.p() = Platform::create_job(
                V8::get_current_platform(),
                TaskPriority::UserBlocking,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
                    UniquePtrParallelWeakHandlesProcessorJob_2,
                >({
                    *t.p() = make_unique(ParallelWeakHandlesProcessorJob::<ComputeWeaknessProcessor>::new(
                        this as *mut ComputeWeaknessProcessor,
                    ));
                    t.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_523_VALUE.p() }),
            );
            let object = (*t_2.live()).arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        }
    }
}

impl TracedHandles {
    /// Computes whether young weak objects should be considered roots for young
    /// generation garbage collections  or just be treated weakly. Per default
    /// objects are considered as roots. Objects are treated not as root when both
    /// - `JSObject::is_unmodified_api_object` returns true;
    /// - the `EmbedderRootsHandler` also does not consider them as roots;
    pub unsafe fn compute_weakness_for_young_objects(this: *mut Self) {
        if !Self::supports_clearing_weak_non_live_wrappers(this) {
            return;
        }
        rt::local!(
            job = ComputeWeaknessProcessor::construct(
                Isolate::heap_mut((*this).isolate),
                &raw mut (*this).young_blocks,
                (*this).num_young_blocks
            )
        );
        ParallelWeakHandlesProcessor::<ComputeWeaknessProcessor>::run(
            job as *mut ParallelWeakHandlesProcessor<ComputeWeaknessProcessor>,
        );
    }
}

impl ClearWeaknessProcessor {
    #[inline]
    pub unsafe fn process_block_no_is_main_thread(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin, block);
            let mut end = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end, block);
            while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                'next: {
                    let node = NodeIteratorImpl::deref(&raw mut begin);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle)(
                        ParallelWeakHandlesProcessor::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared: bool = ((**((*this).handler as *const *const EmbedderRootsHandlerVtable))
                            .try_reset_root)(
                            (*this).handler, &raw mut slot as *const TracedReference<Value>
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_non_atomic(node, TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            TracedNodeBlock::set_reprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor.is_null() {
                            RootVisitor::dyn_visit_root_pointer(
                                (*this).visitor,
                                Root::TracedHandles,
                                ptr::null(),
                                TracedNode::location(node),
                            );
                        }
                    }
                }
                NodeIteratorImpl::inc(&raw mut begin);
            }
        }
        TracedNodeBlock::set_locally_freed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }

    #[inline]
    pub unsafe fn process_block_is_main_thread(this: *mut Self, block: *mut TracedNodeBlock) {
        let saved_used_nodes_in_block = TracedNodeBlock::used(block);
        {
            let mut begin = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::begin(&raw mut begin, block);
            let mut end = rt::room!(NodeIteratorImpl);
            TracedNodeBlock::end(&raw mut end, block);
            while NodeIteratorImpl::ne(&raw const begin, &raw const end) {
                'next: {
                    let node = NodeIteratorImpl::deref(&raw mut begin);
                    if !TracedNode::is_weak(node) {
                        break 'next;
                    }
                    let should_reset: bool = rt::known((*this).should_reset_handle)(
                        ParallelWeakHandlesProcessor::heap(this as *const ParallelWeakHandlesProcessor<Self>),
                        rt::same_bytes(TracedNode::location(node)),
                    );
                    if should_reset {
                        let mut slot = TracedNode::location(node);
                        let node_cleared = true;
                        ((**((*this).handler as *const *const EmbedderRootsHandlerVtable)).reset_root)(
                            (*this).handler,
                            &raw mut slot as *const TracedReference<Value>,
                        );
                        if node_cleared {
                            // Mark as cleared due to weak semantics.
                            TracedNode::set_raw_object_non_atomic(node, TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE);
                        } else {
                            TracedNodeBlock::set_reprocessing(block, true);
                        }
                    } else {
                        TracedNode::set_weak(node, false);
                        if !(*this).visitor.is_null() {
                            RootVisitor::dyn_visit_root_pointer(
                                (*this).visitor,
                                Root::TracedHandles,
                                ptr::null(),
                                TracedNode::location(node),
                            );
                        }
                    }
                }
                NodeIteratorImpl::inc(&raw mut begin);
            }
        }
        TracedNodeBlock::set_locally_freed(
            block,
            saved_used_nodes_in_block.wrapping_sub(TracedNodeBlock::used(block)) as u16,
        );
    }
}

impl TracedHandles {
    /// Processes the weak objects that have been computed in
    /// `compute_weakness_for_young_objects()`.
    pub unsafe fn process_weak_young_objects(
        this: *mut Self,
        visitor: *mut RootVisitor,
        should_reset_handle: Option<unsafe fn(*mut Heap, usize) -> bool>,
    ) {
        if !Self::supports_clearing_weak_non_live_wrappers(this) {
            return;
        }
        let heap = Isolate::heap_mut((*this).isolate);
        // reset_root() below should not trigger allocations in CppGC.
        let cpp_heap = CppHeap::from(Heap::cpp_heap(heap));
        HeapBase::enter_disallow_gc_scope(cpp_heap as *mut HeapBase);
        HeapBase::enter_no_gc_scope(cpp_heap as *mut HeapBase);
        (*this).disable_block_handling_on_free = true;
        rt::local!(
            job = ClearWeaknessProcessor::construct(
                &raw mut (*this).young_blocks,
                (*this).num_young_blocks,
                heap,
                visitor,
                should_reset_handle
            )
        );
        ParallelWeakHandlesProcessor::<ClearWeaknessProcessor>::run(
            job as *mut ParallelWeakHandlesProcessor<ClearWeaknessProcessor>,
        );
        (*this).disable_block_handling_on_free = false;
        // Post processing on block level.
        let mut it = DoublyThreadedList::begin(&raw const (*this).young_blocks);
        while !DoublyThreadedListIterator::eq_2(&raw mut it, DoublyThreadedList::end(&raw const (*this).young_blocks)) {
            let block = DoublyThreadedListIterator::deref(&raw mut it);
            // Avoid iterator invalidation by incrementing iterator here before a block
            // is possible removed below.
            DoublyThreadedListIterator::post_inc(&raw mut it, 0);
            // Freeing a node will not make the block fuller, so is_full() should mean
            // that the block was already not usable before freeing.
            check_implies!(
                TracedNodeBlock::is_full(block),
                !DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block
                ),
                c"block->IsFull() implies !usable_blocks_.Contains(block)"
            );
            if !TracedNodeBlock::is_full(block) && !TracedNodeBlock::is_empty(block) {
                // A block is usable but may have been full before. Check if we need to
                // add it to the usable blocks.
                if !DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block,
                ) {
                    DoublyThreadedList::push_front::<TracedNodeBlockBaseListTraits<UsableListTraits>>(
                        &raw mut (*this).usable_blocks,
                        block,
                    );
                }
            } else if TracedNodeBlock::is_empty(block) {
                // A non-empty block got empty during freeing. The block must not require
                // reprocessing which would mean that at least one node was not yet freed.
                if DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::contains(
                    &raw const (*this).usable_blocks,
                    block,
                ) {
                    DoublyThreadedList::<*mut TracedNodeBlock, UsableListTraits>::remove::<
                        TracedNodeBlockBaseListTraits<UsableListTraits>,
                    >(block);
                }
                DoublyThreadedList::<*mut TracedNodeBlock, OverallListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<OverallListTraits>,
                >(block);
                DoublyThreadedList::<*mut TracedNodeBlock, YoungListTraits>::remove::<
                    TracedNodeBlockBaseListTraits<YoungListTraits>,
                >(block);
                (*this).num_young_blocks = (*this).num_young_blocks.wrapping_sub(1);
                vector::push_back_copy(&raw mut (*this).empty_blocks, block);
                (*this).num_blocks = (*this).num_blocks.wrapping_sub(1);
            }
            let v = TracedNodeBlock::consume_locally_freed(block) as usize;
            (*this).used_nodes = (*this).used_nodes.wrapping_sub(v);
            // Handle reprocessing of blocks because `TryReset()` was not able to reset
            // a node concurrently.
            if !TracedNodeBlock::needs_reprocessing(block) {
                continue;
            }
            TracedNodeBlock::set_reprocessing(block, false);
            // is_main_thread=
            ClearWeaknessProcessor::process_block_is_main_thread(job, block);
            // The nodes are fully freed and accounted but still reported as locally
            // freed as we reuse the processor.
            TracedNodeBlock::consume_locally_freed(block);
        }
        HeapBase::leave_no_gc_scope(cpp_heap as *mut HeapBase);
        HeapBase::leave_disallow_gc_scope(cpp_heap as *mut HeapBase);
    }
}
