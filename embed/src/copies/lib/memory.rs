// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h
// What libv8.so has in another form than src/copies/lib/memory.rs, or alone.

use super::*;
use crate::include::v8_maybe::NewWithZone;
use crate::src::heap::memory_pool::ConstructMove;

#[inline]
pub unsafe fn construct_at_with_stack_start_native_module_cache_key<T: Copy, U: Copy, V: Copy>(
    __location: *mut pair<T, U>,
    __u1: V,
    __u2: *mut U,
) -> *mut pair<T, U>
where
    T: NewWithZone<V, (), false, (), (), false>,
    U: ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    pair::<T, U>::construct_with_u1_2::<V>(__location, __u1, __u2);
    __location
}

#[inline]
pub unsafe fn __construct_at_native_module<T: Copy, _Args1: Copy, U: Copy>(
    __location: *mut pair<T, _Args1>,
    __args: U,
    __args_2: *mut _Args1,
) -> *mut pair<T, _Args1>
where
    T: NewWithZone<U, (), false, (), (), false>,
    _Args1: ConstructMove<*mut _Args1, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    construct_at_with_stack_start_native_module_cache_key::<T, _Args1, U>(__location, __args, __args_2)
}

unsafe extern "C" fn shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerVirtualAddressSpacePageAllocator,
) {
    SharedPtrPointerVirtualAddressSpacePageAllocator::__on_zero_shared_virtual_address_space_page_allocator(p0)
}

pub static SHARED_PTR_POINTER_VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableVirtualAddressSpacePageAllocator>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableVirtualAddressSpacePageAllocator {
        destroy: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_destroy,
        delete: shared_ptr_pointer_virtual_address_space_page_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_virtual_address_space_page_allocator_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8InspectorSessionImpl,
) {
    SharedPtrPointerV8InspectorSessionImpl::__on_zero_shared_v8_inspector_session_impl(p0)
}

pub static SHARED_PTR_POINTER_V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8InspectorSessionImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableV8InspectorSessionImpl {
        destroy: shared_ptr_pointer_v8_inspector_session_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_inspector_session_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_inspector_session_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_inspector_session_impl_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerV8StackTraceImpl,
) {
    SharedPtrPointerV8StackTraceImpl::__on_zero_shared_v8_stack_trace_impl(p0)
}

pub static SHARED_PTR_POINTER_V8_STACK_TRACE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableV8StackTraceImpl>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableV8StackTraceImpl {
        destroy: shared_ptr_pointer_v8_stack_trace_impl_vtable_destroy,
        delete: shared_ptr_pointer_v8_stack_trace_impl_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_v8_stack_trace_impl_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_v8_stack_trace_impl_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner>::__on_zero_shared_default_foreground_task_runner(p0)
}

pub static SHARED_PTR_EMPLACE_DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultForegroundTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultForegroundTaskRunner> {
        destroy: shared_ptr_emplace_default_foreground_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_foreground_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_foreground_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_foreground_task_runner_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner>::__on_zero_shared_default_worker_threads_task_runner(p0)
}

pub static SHARED_PTR_EMPLACE_DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<DefaultWorkerThreadsTaskRunner>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<DefaultWorkerThreadsTaskRunner> {
        destroy: shared_ptr_emplace_default_worker_threads_task_runner_vtable_destroy,
        delete: shared_ptr_emplace_default_worker_threads_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_default_worker_threads_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_default_worker_threads_task_runner_vtable___on_zero_shared_weak,
    },
},));

impl rt::Destroy
    for __temp_value<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __temp_value<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __temp_value::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::destroy_v8_inspector_session_inspectable(this)
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_context(
    __alloc: *mut allocator<pair<Global<Context>, *const i8>>,
    __first: *mut pair<Global<Context>, *const i8>,
    __last: *mut pair<Global<Context>, *const i8>,
    mut __result: *mut pair<Global<Context>, *const i8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseContextPair>);
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverseContextPair>,
            AllocatorDestroyRangeReverseContextPair,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseContextPair::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            AllocatorTraitsContext::construct_ref_5::<
                allocator<pair<Global<Context>, *const i8>>,
                pair<Global<Context>, *const i8>,
                *mut pair<Global<Context>, *const i8>,
                0,
            >(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverseContextPair>::__complete(&raw mut guard);
        __allocator_destroy_context(__alloc, __first, __last);
    }
}

impl rt::Destroy for unique_ptr<heap::Heap, default_delete<heap::Heap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<heap::Heap, default_delete<heap::Heap>>) {
        unique_ptr::<heap::Heap, default_delete<heap::Heap>>::destroy_heap(this)
    }
}

impl rt::Destroy for unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Visitor, default_delete<Visitor>>) {
        unique_ptr::<Visitor, default_delete<Visitor>>::destroy_visitor(this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>) {
        unique_ptr::<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>::destroy_concurrent_marking_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>) {
        unique_ptr::<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>>::destroy_concurrent_sweep_task(this)
    }
}

impl rt::Destroy for unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>) {
        unique_ptr::<VerificationVisitor, default_delete<VerificationVisitor>>::destroy_verification_visitor(this)
    }
}

impl rt::Destroy for unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>) {
        unique_ptr::<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>>::destroy_concurrent_marking_visitor(this)
    }
}

impl rt::Destroy for unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>) {
        unique_ptr::<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>>::destroy_gc_task(this)
    }
}

impl rt::Destroy for unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>) {
        unique_ptr::<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>>::destroy_incremental_marking_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>>) {
        unique_ptr::<IncrementalSweepTask, default_delete<IncrementalSweepTask>>::destroy_incremental_sweep_task(this)
    }
}

impl rt::Destroy for unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>) {
        unique_ptr::<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>::destroy_weak_callback_job_task(this)
    }
}

impl rt::Destroy for UniquePtrF64ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrF64ValueType) { UniquePtrF64ValueType::destroy_task(this) }
}

impl rt::Destroy for unique_ptr<AllocationProfile, default_delete<AllocationProfile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AllocationProfile, default_delete<AllocationProfile>>) {
        unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::destroy_allocation_profile(this)
    }
}

impl rt::Destroy for unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>) {
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy_array_buffer_allocator(this)
    }
}

impl rt::Destroy for unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>) {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::destroy_convertable_to_trace_format(this)
    }
}

impl rt::Destroy for unique_ptr<CppHeap, default_delete<CppHeap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppHeap, default_delete<CppHeap>>) {
        unique_ptr::<CppHeap, default_delete<CppHeap>>::destroy_cpp_heap(this)
    }
}

impl rt::Destroy for unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>,
    ) {
        unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::destroy_custom_space_statistics_receiver(this)
    }
}

impl rt::Destroy for unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>) {
        unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::destroy_discarded_samples_delegate(this)
    }
}

impl rt::Destroy for unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>) {
        unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::destroy_embedder_graph_node(this)
    }
}

impl rt::Destroy for unique_ptr<Extension, default_delete<Extension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Extension, default_delete<Extension>>) {
        unique_ptr::<Extension, default_delete<Extension>>::destroy_extension(this)
    }
}

impl rt::Destroy for unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IdleTask, default_delete<IdleTask>>) {
        unique_ptr::<IdleTask, default_delete<IdleTask>>::destroy_idle_task(this)
    }
}

impl rt::Destroy for unique_ptr<JobHandle, default_delete<JobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobHandle, default_delete<JobHandle>>) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(this)
    }
}

impl rt::Destroy for unique_ptr<JobTask, default_delete<JobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTask, default_delete<JobTask>>) {
        unique_ptr::<JobTask, default_delete<JobTask>>::destroy_job_task(this)
    }
}

impl rt::Destroy for unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>) {
        unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::destroy_measure_memory_delegate(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<Platform, default_delete<Platform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Platform, default_delete<Platform>>) {
        unique_ptr::<Platform, default_delete<Platform>>::destroy_platform(this)
    }
}

impl rt::Destroy for unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>) {
        unique_ptr::<ScopedBlockingCall, default_delete<ScopedBlockingCall>>::destroy_scoped_blocking_call(this)
    }
}

impl rt::Destroy for unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>) {
        unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::destroy_scoped_boostable_priority(this)
    }
}

impl rt::Destroy for unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>>) {
        unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::destroy_external_source_stream(this)
    }
}

impl rt::Destroy for unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>) {
        unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::destroy_external_source_stream_base(this)
    }
}

impl rt::Destroy for unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>,
    ) {
        unique_ptr::<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>>::destroy_flexible_external_source_stream(this)
    }
}

impl rt::Destroy for unique_ptr<Task, default_delete<Task>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Task, default_delete<Task>>) {
        unique_ptr::<Task, default_delete<Task>>::destroy_task(this)
    }
}

impl rt::Destroy for unique_ptr<TracingController, default_delete<TracingController>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracingController, default_delete<TracingController>>) {
        unique_ptr::<TracingController, default_delete<TracingController>>::destroy_tracing_controller(this)
    }
}

impl rt::Destroy for unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>) {
        unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::destroy_bounded_page_allocator(this)
    }
}

impl rt::Destroy for unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>,
    ) {
        unique_ptr::<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>::destroy_emulated_virtual_address_subspace(this)
    }
}

impl rt::Destroy for unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>,
    ) {
        unique_ptr::<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>>::destroy_page_allocator(this)
    }
}

impl rt::Destroy for unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>,
    ) {
        unique_ptr::<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>>::destroy_virtual_address_space_page_allocator(this)
    }
}

impl rt::Destroy
    for unique_ptr<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            CollectCustomSpaceStatisticsAtLastGCTask,
            default_delete<CollectCustomSpaceStatisticsAtLastGCTask>,
        >,
    ) {
        unique_ptr::<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>>::destroy_collect_custom_space_statistics_at_last_gc_task(this)
    }
}

impl rt::Destroy for unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>>) {
        unique_ptr::<JsonTraceValue, default_delete<JsonTraceValue>>::destroy_json_trace_value(this)
    }
}

impl rt::Destroy for unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>>) {
        unique_ptr::<ParallelClearingJob, default_delete<ParallelClearingJob>>::destroy_parallel_clearing_job(this)
    }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob) {
        UniquePtrParallelWeakHandlesProcessorJob::destroy_parallel_weak_handles_processor_job(this)
    }
}

impl rt::Destroy for UniquePtrParallelWeakHandlesProcessorJob_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParallelWeakHandlesProcessorJob_2) {
        UniquePtrParallelWeakHandlesProcessorJob_2::destroy_parallel_weak_handles_processor_job(this)
    }
}

impl rt::Destroy for unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>) {
        unique_ptr::<RunInterruptsTask, default_delete<RunInterruptsTask>>::destroy_run_interrupts_task(this)
    }
}

impl rt::Destroy for unique_ptr<SourceStream, default_delete<SourceStream>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SourceStream, default_delete<SourceStream>>) {
        unique_ptr::<SourceStream, default_delete<SourceStream>>::destroy_source_stream(this)
    }
}

impl rt::Destroy for unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>,
    ) {
        unique_ptr::<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>::destroy_unified_heap_verification_visitor(this)
    }
}

impl rt::Destroy for unique_ptr<SweepingJob, default_delete<SweepingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SweepingJob, default_delete<SweepingJob>>) {
        unique_ptr::<SweepingJob, default_delete<SweepingJob>>::destroy_sweeping_job(this)
    }
}

impl rt::Destroy for unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>) {
        unique_ptr::<JobTaskMajor, default_delete<JobTaskMajor>>::destroy_job_task_major(this)
    }
}

impl rt::Destroy for unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>) {
        unique_ptr::<JobTaskMinor, default_delete<JobTaskMinor>>::destroy_job_task_minor(this)
    }
}

impl rt::Destroy
    for unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>,
    ) {
        unique_ptr::<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>>::destroy_concurrent_unified_heap_marking_visitor(this)
    }
}

impl rt::Destroy for unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>,
    ) {
        unique_ptr::<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>::destroy_cpu_profile_max_samples_callback_task(this)
    }
}

impl rt::Destroy for unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>) {
        unique_ptr::<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>>::destroy_cpu_trace_mark_extension(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>) {
        unique_ptr::<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>>::destroy_externalize_string_extension(this)
    }
}

impl rt::Destroy for unique_ptr<GCExtension, default_delete<GCExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GCExtension, default_delete<GCExtension>>) {
        unique_ptr::<GCExtension, default_delete<GCExtension>>::destroy_gc_extension(this)
    }
}

impl rt::Destroy for unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
    ) {
        unique_ptr::<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>::destroy_job_task(this)
    }
}

impl rt::Destroy
    for unique_ptr<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            memory_measurement::MeasureMemoryDelegate,
            default_delete<memory_measurement::MeasureMemoryDelegate>,
        >,
    ) {
        unique_ptr::<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>>::destroy_measure_memory_delegate(this)
    }
}

impl rt::Destroy
    for unique_ptr<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            OptimizingCompileTaskExecutorCompileTask,
            default_delete<OptimizingCompileTaskExecutorCompileTask>,
        >,
    ) {
        unique_ptr::<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>>::destroy_compile_task(this)
    }
}

impl rt::Destroy for unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>>) {
        unique_ptr::<PageEvacuationJob, default_delete<PageEvacuationJob>>::destroy_page_evacuation_job(this)
    }
}

impl rt::Destroy for unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>>) {
        unique_ptr::<PointersUpdatingJob, default_delete<PointersUpdatingJob>>::destroy_pointers_updating_job(this)
    }
}

impl rt::Destroy for unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>,
    ) {
        unique_ptr::<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>>::destroy_job_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>>) {
        unique_ptr::<ScavengerJobTask, default_delete<ScavengerJobTask>>::destroy_scavenger_job_task(this)
    }
}

impl rt::Destroy for unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>>) {
        unique_ptr::<StatisticsExtension, default_delete<StatisticsExtension>>::destroy_statistics_extension(this)
    }
}

impl rt::Destroy for unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>>) {
        unique_ptr::<MajorSweeperJob, default_delete<MajorSweeperJob>>::destroy_major_sweeper_job(this)
    }
}

impl rt::Destroy for unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>>) {
        unique_ptr::<MinorSweeperJob, default_delete<MinorSweeperJob>>::destroy_minor_sweeper_job(this)
    }
}

impl rt::Destroy for unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>>) {
        unique_ptr::<TriggerFailureExtension, default_delete<TriggerFailureExtension>>::destroy_trigger_failure_extension(this)
    }
}

impl rt::Destroy for unique_ptr<JobDispatcher, default_delete<JobDispatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JobDispatcher, default_delete<JobDispatcher>>) {
        unique_ptr::<JobDispatcher, default_delete<JobDispatcher>>::destroy_job_dispatcher(this)
    }
}

impl rt::Destroy for unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>,
    ) {
        unique_ptr::<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>::destroy_job_task(this)
    }
}

impl rt::Destroy for unique_ptr<RecorderTask, default_delete<RecorderTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RecorderTask, default_delete<RecorderTask>>) {
        unique_ptr::<RecorderTask, default_delete<RecorderTask>>::destroy_recorder_task(this)
    }
}

impl rt::Destroy for unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>>) {
        unique_ptr::<BackgroundCompileJob, default_delete<BackgroundCompileJob>>::destroy_background_compile_job(this)
    }
}

impl rt::Destroy
    for unique_ptr<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>,
    ) {
        unique_ptr::<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>>::destroy_trigger_code_caching_after_timeout_task(this)
    }
}

impl rt::Destroy for unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>) {
        unique_ptr::<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>>::destroy_validate_functions_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>>) {
        unique_ptr::<WriteOutPGOTask, default_delete<WriteOutPGOTask>>::destroy_write_out_pgo_task(this)
    }
}

impl rt::Destroy for unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>>) {
        unique_ptr::<DeserializeCodeTask, default_delete<DeserializeCodeTask>>::destroy_deserialize_code_task(this)
    }
}

impl rt::Destroy for unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>,
    ) {
        unique_ptr::<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>>::destroy_validate_functions_streaming_job(this)
    }
}

impl rt::Destroy for unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>>) {
        unique_ptr::<DefaultJobHandle, default_delete<DefaultJobHandle>>::destroy_default_job_handle(this)
    }
}

impl rt::Destroy for unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>>) {
        unique_ptr::<DefaultJobWorker, default_delete<DefaultJobWorker>>::destroy_default_job_worker(this)
    }
}

impl rt::Destroy for unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>,
    ) {
        unique_ptr::<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>>::destroy_tracing_controller(this)
    }
}

impl rt::Destroy for unique_ptr<TracedValue, default_delete<TracedValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TracedValue, default_delete<TracedValue>>) {
        unique_ptr::<TracedValue, default_delete<TracedValue>>::destroy_traced_value(this)
    }
}

impl rt::Destroy for unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>) {
        unique_ptr::<EmptyStringBuffer, default_delete<EmptyStringBuffer>>::destroy_empty_string_buffer(this)
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>) {
        unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::destroy_heap_snapshot_progress(this)
    }
}

impl rt::Destroy for unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>>) {
        unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::destroy_inspectable_heap_object(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<StringBuffer16, default_delete<StringBuffer16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer16, default_delete<StringBuffer16>>) {
        unique_ptr::<StringBuffer16, default_delete<StringBuffer16>>::destroy_string_buffer16(this)
    }
}

impl rt::Destroy for unique_ptr<StringBuffer8, default_delete<StringBuffer8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer8, default_delete<StringBuffer8>>) {
        unique_ptr::<StringBuffer8, default_delete<StringBuffer8>>::destroy_string_buffer8(this)
    }
}

impl rt::Destroy for unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy_string_buffer(this)
    }
}

impl rt::Destroy for unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>,
    ) {
        unique_ptr::<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>>::destroy_gc_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>) {
        unique_ptr::<HeapSnapshotTask, default_delete<HeapSnapshotTask>>::destroy_heap_snapshot_task(this)
    }
}

impl rt::Destroy for unique_ptr<V8Inspector, default_delete<V8Inspector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8Inspector, default_delete<V8Inspector>>) {
        unique_ptr::<V8Inspector, default_delete<V8Inspector>>::destroy_v8_inspector(this)
    }
}

impl rt::Destroy for unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>) {
        unique_ptr::<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>>::destroy_terminate_task(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>) {
        unique_ptr::<V8InspectorSession, default_delete<V8InspectorSession>>::destroy_v8_inspector_session(this)
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::destroy_v8_inspector_session_inspectable(this)
    }
}

impl rt::Destroy for unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>) {
        unique_ptr::<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>>::destroy_v8_inspector_session_impl(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTrace, default_delete<V8StackTrace>>) {
        unique_ptr::<V8StackTrace, default_delete<V8StackTrace>>::destroy_v8_stack_trace(this)
    }
}

impl rt::Destroy for unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>) {
        unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::destroy_v8_stack_trace_impl(this)
    }
}

impl rt::Destroy for unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>) {
        unique_ptr::<SearchMatch, default_delete<SearchMatch>>::destroy_search_match(this)
    }
}

impl rt::Destroy for unique_ptr<Domain, default_delete<Domain>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Domain, default_delete<Domain>>) {
        unique_ptr::<Domain, default_delete<Domain>>::destroy_domain(this)
    }
}

#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: *mut ScriptStreamingData,
    isolate: *mut isolate::Isolate,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: *mut CompilationDetails,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::construct_with_streamed_data(
        p,
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: *mut isolate::Isolate,
    code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
) -> unique_ptr<JitLogger, default_delete<JitLogger>> {
    let p = rt::operator_new(size_of::<JitLogger>()) as *mut JitLogger;
    JitLogger::construct(p, isolate, code_event_handler);
    unique_ptr::with_p(p)
}
