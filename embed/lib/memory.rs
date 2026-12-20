//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/align.h, third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator.h, third_party/libc++/src/include/__memory/allocator_destructor.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/array_cookie.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/pointer_traits.h, third_party/libc++/src/include/__memory/shared_count.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/unique_temporary_buffer.h, third_party/libc++/src/include/__memory/valid_range.h
// What libv8.so has in another form than lib/memory.rs, or alone.

use super::*;
use crate::include::v8_platform::{
    ConvertableToTraceFormat, ConvertableToTraceFormatVtable, IdleTaskVtable, JobHandle, JobHandleVtable,
    JobTaskVtable, PageAllocator, PageAllocatorSharedMemoryVtable, PageAllocatorVtable, ScopedBlockingCall,
    ScopedBlockingCallVtable, ScopedBoostablePriority, ScopedBoostablePriorityVtable, TaskVtable, TracingController,
    VirtualAddressSpaceVtable,
};
use crate::lib::algorithm::{__rewrap_iter_2, __unwrap_iter_fn, __unwrap_range_fn, copy_fn};
use crate::lib::iterator::WrapIterFnPtr;
use crate::lib::new::{__libcpp_allocate_fn, __libcpp_deallocate_fn};
use crate::lib::utility::{PairFn_3, pair_2};
use crate::src::base::page_allocator;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, BoundedPageAllocatorVtable};
use crate::src::base::emulated_virtual_address_subspace::{
    EmulatedVirtualAddressSubspace, EmulatedVirtualAddressSubspaceVtable,
};
use crate::src::base::page_allocator::{SharedMemoryMappingVtable, SharedMemoryVtable};
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocatorVtable;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Debugger::SearchMatchVtable;
#[cfg(feature = "v8")]
use crate::gen_::include::inspector::Schema::DomainVtable;
#[cfg(feature = "v8")]
use crate::include::cppgc::custom_space::CustomSpaceBaseVtable;
#[cfg(feature = "v8")]
use crate::include::cppgc::heap::HeapVtable;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::{Visitor, VisitorVtable};
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing;
#[cfg(feature = "v8")]
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceBufferVtable, TraceWriter, TraceWriterVtable};
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBufferAllocator, ArrayBufferAllocatorVtable};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
use crate::include::v8_cppgc::{CppHeap, CppHeapVtable, CustomSpaceStatisticsReceiver, CustomSpaceStatisticsReceiverVtable};
#[cfg(feature = "v8")]
use crate::include::v8_extension::{Extension, ExtensionVtable};
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{
    StringBufferVtable, V8Inspector, V8InspectorSession, V8InspectorSessionInspectableVtable, V8InspectorSessionVtable,
    V8InspectorVtable, V8StackTrace, V8StackTraceVtable,
};
#[cfg(feature = "v8")]
use crate::include::v8_platform::{PlatformVtable, TracingControllerVtable};
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfile, AllocationProfileVtable, DiscardedSamplesDelegate, DiscardedSamplesDelegateVtable,
    EmbedderGraphNodeVtable,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{
    ExternalSourceStream, ExternalSourceStreamBase, ExternalSourceStreamBaseVtable, ExternalSourceStreamVtable,
    FlexibleExternalSourceStream, FlexibleExternalSourceStreamVtable,
};
#[cfg(feature = "v8")]
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegateVtable};
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::{JobDispatcher, JobDispatcherVtable};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_trace::{JsonTraceValue, JsonTraceValueVtable};
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{SourceStream, SourceStreamVtable};
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{
    LazyCompileDispatcherJobTask, LazyCompileDispatcherJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileTaskExecutorCompileTask, OptimizingCompileTaskExecutorCompileTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::extensions::cputracemark_extension::{CpuTraceMarkExtension, CpuTraceMarkExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::externalize_string_extension::{ExternalizeStringExtension, ExternalizeStringExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::gc_extension::{GCExtension, GCExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::statistics_extension::{StatisticsExtension, StatisticsExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::extensions::trigger_failure_extension::{TriggerFailureExtension, TriggerFailureExtensionVtable};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::ParallelWeakHandlesProcessorJobVtable;
#[cfg(feature = "v8")]
use crate::src::heap::memory_measurement;
#[cfg(feature = "v8")]
use crate::src::heap::array_buffer_sweeper::{SweepingJob, SweepingJobVtable};
#[cfg(feature = "v8")]
use crate::src::heap::concurrent_marking::{JobTaskMajor, JobTaskMajorVtable, JobTaskMinor, JobTaskMinorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarkingTask, ConcurrentMarkingTaskVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::gc_invoker::{GCInvokerImplGCTask, GCInvokerImplGCTaskVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marker::{
    IncrementalMarkingTask, IncrementalMarkingTaskVtable, WeakCallbackJobTask, WeakCallbackJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_verifier::{VerificationVisitor, VerificationVisitorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::marking_visitor::{ConcurrentMarkingVisitor, ConcurrentMarkingVisitorVtable};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{
    ConcurrentSweepTask, ConcurrentSweepTaskVtable, IncrementalSweepTask, IncrementalSweepTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::{
    CollectCustomSpaceStatisticsAtLastGCTask, CollectCustomSpaceStatisticsAtLastGCTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::{
    UnifiedHeapVerificationVisitor, UnifiedHeapVerificationVisitorVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::{
    ConcurrentUnifiedHeapMarkingVisitor, ConcurrentUnifiedHeapMarkingVisitorVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{
    GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData, GCCallbacksInSafepointGCType,
};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{
    PageEvacuationJob, PageEvacuationJobVtable, ParallelClearingJob, ParallelClearingJobVtable, PointersUpdatingJob,
    PointersUpdatingJobVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::{
    QuarantinedPageSweeperJobTask, QuarantinedPageSweeperJobTaskVtable, ScavengerJobTask, ScavengerJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{MajorSweeperJob, MajorSweeperJobVtable, MinorSweeperJob, MinorSweeperJobVtable};
#[cfg(feature = "v8")]
use crate::src::inspector::string_util::{
    EmptyStringBuffer, EmptyStringBufferVtable, StringBuffer16, StringBuffer16Vtable, StringBuffer8,
    StringBuffer8Vtable,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    HeapSnapshotProgress, HeapSnapshotProgressVtable, HeapSnapshotTask, HeapSnapshotTaskVtable, InspectableHeapObject,
    InspectableHeapObjectVtable, V8HeapProfilerAgentImplGCTask, V8HeapProfilerAgentImplGCTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_impl::{EvaluateScopeTerminateTask, EvaluateScopeTerminateTaskVtable};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImplVtable;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerVtable;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_job::{
    DefaultJobHandle, DefaultJobHandleVtable, DefaultJobWorker, DefaultJobWorkerVtable,
};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerVtable;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::{RecorderTask, RecorderTaskVtable};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_concurrent_dispatcher::{
    MaglevConcurrentDispatcherJobTask, MaglevConcurrentDispatcherJobTaskVtable,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfileMaxSamplesCallbackTask, CpuProfileMaxSamplesCallbackTaskVtable};
#[cfg(feature = "v8")]
use crate::src::profiler::tracing_cpu_profiler::{
    RunInterruptsTask, RunInterruptsTaskVtable, TracingCpuProfilerImpl, TracingCpuProfilerImplVtable,
};
#[cfg(feature = "v8")]
use crate::src::tracing::traced_value::{TracedValue, TracedValueVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{
    BackgroundCompileJob, BackgroundCompileJobVtable, TriggerCodeCachingAfterTimeoutTask,
    TriggerCodeCachingAfterTimeoutTaskVtable, ValidateFunctionsStreamingJob, ValidateFunctionsStreamingJobVtable,
};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::{ValidateFunctionsTask, ValidateFunctionsTaskVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::module_instantiate::{WriteOutPGOTask, WriteOutPGOTaskVtable};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::{DeserializeCodeTask, DeserializeCodeTaskVtable};

pub type AllocationResultFn = __allocation_result<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResultFnPtr {
    pub ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    pub count: usize,
}

impl AllocationResultFnPtr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

#[inline]
pub unsafe fn __allocate_at_least_mut_fn(
    __alloc: *mut allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __n: usize,
) -> AllocationResultFnPtr {
    AllocationResultFnPtr::new(allocator::<Option<unsafe extern "C" fn(*mut Isolate)>>::allocate_fn(__alloc, __n), __n)
}

pub type AllocatorFnPair = allocator<
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut EmbedderGraph, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl allocator<Option<unsafe extern "C" fn(*mut Isolate)>> {
    #[inline]
    pub unsafe fn allocate_fn(this: *mut Self, __n: usize) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
        if __n > allocator_traits::<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>>::max_size_fn(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_fn(__n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>())
    }

    #[inline]
    pub unsafe fn deallocate_fn(this: *mut Self, __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>, __n: usize) {
        __libcpp_deallocate_fn(__p, __n, align_of::<Option<unsafe extern "C" fn(*mut Isolate)>>());
    }
}

pub type AllocatorDestructorFn = __allocator_destructor<
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type AllocatorTraitsStringPair =
    allocator_traits<allocator<pair<crate::lib::string::string, pair_2<Option<unsafe extern "C" fn()>>>>>;

pub type AllocatorTraitsFnPtr = allocator_traits<
    allocator<*mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
>;

pub type AllocatorTraitsFnPair_2 =
    allocator_traits<allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>>;

impl<T: Copy> allocator_traits<allocator<T>> {
    #[inline]
    pub unsafe fn construct_allocator_tuple_pair_3_2<U: Copy, V: Copy, _Args2: Copy, W: Copy, X: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, V>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut U>,
        __args_3: _Args2,
    ) where
        pair<U, V>: NewPiecewiseConstructTString<U, _Args2, *mut U, *mut W, *mut X>,
    {
        __construct_at_piecewise_construct_t_tuple_tuple::<U, V, _Args2, W, X>(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn destroy_pair_6_2<U: Copy>(
        p1: allocator<T>,
        __p: *mut pair<U, unique_ptr<Task, default_delete<Task>>>,
    ) {
        __destroy_at_pair_6_2::<U>(__p);
    }
}

impl allocator_traits<allocator<Option<unsafe extern "C" fn(*mut Isolate)>>> {
    #[inline]
    pub unsafe fn deallocate_fn(
        __a: *mut allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __n: usize,
    ) {
        allocator::<Option<unsafe extern "C" fn(*mut Isolate)>>::deallocate_fn(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn construct_fn_allocator(
        p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
        __p: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
        __args: Option<unsafe extern "C" fn(*mut Isolate)>,
    ) {
        __construct_at_fn(__p, __args);
    }

    #[inline]
    pub unsafe fn max_size_fn(p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>) -> usize {
        usize::MAX / size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>()
    }
}

impl allocator_traits<allocator<GCCallbacksCallbackData>> {
    #[inline]
    pub unsafe fn construct_0_callback_data(
        p1: allocator<GCCallbacksCallbackData>,
        __p: *mut GCCallbacksCallbackData,
        __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        __args_2: *mut Isolate,
        __args_3: GCType,
        __args_4: *mut rt::c_void,
    ) {
        __construct_at_fn_ref_isolate(__p, __args, __args_2, __args_3, __args_4);
    }
}

impl allocator_traits<allocator<GCCallbacksInSafepointCallbackData>> {
    #[inline]
    pub unsafe fn construct_callback_data(
        p1: allocator<GCCallbacksInSafepointCallbackData>,
        __p: *mut GCCallbacksInSafepointCallbackData,
        __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        __args_2: *mut rt::c_void,
        __args_3: GCCallbacksInSafepointGCType,
    ) {
        __construct_at_fn_ref_void(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<ManagedData>> {
    #[inline]
    pub unsafe fn construct_managed_data(
        p1: allocator<ManagedData>,
        __p: *mut ManagedData,
        __args: *mut rt::c_void,
        __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        __construct_at_void(__p, __args, __args_2);
    }
}

impl AllocatorTraitsCustomSpaceBase {
    #[inline]
    pub unsafe fn destroy_custom_space_base(
        p1: allocator<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
        __p: *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>,
    ) {
        __destroy_at_custom_space_base(__p);
    }
}

impl AllocatorTraitsEmbedderGraphNode {
    #[inline]
    pub unsafe fn destroy_embedder_graph_node(
        p1: allocator<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>,
        __p: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
    ) {
        __destroy_at_embedder_graph_node(__p);
    }
}

impl AllocatorTraitsIdleTask {
    #[inline]
    pub unsafe fn destroy_idle_task(
        p1: allocator<unique_ptr<IdleTask, default_delete<IdleTask>>>,
        __p: *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    ) {
        __destroy_at_idle_task(__p);
    }
}

impl AllocatorTraitsTask {
    #[inline]
    pub unsafe fn destroy_task(
        p1: allocator<unique_ptr<Task, default_delete<Task>>>,
        __p: *mut unique_ptr<Task, default_delete<Task>>,
    ) {
        __destroy_at_task(__p);
    }
}

impl AllocatorTraitsV8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn destroy_v8_inspector_session_inspectable(
        p1: allocator<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>,
        __p: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        __destroy_at_v8_inspector_session_inspectable(__p);
    }
}

impl AllocatorTraitsSearchMatch {
    #[inline]
    pub unsafe fn destroy_search_match(
        p1: allocator<unique_ptr<SearchMatch, default_delete<SearchMatch>>>,
        __p: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>,
    ) {
        __destroy_at_search_match(__p);
    }
}

impl AllocatorTraitsDomain {
    #[inline]
    pub unsafe fn destroy_domain(
        p1: allocator<unique_ptr<Domain, default_delete<Domain>>>,
        __p: *mut unique_ptr<Domain, default_delete<Domain>>,
    ) {
        __destroy_at_domain(__p);
    }
}

impl allocator_traits<allocator<DefaultForegroundTaskRunner>> {
    #[inline]
    pub unsafe fn destroy_default_foreground_task_runner(
        p1: allocator<DefaultForegroundTaskRunner>,
        __p: *mut DefaultForegroundTaskRunner,
    ) {
        __destroy_at_default_foreground_task_runner(__p);
    }
}

impl allocator_traits<allocator<DefaultWorkerThreadsTaskRunner>> {
    #[inline]
    pub unsafe fn destroy_default_worker_threads_task_runner(
        p1: allocator<DefaultWorkerThreadsTaskRunner>,
        __p: *mut DefaultWorkerThreadsTaskRunner,
    ) {
        __destroy_at_default_worker_threads_task_runner(__p);
    }
}

#[inline]
pub unsafe fn construct_at_hash_value_type_zone_allocator<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __hash: usize,
    __na: *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    __args: *mut pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>
where
    pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    __hash_node::<__hash_value_type<T, U>, pair<T, U>>::construct_hash_value_type_zone_allocator(
        __location, __hash, __na, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_usize_2(
    __location: *mut HashNodeContext,
    __hash: usize,
    __na: allocator<HashNodeContext>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut usize>,
    __args_3: tuple_2<*mut *mut Isolate, *mut Local<Context>>,
) -> *mut HashNodeContext {
    HashNodeContext::construct_context(__location, __hash, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_value_type_move_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __tree_node<__value_type<T, U>, pair<T, U>>,
    __na: V,
    __args: *mut pair<T, U>,
) -> *mut __tree_node<__value_type<T, U>, pair<T, U>>
where
    pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    __tree_node::<__value_type<T, U>, pair<T, U>>::construct_ref_pair_2::<V, W>(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_fn(
    __location: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    value: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    rt::new_at(__location, value)
}

pub trait ConstructWithInPlaceIndexT_2<const N: usize, T>: Sized {
    unsafe fn construct(this: *mut Self, p1: in_place_index_t<N>, __args: *mut T);
}

rt::forward!(*mut HashNodeValue as ConstructAtSimd128ReplaceLaneOp<usize, allocator<HashNodeValue>, piecewise_construct_t, tuple_1<*const i32>, tuple_0, ()>: construct_at(__location: Self, __hash: usize, __na: allocator<HashNodeValue>, __args: piecewise_construct_t, __args_2: tuple_1<*const i32>, __args_3: tuple_0) -> Self = construct_at_hash_value_type_tuple::<i32, Global<Value>, allocator<HashNodeValue>, tuple_1<*const i32>, tuple_0, allocator<HashNodeValue>, tuple_0, *const i32>);

#[inline]
pub unsafe fn __construct_at_i32_zone_allocator<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __args: i32,
    __args_2: *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    __args_3: *mut pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>
where
    pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    construct_at_hash_value_type_zone_allocator::<T, U>(__location, __args as usize, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_usize_zone_allocator<T: Copy, U: Copy>(
    __location: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    __args: usize,
    __args_2: *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    __args_3: *mut pair<T, U>,
) -> *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>
where
    pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    construct_at_hash_value_type_zone_allocator::<T, U>(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_i32_usize(
    __location: *mut HashNodeContext,
    __args: i32,
    __args_2: allocator<HashNodeContext>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1_2<*mut usize>,
    __args_5: tuple_2<*mut *mut Isolate, *mut Local<Context>>,
) -> *mut HashNodeContext {
    construct_at_usize_2(__location, __args as usize, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_usize_usize_hash_value_type(
    __location: *mut HashNodeContext,
    __args: usize,
    __args_2: allocator<HashNodeContext>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1_2<*mut usize>,
    __args_5: tuple_2<*mut *mut Isolate, *mut Local<Context>>,
) -> *mut HashNodeContext {
    construct_at_usize_2(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_ref_value_type_pair_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __location: *mut __tree_node<__value_type<T, U>, pair<T, U>>,
    __args: V,
    __args_2: *mut pair<T, U>,
) -> *mut __tree_node<__value_type<T, U>, pair<T, U>>
where
    pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    construct_at_value_type_move_ref_2::<T, U, V, W>(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t_tuple_tuple<T: Copy, U: Copy, _Args2: Copy, V: Copy, W: Copy>(
    __location: *mut pair<T, U>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut T>,
    __args_3: _Args2,
) -> *mut pair<T, U>
where
    pair<T, U>: NewPiecewiseConstructTString<T, _Args2, *mut T, *mut V, *mut W>,
{
    construct_at::<pair<T, U>>(__location, pair::<T, U>::with_pc_2::<_Args2, V, W>(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __construct_at_fn_ref_isolate(
    __location: *mut GCCallbacksCallbackData,
    __args: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    __args_2: *mut Isolate,
    __args_3: GCType,
    __args_4: *mut rt::c_void,
) -> *mut GCCallbacksCallbackData {
    construct_at::<GCCallbacksCallbackData>(
        __location,
        GCCallbacksCallbackData::new(__args, __args_2, __args_3, __args_4),
    )
}

#[inline]
pub unsafe fn __construct_at_fn_ref_void(
    __location: *mut GCCallbacksInSafepointCallbackData,
    __args: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    __args_2: *mut rt::c_void,
    __args_3: GCCallbacksInSafepointGCType,
) -> *mut GCCallbacksInSafepointCallbackData {
    construct_at::<GCCallbacksInSafepointCallbackData>(
        __location,
        GCCallbacksInSafepointCallbackData::new(__args, __args_2, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_fn(
    __location: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __args: Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    construct_at_fn(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_void(
    __location: *mut ManagedData,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> *mut ManagedData {
    construct_at::<ManagedData>(__location, ManagedData::new(__args, __args_2))
}

rt::forward!(*mut PairNativeModuleCacheKeyConst as ConstructAt<*const NativeModuleCacheKey, *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, *const NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>>: __construct_at(__location: Self, __args: *const NativeModuleCacheKey, __args_2: *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>) -> Self = __construct_at_native_module::<NativeModuleCacheKey, optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, *const NativeModuleCacheKey>);

#[inline]
pub unsafe fn __destroy_at_pair_6_2<T: Copy>(__loc: *mut pair<T, unique_ptr<Task, default_delete<Task>>>) {
    pair::<T, unique_ptr<Task, default_delete<Task>>>::destroy_6_2(__loc);
}

#[inline]
pub unsafe fn __destroy_at_custom_space_base(__loc: *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>) {
    unique_ptr::<CustomSpaceBase, default_delete<CustomSpaceBase>>::destroy_custom_space_base(__loc);
}

#[inline]
pub unsafe fn __destroy_at_embedder_graph_node(
    __loc: *mut unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>,
) {
    unique_ptr::<EmbedderGraphNode, default_delete<EmbedderGraphNode>>::destroy_embedder_graph_node(__loc);
}

#[inline]
pub unsafe fn __destroy_at_idle_task(__loc: *mut unique_ptr<IdleTask, default_delete<IdleTask>>) {
    unique_ptr::<IdleTask, default_delete<IdleTask>>::destroy_idle_task(__loc);
}

#[inline]
pub unsafe fn __destroy_at_task(__loc: *mut unique_ptr<Task, default_delete<Task>>) {
    unique_ptr::<Task, default_delete<Task>>::destroy_task(__loc);
}

#[inline]
pub unsafe fn __destroy_at_v8_inspector_session_inspectable(
    __loc: *mut unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
) {
    unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::destroy_v8_inspector_session_inspectable(__loc);
}

#[inline]
pub unsafe fn __destroy_at_search_match(__loc: *mut unique_ptr<SearchMatch, default_delete<SearchMatch>>) {
    unique_ptr::<SearchMatch, default_delete<SearchMatch>>::destroy_search_match(__loc);
}

#[inline]
pub unsafe fn __destroy_at_domain(__loc: *mut unique_ptr<Domain, default_delete<Domain>>) {
    unique_ptr::<Domain, default_delete<Domain>>::destroy_domain(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_foreground_task_runner(__loc: *mut DefaultForegroundTaskRunner) {
    ((**(__loc as *const *const DefaultForegroundTaskRunnerVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_default_worker_threads_task_runner(__loc: *mut DefaultWorkerThreadsTaskRunner) {
    ((**(__loc as *const *const DefaultWorkerThreadsTaskRunnerVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __to_address_fn(
    __p: WrapIterFnPtr<*mut Option<unsafe extern "C" fn(*mut Isolate)>>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    __p.arrow()
}

impl SharedPtrPointerVirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn __on_zero_shared_virtual_address_space_page_allocator(this: *mut Self) {
        default_delete::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
            .call_virtual_address_space_page_allocator((*this).__ptr);
    }
}

impl SharedPtrPointerV8InspectorSessionImpl {
    #[inline]
    pub unsafe fn __on_zero_shared_v8_inspector_session_impl(this: *mut Self) {
        default_delete::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_v8_inspector_session_impl((*this).__ptr);
    }
}

impl SharedPtrPointerV8StackTraceImpl {
    #[inline]
    pub unsafe fn __on_zero_shared_v8_stack_trace_impl(this: *mut Self) {
        default_delete::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_v8_stack_trace_impl((*this).__ptr);
    }
}

impl __shared_ptr_emplace<DefaultForegroundTaskRunner> {
    #[inline]
    pub unsafe fn __on_zero_shared_default_foreground_task_runner(this: *mut Self) {
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::destroy_default_foreground_task_runner(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner> {
    #[inline]
    pub unsafe fn __on_zero_shared_default_worker_threads_task_runner(this: *mut Self) {
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::destroy_default_worker_threads_task_runner(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

pub unsafe fn __allocate_shared_impl_fn(
    __alloc: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    rt::object!(guard = AllocationGuardManagedData::construct_allocator_2(__alloc, 1));
    __shared_ptr_emplace::<ManagedData>::construct(AllocationGuardManagedData::__get(guard), __alloc, __args, __args_2);
    let control_block = AllocationGuardManagedData::__release_ptr(guard);
    <shared_ptr<ManagedData>>::__create_with_control_block(
        __shared_ptr_emplace::<ManagedData>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_managed_data(
    __a: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    __allocate_shared_impl_fn(__a, __args, __args_2)
}

pub unsafe fn make_shared_void(
    __args: *mut rt::c_void,
    __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData> {
    allocate_shared_managed_data(rt::zeroed!(allocator<ManagedData>), __args, __args_2)
}

impl __temp_value<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>> {
    #[inline]
    pub unsafe fn destroy_v8_inspector_session_inspectable(this: *mut Self) {
        AllocatorTraitsV8InspectorSessionInspectable::destroy_v8_inspector_session_inspectable(
            *(*this).__a,
            Self::__addr(this),
        );
    }
}

pub type AllocatorDestroyRangeReverseFn = AllocatorDestroyRangeReverse<
    allocator<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>,
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0_fn(
    p1: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __first2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    copy_fn(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_fn(
    __alloc: allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __last1: *const Option<unsafe extern "C" fn(*mut Isolate)>,
    __first2: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) -> *mut Option<unsafe extern "C" fn(*mut Isolate)> {
    let unwrapped_range = __unwrap_range_fn::<*const Option<unsafe extern "C" fn(*mut Isolate)>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0_fn(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_fn::<*mut Option<unsafe extern "C" fn(*mut Isolate)>>(__first2),
    );
    __rewrap_iter_2::<*mut Option<unsafe extern "C" fn(*mut Isolate)>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator<T: Copy>(
    __alloc: *mut allocator<T>,
    __first: *mut T,
    __last: *mut T,
    mut __result: *mut T,
) where
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut T, (), false, (), (), false>,
{
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room::<__exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>>();
        __make_exception_guard::<
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>,
            AllocatorDestroyRangeReverse<allocator<T>, *mut T>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<T>, *mut T>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<T>>::construct::<T, *mut T, (), false, (), (), false>(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<AllocatorDestroyRangeReverse<allocator<T>, *mut T>>::__complete(
            &raw mut guard,
        );
        __allocator_destroy::<T, ()>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fn(
    __alloc: *mut allocator<Option<unsafe extern "C" fn(*mut Isolate)>>,
    __first: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __result: *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __result as *mut rt::c_void,
        __first as *const rt::c_void,
        size_of::<Option<unsafe extern "C" fn(*mut Isolate)>>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

impl default_delete<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call_custom_space_base(self, __ptr: *mut CustomSpaceBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<heap::Heap> {
    #[inline]
    pub unsafe fn call_heap(self, __ptr: *mut heap::Heap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Visitor> {
    #[inline]
    pub unsafe fn call_visitor(self, __ptr: *mut Visitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call_concurrent_marking_task(self, __ptr: *mut ConcurrentMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call_concurrent_sweep_task(self, __ptr: *mut ConcurrentSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VerificationVisitor> {
    #[inline]
    pub unsafe fn call_verification_visitor(self, __ptr: *mut VerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_marking_visitor(self, __ptr: *mut ConcurrentMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCInvokerImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut GCInvokerImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCInvokerImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call_incremental_marking_task(self, __ptr: *mut IncrementalMarkingTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalMarkingTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call_incremental_sweep_task(self, __ptr: *mut IncrementalSweepTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementalSweepTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call_weak_callback_job_task(self, __ptr: *mut WeakCallbackJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WeakCallbackJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AllocationProfile> {
    #[inline]
    pub unsafe fn call_allocation_profile(self, __ptr: *mut AllocationProfile) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AllocationProfileVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ArrayBufferAllocator> {
    #[inline]
    pub unsafe fn call_array_buffer_allocator(self, __ptr: *mut ArrayBufferAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ArrayBufferAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call_convertable_to_trace_format(self, __ptr: *mut ConvertableToTraceFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConvertableToTraceFormatVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CppHeap> {
    #[inline]
    pub unsafe fn call_cpp_heap(self, __ptr: *mut CppHeap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppHeapVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call_custom_space_statistics_receiver(self, __ptr: *mut CustomSpaceStatisticsReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CustomSpaceStatisticsReceiverVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call_discarded_samples_delegate(self, __ptr: *mut DiscardedSamplesDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmbedderGraphNode> {
    #[inline]
    pub unsafe fn call_embedder_graph_node(self, __ptr: *mut EmbedderGraphNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Extension> {
    #[inline]
    pub unsafe fn call_extension(self, __ptr: *mut Extension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IdleTask> {
    #[inline]
    pub unsafe fn call_idle_task(self, __ptr: *mut IdleTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdleTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobHandle> {
    #[inline]
    pub unsafe fn call_job_handle(self, __ptr: *mut JobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut JobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageAllocatorSharedMemory> {
    #[inline]
    pub unsafe fn call_shared_memory(self, __ptr: *mut PageAllocatorSharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocatorSharedMemoryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Platform> {
    #[inline]
    pub unsafe fn call_platform(self, __ptr: *mut Platform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call_scoped_blocking_call(self, __ptr: *mut ScopedBlockingCall) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBlockingCallVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call_scoped_boostable_priority(self, __ptr: *mut ScopedBoostablePriority) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScopedBoostablePriorityVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStream> {
    #[inline]
    pub unsafe fn call_external_source_stream(self, __ptr: *mut ExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call_external_source_stream_base(self, __ptr: *mut ExternalSourceStreamBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalSourceStreamBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call_flexible_external_source_stream(self, __ptr: *mut FlexibleExternalSourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FlexibleExternalSourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Task> {
    #[inline]
    pub unsafe fn call_task(self, __ptr: *mut Task) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VirtualAddressSpace> {
    #[inline]
    pub unsafe fn call_virtual_address_space(self, __ptr: *mut VirtualAddressSpace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call_bounded_page_allocator(self, __ptr: *mut BoundedPageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BoundedPageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call_emulated_virtual_address_subspace(self, __ptr: *mut EmulatedVirtualAddressSubspace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmulatedVirtualAddressSubspaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn call_page_allocator(self, __ptr: *mut page_allocator::PageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const page_allocator::PageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedMemory> {
    #[inline]
    pub unsafe fn call_shared_memory(self, __ptr: *mut SharedMemory) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemoryVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SharedMemoryMapping> {
    #[inline]
    pub unsafe fn call_shared_memory_mapping(self, __ptr: *mut SharedMemoryMapping) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SharedMemoryMappingVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call_virtual_address_space_page_allocator(self, __ptr: *mut VirtualAddressSpacePageAllocator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VirtualAddressSpacePageAllocatorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call_collect_custom_space_statistics_at_last_gc_task(
        self,
        __ptr: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CollectCustomSpaceStatisticsAtLastGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JsonTraceValue> {
    #[inline]
    pub unsafe fn call_json_trace_value(self, __ptr: *mut JsonTraceValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JsonTraceValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call_parallel_clearing_job(self, __ptr: *mut ParallelClearingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelClearingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call_parallel_weak_handles_processor_job(
        self,
        __ptr: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelWeakHandlesProcessorJobVtable<ClearWeaknessProcessor>)).delete)(__ptr);
        }
    }
}

impl default_delete<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> {
    #[inline]
    pub unsafe fn call_parallel_weak_handles_processor_job(
        self,
        __ptr: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParallelWeakHandlesProcessorJobVtable<ComputeWeaknessProcessor>)).delete)(
                __ptr,
            );
        }
    }
}

impl default_delete<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call_run_interrupts_task(self, __ptr: *mut RunInterruptsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RunInterruptsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SourceStream> {
    #[inline]
    pub unsafe fn call_source_stream(self, __ptr: *mut SourceStream) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SourceStreamVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call_unified_heap_verification_visitor(self, __ptr: *mut UnifiedHeapVerificationVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnifiedHeapVerificationVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SweepingJob> {
    #[inline]
    pub unsafe fn call_sweeping_job(self, __ptr: *mut SweepingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SweepingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMajor> {
    #[inline]
    pub unsafe fn call_job_task_major(self, __ptr: *mut JobTaskMajor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMajorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobTaskMinor> {
    #[inline]
    pub unsafe fn call_job_task_minor(self, __ptr: *mut JobTaskMinor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobTaskMinorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call_concurrent_unified_heap_marking_visitor(self, __ptr: *mut ConcurrentUnifiedHeapMarkingVisitor) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConcurrentUnifiedHeapMarkingVisitorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call_cpu_profile_max_samples_callback_task(self, __ptr: *mut CpuProfileMaxSamplesCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuProfileMaxSamplesCallbackTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call_cpu_trace_mark_extension(self, __ptr: *mut CpuTraceMarkExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CpuTraceMarkExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call_externalize_string_extension(self, __ptr: *mut ExternalizeStringExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalizeStringExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GCExtension> {
    #[inline]
    pub unsafe fn call_gc_extension(self, __ptr: *mut GCExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GCExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LazyCompileDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut LazyCompileDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LazyCompileDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call_measure_memory_delegate(self, __ptr: *mut memory_measurement::MeasureMemoryDelegate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const memory_measurement::MeasureMemoryDelegateVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<OptimizingCompileTaskExecutorCompileTask> {
    #[inline]
    pub unsafe fn call_compile_task(self, __ptr: *mut OptimizingCompileTaskExecutorCompileTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const OptimizingCompileTaskExecutorCompileTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call_page_evacuation_job(self, __ptr: *mut PageEvacuationJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PageEvacuationJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call_pointers_updating_job(self, __ptr: *mut PointersUpdatingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PointersUpdatingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<QuarantinedPageSweeperJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut QuarantinedPageSweeperJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const QuarantinedPageSweeperJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call_scavenger_job_task(self, __ptr: *mut ScavengerJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ScavengerJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StatisticsExtension> {
    #[inline]
    pub unsafe fn call_statistics_extension(self, __ptr: *mut StatisticsExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatisticsExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MajorSweeperJob> {
    #[inline]
    pub unsafe fn call_major_sweeper_job(self, __ptr: *mut MajorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MajorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MinorSweeperJob> {
    #[inline]
    pub unsafe fn call_minor_sweeper_job(self, __ptr: *mut MinorSweeperJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MinorSweeperJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call_tracing_cpu_profiler_impl(self, __ptr: *mut TracingCpuProfilerImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracingCpuProfilerImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call_trigger_failure_extension(self, __ptr: *mut TriggerFailureExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerFailureExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<JobDispatcher> {
    #[inline]
    pub unsafe fn call_job_dispatcher(self, __ptr: *mut JobDispatcher) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const JobDispatcherVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MaglevConcurrentDispatcherJobTask> {
    #[inline]
    pub unsafe fn call_job_task(self, __ptr: *mut MaglevConcurrentDispatcherJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MaglevConcurrentDispatcherJobTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RecorderTask> {
    #[inline]
    pub unsafe fn call_recorder_task(self, __ptr: *mut RecorderTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RecorderTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call_background_compile_job(self, __ptr: *mut BackgroundCompileJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BackgroundCompileJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call_trigger_code_caching_after_timeout_task(self, __ptr: *mut TriggerCodeCachingAfterTimeoutTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TriggerCodeCachingAfterTimeoutTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call_validate_functions_task(self, __ptr: *mut ValidateFunctionsTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call_write_out_pgo_task(self, __ptr: *mut WriteOutPGOTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WriteOutPGOTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call_deserialize_code_task(self, __ptr: *mut DeserializeCodeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeserializeCodeTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_validate_functions_streaming_job(self, __ptr: *mut ValidateFunctionsStreamingJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ValidateFunctionsStreamingJobVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_default_job_handle(self, __ptr: *mut DefaultJobHandle) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobHandleVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_default_job_worker(self, __ptr: *mut DefaultJobWorker) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DefaultJobWorkerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceBuffer> {
    #[inline]
    pub unsafe fn call_trace_buffer(self, __ptr: *mut TraceBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TraceWriter> {
    #[inline]
    pub unsafe fn call_trace_writer(self, __ptr: *mut TraceWriter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TraceWriterVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: *mut v8_tracing::TracingController) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const v8_tracing::TracingControllerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TracedValue> {
    #[inline]
    pub unsafe fn call_traced_value(self, __ptr: *mut TracedValue) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TracedValueVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_empty_string_buffer(self, __ptr: *mut EmptyStringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmptyStringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_heap_snapshot_progress(self, __ptr: *mut HeapSnapshotProgress) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotProgressVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_inspectable_heap_object(self, __ptr: *mut InspectableHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InspectableHeapObjectVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer16> {
    #[inline]
    pub unsafe fn call_string_buffer16(self, __ptr: *mut StringBuffer16) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer16Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer8> {
    #[inline]
    pub unsafe fn call_string_buffer8(self, __ptr: *mut StringBuffer8) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBuffer8Vtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringBuffer> {
    #[inline]
    pub unsafe fn call_string_buffer(self, __ptr: *mut StringBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringBufferVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8HeapProfilerAgentImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: *mut V8HeapProfilerAgentImplGCTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8HeapProfilerAgentImplGCTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_heap_snapshot_task(self, __ptr: *mut HeapSnapshotTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const HeapSnapshotTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8Inspector> {
    #[inline]
    pub unsafe fn call_v8_inspector(self, __ptr: *mut V8Inspector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<EvaluateScopeTerminateTask> {
    #[inline]
    pub unsafe fn call_terminate_task(self, __ptr: *mut EvaluateScopeTerminateTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EvaluateScopeTerminateTaskVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionInspectable> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(self, __ptr: *mut V8InspectorSessionInspectable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionInspectableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_v8_inspector_session(self, __ptr: *mut V8InspectorSession) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_impl(self, __ptr: *mut V8InspectorSessionImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8InspectorSessionImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTrace> {
    #[inline]
    pub unsafe fn call_v8_stack_trace(self, __ptr: *mut V8StackTrace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_v8_stack_trace_impl(self, __ptr: *mut V8StackTraceImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const V8StackTraceImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: *mut SearchMatch) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SearchMatchVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: *mut Domain) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DomainVtable)).delete)(__ptr);
        }
    }
}

pub type UniquePtrFnPair = unique_ptr_2<
    *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    AllocatorDestructorFn,
    PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

impl unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>> {
    #[inline]
    pub unsafe fn assign_move_convertable_to_trace_format(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_convertable_to_trace_format(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_convertable_to_trace_format(this: *mut Self) {
        Self::reset_convertable_to_trace_format(this, std::ptr::null_mut::<ConvertableToTraceFormat>());
    }

    #[inline]
    pub unsafe fn reset_convertable_to_trace_format(this: *mut Self, __p: *mut ConvertableToTraceFormat) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConvertableToTraceFormat> { _empty: 0, _of: std::marker::PhantomData }
                .call_convertable_to_trace_format(tmp);
        }
    }
}

impl unique_ptr<JobHandle, default_delete<JobHandle>> {
    #[inline]
    pub unsafe fn assign_move_job_handle(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_job_handle(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_job_handle(this: *mut Self) {
        Self::reset_job_handle(this, std::ptr::null_mut::<JobHandle>());
    }

    #[inline]
    pub unsafe fn reset_job_handle(this: *mut Self, __p: *mut JobHandle) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobHandle> { _empty: 0, _of: std::marker::PhantomData }.call_job_handle(tmp);
        }
    }
}

impl unique_ptr<Platform, default_delete<Platform>> {
    #[inline]
    pub unsafe fn assign_move_platform(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_platform(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_platform(this: *mut Self) { Self::reset_platform(this, std::ptr::null_mut::<Platform>()); }

    #[inline]
    pub unsafe fn reset_platform(this: *mut Self, __p: *mut Platform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Platform> { _empty: 0, _of: std::marker::PhantomData }.call_platform(tmp);
        }
    }
}

impl unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>> {
    #[inline]
    pub unsafe fn assign_move_scoped_boostable_priority(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_scoped_boostable_priority(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_scoped_boostable_priority(this: *mut Self) {
        Self::reset_scoped_boostable_priority(this, std::ptr::null_mut::<ScopedBoostablePriority>());
    }

    #[inline]
    pub unsafe fn reset_scoped_boostable_priority(this: *mut Self, __p: *mut ScopedBoostablePriority) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScopedBoostablePriority> { _empty: 0, _of: std::marker::PhantomData }
                .call_scoped_boostable_priority(tmp);
        }
    }
}

impl unique_ptr<Task, default_delete<Task>> {
    #[inline]
    pub unsafe fn assign_move_task(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_task(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) { Self::reset_task(this, std::ptr::null_mut::<Task>()); }

    #[inline]
    pub unsafe fn reset_task(this: *mut Self, __p: *mut Task) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Task> { _empty: 0, _of: std::marker::PhantomData }.call_task(tmp);
        }
    }
}

impl unique_ptr<TracingController, default_delete<TracingController>> {
    #[inline]
    pub unsafe fn assign_move_tracing_controller(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_tracing_controller(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_tracing_controller(this: *mut Self) {
        Self::reset_tracing_controller(this, std::ptr::null_mut::<TracingController>());
    }

    #[inline]
    pub unsafe fn reset_tracing_controller(this: *mut Self, __p: *mut TracingController) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracingController> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_controller(tmp);
        }
    }
}

impl unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
    #[inline]
    pub unsafe fn assign_move_virtual_address_space(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_virtual_address_space(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn assign_emulated_virtual_address_subspace(
        this: *mut Self,
        __u: *mut unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>,
    ) -> *mut Self {
        Self::reset_virtual_address_space(
            this,
            unique_ptr::<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>>::release(__u)
                as *mut VirtualAddressSpace,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy_virtual_address_space(this: *mut Self) {
        Self::reset_virtual_address_space(this, std::ptr::null_mut::<VirtualAddressSpace>());
    }

    #[inline]
    pub unsafe fn reset_virtual_address_space(this: *mut Self, __p: *mut VirtualAddressSpace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VirtualAddressSpace> { _empty: 0, _of: std::marker::PhantomData }
                .call_virtual_address_space(tmp);
        }
    }
}

impl unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>> {
    #[inline]
    pub unsafe fn assign_move_bounded_page_allocator(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_bounded_page_allocator(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_bounded_page_allocator(this: *mut Self) {
        Self::reset_bounded_page_allocator(this, std::ptr::null_mut::<BoundedPageAllocator>());
    }

    #[inline]
    pub unsafe fn reset_bounded_page_allocator(this: *mut Self, __p: *mut BoundedPageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BoundedPageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_bounded_page_allocator(tmp);
        }
    }
}

impl unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    #[inline]
    pub unsafe fn assign_move_string_buffer(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_string_buffer(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_string_buffer(this: *mut Self) {
        Self::reset_string_buffer(this, std::ptr::null_mut::<StringBuffer>());
    }

    #[inline]
    pub unsafe fn reset_string_buffer(this: *mut Self, __p: *mut StringBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer(tmp);
        }
    }
}

impl unique_ptr<V8Inspector, default_delete<V8Inspector>> {
    #[inline]
    pub unsafe fn assign_move_v8_inspector(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_v8_inspector(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_v8_inspector(this: *mut Self) {
        Self::reset_v8_inspector(this, std::ptr::null_mut::<V8Inspector>());
    }

    #[inline]
    pub unsafe fn reset_v8_inspector(this: *mut Self, __p: *mut V8Inspector) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8Inspector> { _empty: 0, _of: std::marker::PhantomData }.call_v8_inspector(tmp);
        }
    }
}

impl unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>> {
    #[inline]
    pub unsafe fn assign_move_v8_inspector_session_inspectable(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_v8_inspector_session_inspectable(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_v8_inspector_session_inspectable(this: *mut Self) {
        Self::reset_v8_inspector_session_inspectable(this, std::ptr::null_mut::<V8InspectorSessionInspectable>());
    }

    #[inline]
    pub unsafe fn reset_v8_inspector_session_inspectable(this: *mut Self, __p: *mut V8InspectorSessionInspectable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSessionInspectable> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session_inspectable(tmp);
        }
    }
}

impl unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>> {
    #[inline]
    pub unsafe fn assign_move_v8_stack_trace_impl(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_v8_stack_trace_impl(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_v8_stack_trace_impl(this: *mut Self) {
        Self::reset_v8_stack_trace_impl(this, std::ptr::null_mut::<V8StackTraceImpl>());
    }

    #[inline]
    pub unsafe fn reset_v8_stack_trace_impl(this: *mut Self, __p: *mut V8StackTraceImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_stack_trace_impl(tmp);
        }
    }
}

impl unique_ptr<PageAllocator, default_delete<PageAllocator>> {
    #[inline]
    pub unsafe fn assign_bounded_page_allocator(
        this: *mut Self,
        __u: *mut unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>,
    ) -> *mut Self {
        Self::reset_page_allocator(
            this,
            unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::release(__u)
                as *mut PageAllocator,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy_page_allocator(this: *mut Self) {
        Self::reset_page_allocator(this, std::ptr::null_mut::<PageAllocator>());
    }

    #[inline]
    pub unsafe fn reset_page_allocator(this: *mut Self, __p: *mut PageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PageAllocator> { _empty: 0, _of: std::marker::PhantomData }.call_page_allocator(tmp);
        }
    }
}

impl unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
    #[inline]
    pub unsafe fn destroy_custom_space_base(this: *mut Self) {
        Self::reset_custom_space_base(this, std::ptr::null_mut::<CustomSpaceBase>());
    }

    #[inline]
    pub unsafe fn reset_custom_space_base(this: *mut Self, __p: *mut CustomSpaceBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CustomSpaceBase> { _empty: 0, _of: std::marker::PhantomData }.call_custom_space_base(tmp);
        }
    }
}

impl unique_ptr<heap::Heap, default_delete<heap::Heap>> {
    #[inline]
    pub unsafe fn destroy_heap(this: *mut Self) { Self::reset_heap(this, std::ptr::null_mut::<heap::Heap>()); }

    #[inline]
    pub unsafe fn reset_heap(this: *mut Self, __p: *mut heap::Heap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<heap::Heap> { _empty: 0, _of: std::marker::PhantomData }.call_heap(tmp);
        }
    }
}

impl unique_ptr<Visitor, default_delete<Visitor>> {
    #[inline]
    pub unsafe fn destroy_visitor(this: *mut Self) { Self::reset_visitor(this, std::ptr::null_mut::<Visitor>()); }

    #[inline]
    pub unsafe fn reset_visitor(this: *mut Self, __p: *mut Visitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Visitor> { _empty: 0, _of: std::marker::PhantomData }.call_visitor(tmp);
        }
    }
}

impl unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>> {
    #[inline]
    pub unsafe fn destroy_concurrent_marking_task(this: *mut Self) {
        Self::reset_concurrent_marking_task(this, std::ptr::null_mut::<ConcurrentMarkingTask>());
    }

    #[inline]
    pub unsafe fn reset_concurrent_marking_task(this: *mut Self, __p: *mut ConcurrentMarkingTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_marking_task(tmp);
        }
    }
}

impl unique_ptr<ConcurrentSweepTask, default_delete<ConcurrentSweepTask>> {
    #[inline]
    pub unsafe fn destroy_concurrent_sweep_task(this: *mut Self) {
        Self::reset_concurrent_sweep_task(this, std::ptr::null_mut::<ConcurrentSweepTask>());
    }

    #[inline]
    pub unsafe fn reset_concurrent_sweep_task(this: *mut Self, __p: *mut ConcurrentSweepTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentSweepTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_sweep_task(tmp);
        }
    }
}

impl unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>> {
    #[inline]
    pub unsafe fn destroy_verification_visitor(this: *mut Self) {
        Self::reset_verification_visitor(this, std::ptr::null_mut::<VerificationVisitor>());
    }

    #[inline]
    pub unsafe fn reset_verification_visitor(this: *mut Self, __p: *mut VerificationVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_verification_visitor(tmp);
        }
    }
}

impl unique_ptr<ConcurrentMarkingVisitor, default_delete<ConcurrentMarkingVisitor>> {
    #[inline]
    pub unsafe fn destroy_concurrent_marking_visitor(this: *mut Self) {
        Self::reset_concurrent_marking_visitor(this, std::ptr::null_mut::<ConcurrentMarkingVisitor>());
    }

    #[inline]
    pub unsafe fn reset_concurrent_marking_visitor(this: *mut Self, __p: *mut ConcurrentMarkingVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_marking_visitor(tmp);
        }
    }
}

impl unique_ptr<GCInvokerImplGCTask, default_delete<GCInvokerImplGCTask>> {
    #[inline]
    pub unsafe fn destroy_gc_task(this: *mut Self) {
        Self::reset_gc_task(this, std::ptr::null_mut::<GCInvokerImplGCTask>());
    }

    #[inline]
    pub unsafe fn reset_gc_task(this: *mut Self, __p: *mut GCInvokerImplGCTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GCInvokerImplGCTask> { _empty: 0, _of: std::marker::PhantomData }.call_gc_task(tmp);
        }
    }
}

impl unique_ptr<IncrementalMarkingTask, default_delete<IncrementalMarkingTask>> {
    #[inline]
    pub unsafe fn destroy_incremental_marking_task(this: *mut Self) {
        Self::reset_incremental_marking_task(this, std::ptr::null_mut::<IncrementalMarkingTask>());
    }

    #[inline]
    pub unsafe fn reset_incremental_marking_task(this: *mut Self, __p: *mut IncrementalMarkingTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementalMarkingTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_incremental_marking_task(tmp);
        }
    }
}

impl unique_ptr<IncrementalSweepTask, default_delete<IncrementalSweepTask>> {
    #[inline]
    pub unsafe fn destroy_incremental_sweep_task(this: *mut Self) {
        Self::reset_incremental_sweep_task(this, std::ptr::null_mut::<IncrementalSweepTask>());
    }

    #[inline]
    pub unsafe fn reset_incremental_sweep_task(this: *mut Self, __p: *mut IncrementalSweepTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementalSweepTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_incremental_sweep_task(tmp);
        }
    }
}

impl unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>> {
    #[inline]
    pub unsafe fn destroy_weak_callback_job_task(this: *mut Self) {
        Self::reset_weak_callback_job_task(this, std::ptr::null_mut::<WeakCallbackJobTask>());
    }

    #[inline]
    pub unsafe fn reset_weak_callback_job_task(this: *mut Self, __p: *mut WeakCallbackJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WeakCallbackJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_weak_callback_job_task(tmp);
        }
    }
}

impl UniquePtrF64ValueType {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        Self::reset_f64(this, std::ptr::null_mut::<__tree_node<ValueTypeTask, PairF64Const>>());
    }

    #[inline]
    pub unsafe fn reset_f64(this: *mut Self, __p: *mut __tree_node<ValueTypeTask, PairF64Const>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::call(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl unique_ptr<AllocationProfile, default_delete<AllocationProfile>> {
    #[inline]
    pub unsafe fn destroy_allocation_profile(this: *mut Self) {
        Self::reset_allocation_profile(this, std::ptr::null_mut::<AllocationProfile>());
    }

    #[inline]
    pub unsafe fn reset_allocation_profile(this: *mut Self, __p: *mut AllocationProfile) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AllocationProfile> { _empty: 0, _of: std::marker::PhantomData }
                .call_allocation_profile(tmp);
        }
    }
}

impl unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>> {
    #[inline]
    pub unsafe fn destroy_array_buffer_allocator(this: *mut Self) {
        Self::reset_array_buffer_allocator(this, std::ptr::null_mut::<ArrayBufferAllocator>());
    }

    #[inline]
    pub unsafe fn reset_array_buffer_allocator(this: *mut Self, __p: *mut ArrayBufferAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ArrayBufferAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_array_buffer_allocator(tmp);
        }
    }
}

impl unique_ptr<CppHeap, default_delete<CppHeap>> {
    #[inline]
    pub unsafe fn destroy_cpp_heap(this: *mut Self) { Self::reset_cpp_heap(this, std::ptr::null_mut::<CppHeap>()); }

    #[inline]
    pub unsafe fn reset_cpp_heap(this: *mut Self, __p: *mut CppHeap) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CppHeap> { _empty: 0, _of: std::marker::PhantomData }.call_cpp_heap(tmp);
        }
    }
}

impl unique_ptr<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>> {
    #[inline]
    pub unsafe fn destroy_custom_space_statistics_receiver(this: *mut Self) {
        Self::reset_custom_space_statistics_receiver(this, std::ptr::null_mut::<CustomSpaceStatisticsReceiver>());
    }

    #[inline]
    pub unsafe fn reset_custom_space_statistics_receiver(this: *mut Self, __p: *mut CustomSpaceStatisticsReceiver) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CustomSpaceStatisticsReceiver> { _empty: 0, _of: std::marker::PhantomData }
                .call_custom_space_statistics_receiver(tmp);
        }
    }
}

impl unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>> {
    #[inline]
    pub unsafe fn destroy_discarded_samples_delegate(this: *mut Self) {
        Self::reset_discarded_samples_delegate(this, std::ptr::null_mut::<DiscardedSamplesDelegate>());
    }

    #[inline]
    pub unsafe fn reset_discarded_samples_delegate(this: *mut Self, __p: *mut DiscardedSamplesDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DiscardedSamplesDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_discarded_samples_delegate(tmp);
        }
    }
}

impl unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline]
    pub unsafe fn destroy_embedder_graph_node(this: *mut Self) {
        Self::reset_embedder_graph_node(this, std::ptr::null_mut::<EmbedderGraphNode>());
    }

    #[inline]
    pub unsafe fn reset_embedder_graph_node(this: *mut Self, __p: *mut EmbedderGraphNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmbedderGraphNode> { _empty: 0, _of: std::marker::PhantomData }
                .call_embedder_graph_node(tmp);
        }
    }
}

impl unique_ptr<Extension, default_delete<Extension>> {
    #[inline]
    pub unsafe fn destroy_extension(this: *mut Self) { Self::reset_extension(this, std::ptr::null_mut::<Extension>()); }

    #[inline]
    pub unsafe fn reset_extension(this: *mut Self, __p: *mut Extension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Extension> { _empty: 0, _of: std::marker::PhantomData }.call_extension(tmp);
        }
    }
}

impl unique_ptr<IdleTask, default_delete<IdleTask>> {
    #[inline]
    pub unsafe fn destroy_idle_task(this: *mut Self) { Self::reset_idle_task(this, std::ptr::null_mut::<IdleTask>()); }

    #[inline]
    pub unsafe fn reset_idle_task(this: *mut Self, __p: *mut IdleTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IdleTask> { _empty: 0, _of: std::marker::PhantomData }.call_idle_task(tmp);
        }
    }
}

impl unique_ptr<JobTask, default_delete<JobTask>> {
    #[inline]
    pub unsafe fn destroy_job_task(this: *mut Self) { Self::reset_job_task(this, std::ptr::null_mut::<JobTask>()); }

    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut JobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTask> { _empty: 0, _of: std::marker::PhantomData }.call_job_task(tmp);
        }
    }
}

impl unique_ptr<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>> {
    #[inline]
    pub unsafe fn destroy_measure_memory_delegate(this: *mut Self) {
        Self::reset_measure_memory_delegate(this, std::ptr::null_mut::<MeasureMemoryDelegate>());
    }

    #[inline]
    pub unsafe fn reset_measure_memory_delegate(this: *mut Self, __p: *mut MeasureMemoryDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MeasureMemoryDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_measure_memory_delegate(tmp);
        }
    }
}

impl unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
    #[inline]
    pub unsafe fn destroy_shared_memory(this: *mut Self) {
        Self::reset_shared_memory(this, std::ptr::null_mut::<PageAllocatorSharedMemory>());
    }

    #[inline]
    pub unsafe fn reset_shared_memory(this: *mut Self, __p: *mut PageAllocatorSharedMemory) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PageAllocatorSharedMemory> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_memory(tmp);
        }
    }
}

impl unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>> {
    #[inline]
    pub unsafe fn destroy_scoped_blocking_call(this: *mut Self) {
        Self::reset_scoped_blocking_call(this, std::ptr::null_mut::<ScopedBlockingCall>());
    }

    #[inline]
    pub unsafe fn reset_scoped_blocking_call(this: *mut Self, __p: *mut ScopedBlockingCall) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScopedBlockingCall> { _empty: 0, _of: std::marker::PhantomData }
                .call_scoped_blocking_call(tmp);
        }
    }
}

impl unique_ptr<ExternalSourceStream, default_delete<ExternalSourceStream>> {
    #[inline]
    pub unsafe fn destroy_external_source_stream(this: *mut Self) {
        Self::reset_external_source_stream(this, std::ptr::null_mut::<ExternalSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_external_source_stream(this: *mut Self, __p: *mut ExternalSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_source_stream(tmp);
        }
    }
}

impl unique_ptr<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>> {
    #[inline]
    pub unsafe fn destroy_external_source_stream_base(this: *mut Self) {
        Self::reset_external_source_stream_base(this, std::ptr::null_mut::<ExternalSourceStreamBase>());
    }

    #[inline]
    pub unsafe fn reset_external_source_stream_base(this: *mut Self, __p: *mut ExternalSourceStreamBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalSourceStreamBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_source_stream_base(tmp);
        }
    }
}

impl unique_ptr<FlexibleExternalSourceStream, default_delete<FlexibleExternalSourceStream>> {
    #[inline]
    pub unsafe fn destroy_flexible_external_source_stream(this: *mut Self) {
        Self::reset_flexible_external_source_stream(this, std::ptr::null_mut::<FlexibleExternalSourceStream>());
    }

    #[inline]
    pub unsafe fn reset_flexible_external_source_stream(this: *mut Self, __p: *mut FlexibleExternalSourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FlexibleExternalSourceStream> { _empty: 0, _of: std::marker::PhantomData }
                .call_flexible_external_source_stream(tmp);
        }
    }
}

impl unique_ptr<EmulatedVirtualAddressSubspace, default_delete<EmulatedVirtualAddressSubspace>> {
    #[inline]
    pub unsafe fn destroy_emulated_virtual_address_subspace(this: *mut Self) {
        Self::reset_emulated_virtual_address_subspace(this, std::ptr::null_mut::<EmulatedVirtualAddressSubspace>());
    }

    #[inline]
    pub unsafe fn reset_emulated_virtual_address_subspace(this: *mut Self, __p: *mut EmulatedVirtualAddressSubspace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmulatedVirtualAddressSubspace> { _empty: 0, _of: std::marker::PhantomData }
                .call_emulated_virtual_address_subspace(tmp);
        }
    }
}

impl unique_ptr<page_allocator::PageAllocator, default_delete<page_allocator::PageAllocator>> {
    #[inline]
    pub unsafe fn destroy_page_allocator(this: *mut Self) {
        Self::reset_page_allocator(this, std::ptr::null_mut::<page_allocator::PageAllocator>());
    }

    #[inline]
    pub unsafe fn reset_page_allocator(this: *mut Self, __p: *mut page_allocator::PageAllocator) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<page_allocator::PageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_page_allocator(tmp);
        }
    }
}

impl unique_ptr<SharedMemory, default_delete<SharedMemory>> {
    #[inline]
    pub unsafe fn destroy_shared_memory(this: *mut Self) {
        Self::reset_shared_memory(this, std::ptr::null_mut::<SharedMemory>());
    }

    #[inline]
    pub unsafe fn reset_shared_memory(this: *mut Self, __p: *mut SharedMemory) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedMemory> { _empty: 0, _of: std::marker::PhantomData }.call_shared_memory(tmp);
        }
    }
}

impl unique_ptr<SharedMemoryMapping, default_delete<SharedMemoryMapping>> {
    #[inline]
    pub unsafe fn destroy_shared_memory_mapping(this: *mut Self) {
        Self::reset_shared_memory_mapping(this, std::ptr::null_mut::<SharedMemoryMapping>());
    }

    #[inline]
    pub unsafe fn reset_shared_memory_mapping(this: *mut Self, __p: *mut SharedMemoryMapping) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SharedMemoryMapping> { _empty: 0, _of: std::marker::PhantomData }
                .call_shared_memory_mapping(tmp);
        }
    }
}

impl unique_ptr<VirtualAddressSpacePageAllocator, default_delete<VirtualAddressSpacePageAllocator>> {
    #[inline]
    pub unsafe fn destroy_virtual_address_space_page_allocator(this: *mut Self) {
        Self::reset_virtual_address_space_page_allocator(
            this,
            std::ptr::null_mut::<VirtualAddressSpacePageAllocator>(),
        );
    }

    #[inline]
    pub unsafe fn reset_virtual_address_space_page_allocator(
        this: *mut Self,
        __p: *mut VirtualAddressSpacePageAllocator,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
                .call_virtual_address_space_page_allocator(tmp);
        }
    }
}

impl unique_ptr<CollectCustomSpaceStatisticsAtLastGCTask, default_delete<CollectCustomSpaceStatisticsAtLastGCTask>> {
    #[inline]
    pub unsafe fn destroy_collect_custom_space_statistics_at_last_gc_task(this: *mut Self) {
        Self::reset_collect_custom_space_statistics_at_last_gc_task(
            this,
            std::ptr::null_mut::<CollectCustomSpaceStatisticsAtLastGCTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_collect_custom_space_statistics_at_last_gc_task(
        this: *mut Self,
        __p: *mut CollectCustomSpaceStatisticsAtLastGCTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CollectCustomSpaceStatisticsAtLastGCTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_collect_custom_space_statistics_at_last_gc_task(tmp);
        }
    }
}

impl unique_ptr<JsonTraceValue, default_delete<JsonTraceValue>> {
    #[inline]
    pub unsafe fn destroy_json_trace_value(this: *mut Self) {
        Self::reset_json_trace_value(this, std::ptr::null_mut::<JsonTraceValue>());
    }

    #[inline]
    pub unsafe fn reset_json_trace_value(this: *mut Self, __p: *mut JsonTraceValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JsonTraceValue> { _empty: 0, _of: std::marker::PhantomData }.call_json_trace_value(tmp);
        }
    }
}

impl unique_ptr<ParallelClearingJob, default_delete<ParallelClearingJob>> {
    #[inline]
    pub unsafe fn destroy_parallel_clearing_job(this: *mut Self) {
        Self::reset_parallel_clearing_job(this, std::ptr::null_mut::<ParallelClearingJob>());
    }

    #[inline]
    pub unsafe fn reset_parallel_clearing_job(this: *mut Self, __p: *mut ParallelClearingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParallelClearingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_parallel_clearing_job(tmp);
        }
    }
}

impl UniquePtrParallelWeakHandlesProcessorJob {
    #[inline]
    pub unsafe fn destroy_parallel_weak_handles_processor_job(this: *mut Self) {
        Self::reset_parallel_weak_handles_processor_job(
            this,
            std::ptr::null_mut::<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_parallel_weak_handles_processor_job(
        this: *mut Self,
        __p: *mut ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParallelWeakHandlesProcessorJob<ClearWeaknessProcessor>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_parallel_weak_handles_processor_job(tmp);
        }
    }
}

impl UniquePtrParallelWeakHandlesProcessorJob_2 {
    #[inline]
    pub unsafe fn destroy_parallel_weak_handles_processor_job(this: *mut Self) {
        Self::reset_parallel_weak_handles_processor_job(
            this,
            std::ptr::null_mut::<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_parallel_weak_handles_processor_job(
        this: *mut Self,
        __p: *mut ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParallelWeakHandlesProcessorJob<ComputeWeaknessProcessor>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_parallel_weak_handles_processor_job(tmp);
        }
    }
}

impl unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>> {
    #[inline]
    pub unsafe fn destroy_run_interrupts_task(this: *mut Self) {
        Self::reset_run_interrupts_task(this, std::ptr::null_mut::<RunInterruptsTask>());
    }

    #[inline]
    pub unsafe fn reset_run_interrupts_task(this: *mut Self, __p: *mut RunInterruptsTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RunInterruptsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_run_interrupts_task(tmp);
        }
    }
}

impl unique_ptr<SourceStream, default_delete<SourceStream>> {
    #[inline]
    pub unsafe fn destroy_source_stream(this: *mut Self) {
        Self::reset_source_stream(this, std::ptr::null_mut::<SourceStream>());
    }

    #[inline]
    pub unsafe fn reset_source_stream(this: *mut Self, __p: *mut SourceStream) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SourceStream> { _empty: 0, _of: std::marker::PhantomData }.call_source_stream(tmp);
        }
    }
}

impl unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>> {
    #[inline]
    pub unsafe fn destroy_unified_heap_verification_visitor(this: *mut Self) {
        Self::reset_unified_heap_verification_visitor(this, std::ptr::null_mut::<UnifiedHeapVerificationVisitor>());
    }

    #[inline]
    pub unsafe fn reset_unified_heap_verification_visitor(this: *mut Self, __p: *mut UnifiedHeapVerificationVisitor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnifiedHeapVerificationVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_unified_heap_verification_visitor(tmp);
        }
    }
}

impl unique_ptr<SweepingJob, default_delete<SweepingJob>> {
    #[inline]
    pub unsafe fn destroy_sweeping_job(this: *mut Self) {
        Self::reset_sweeping_job(this, std::ptr::null_mut::<SweepingJob>());
    }

    #[inline]
    pub unsafe fn reset_sweeping_job(this: *mut Self, __p: *mut SweepingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SweepingJob> { _empty: 0, _of: std::marker::PhantomData }.call_sweeping_job(tmp);
        }
    }
}

impl unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>> {
    #[inline]
    pub unsafe fn destroy_job_task_major(this: *mut Self) {
        Self::reset_job_task_major(this, std::ptr::null_mut::<JobTaskMajor>());
    }

    #[inline]
    pub unsafe fn reset_job_task_major(this: *mut Self, __p: *mut JobTaskMajor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTaskMajor> { _empty: 0, _of: std::marker::PhantomData }.call_job_task_major(tmp);
        }
    }
}

impl unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>> {
    #[inline]
    pub unsafe fn destroy_job_task_minor(this: *mut Self) {
        Self::reset_job_task_minor(this, std::ptr::null_mut::<JobTaskMinor>());
    }

    #[inline]
    pub unsafe fn reset_job_task_minor(this: *mut Self, __p: *mut JobTaskMinor) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobTaskMinor> { _empty: 0, _of: std::marker::PhantomData }.call_job_task_minor(tmp);
        }
    }
}

impl unique_ptr<ConcurrentUnifiedHeapMarkingVisitor, default_delete<ConcurrentUnifiedHeapMarkingVisitor>> {
    #[inline]
    pub unsafe fn destroy_concurrent_unified_heap_marking_visitor(this: *mut Self) {
        Self::reset_concurrent_unified_heap_marking_visitor(
            this,
            std::ptr::null_mut::<ConcurrentUnifiedHeapMarkingVisitor>(),
        );
    }

    #[inline]
    pub unsafe fn reset_concurrent_unified_heap_marking_visitor(
        this: *mut Self,
        __p: *mut ConcurrentUnifiedHeapMarkingVisitor,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConcurrentUnifiedHeapMarkingVisitor> { _empty: 0, _of: std::marker::PhantomData }
                .call_concurrent_unified_heap_marking_visitor(tmp);
        }
    }
}

impl unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>> {
    #[inline]
    pub unsafe fn destroy_cpu_profile_max_samples_callback_task(this: *mut Self) {
        Self::reset_cpu_profile_max_samples_callback_task(
            this,
            std::ptr::null_mut::<CpuProfileMaxSamplesCallbackTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_cpu_profile_max_samples_callback_task(
        this: *mut Self,
        __p: *mut CpuProfileMaxSamplesCallbackTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CpuProfileMaxSamplesCallbackTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_cpu_profile_max_samples_callback_task(tmp);
        }
    }
}

impl unique_ptr<CpuTraceMarkExtension, default_delete<CpuTraceMarkExtension>> {
    #[inline]
    pub unsafe fn destroy_cpu_trace_mark_extension(this: *mut Self) {
        Self::reset_cpu_trace_mark_extension(this, std::ptr::null_mut::<CpuTraceMarkExtension>());
    }

    #[inline]
    pub unsafe fn reset_cpu_trace_mark_extension(this: *mut Self, __p: *mut CpuTraceMarkExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CpuTraceMarkExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_cpu_trace_mark_extension(tmp);
        }
    }
}

impl unique_ptr<ExternalizeStringExtension, default_delete<ExternalizeStringExtension>> {
    #[inline]
    pub unsafe fn destroy_externalize_string_extension(this: *mut Self) {
        Self::reset_externalize_string_extension(this, std::ptr::null_mut::<ExternalizeStringExtension>());
    }

    #[inline]
    pub unsafe fn reset_externalize_string_extension(this: *mut Self, __p: *mut ExternalizeStringExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalizeStringExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_externalize_string_extension(tmp);
        }
    }
}

impl unique_ptr<GCExtension, default_delete<GCExtension>> {
    #[inline]
    pub unsafe fn destroy_gc_extension(this: *mut Self) {
        Self::reset_gc_extension(this, std::ptr::null_mut::<GCExtension>());
    }

    #[inline]
    pub unsafe fn reset_gc_extension(this: *mut Self, __p: *mut GCExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GCExtension> { _empty: 0, _of: std::marker::PhantomData }.call_gc_extension(tmp);
        }
    }
}

impl unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>> {
    #[inline]
    pub unsafe fn destroy_job_task(this: *mut Self) {
        Self::reset_job_task(this, std::ptr::null_mut::<LazyCompileDispatcherJobTask>());
    }

    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut LazyCompileDispatcherJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LazyCompileDispatcherJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl unique_ptr<memory_measurement::MeasureMemoryDelegate, default_delete<memory_measurement::MeasureMemoryDelegate>> {
    #[inline]
    pub unsafe fn destroy_measure_memory_delegate(this: *mut Self) {
        Self::reset_measure_memory_delegate(this, std::ptr::null_mut::<memory_measurement::MeasureMemoryDelegate>());
    }

    #[inline]
    pub unsafe fn reset_measure_memory_delegate(this: *mut Self, __p: *mut memory_measurement::MeasureMemoryDelegate) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<memory_measurement::MeasureMemoryDelegate> { _empty: 0, _of: std::marker::PhantomData }
                .call_measure_memory_delegate(tmp);
        }
    }
}

impl unique_ptr<OptimizingCompileTaskExecutorCompileTask, default_delete<OptimizingCompileTaskExecutorCompileTask>> {
    #[inline]
    pub unsafe fn destroy_compile_task(this: *mut Self) {
        Self::reset_compile_task(this, std::ptr::null_mut::<OptimizingCompileTaskExecutorCompileTask>());
    }

    #[inline]
    pub unsafe fn reset_compile_task(this: *mut Self, __p: *mut OptimizingCompileTaskExecutorCompileTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<OptimizingCompileTaskExecutorCompileTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_compile_task(tmp);
        }
    }
}

impl unique_ptr<PageEvacuationJob, default_delete<PageEvacuationJob>> {
    #[inline]
    pub unsafe fn destroy_page_evacuation_job(this: *mut Self) {
        Self::reset_page_evacuation_job(this, std::ptr::null_mut::<PageEvacuationJob>());
    }

    #[inline]
    pub unsafe fn reset_page_evacuation_job(this: *mut Self, __p: *mut PageEvacuationJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PageEvacuationJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_page_evacuation_job(tmp);
        }
    }
}

impl unique_ptr<PointersUpdatingJob, default_delete<PointersUpdatingJob>> {
    #[inline]
    pub unsafe fn destroy_pointers_updating_job(this: *mut Self) {
        Self::reset_pointers_updating_job(this, std::ptr::null_mut::<PointersUpdatingJob>());
    }

    #[inline]
    pub unsafe fn reset_pointers_updating_job(this: *mut Self, __p: *mut PointersUpdatingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PointersUpdatingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_pointers_updating_job(tmp);
        }
    }
}

impl unique_ptr<QuarantinedPageSweeperJobTask, default_delete<QuarantinedPageSweeperJobTask>> {
    #[inline]
    pub unsafe fn destroy_job_task(this: *mut Self) {
        Self::reset_job_task(this, std::ptr::null_mut::<QuarantinedPageSweeperJobTask>());
    }

    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut QuarantinedPageSweeperJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<QuarantinedPageSweeperJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl unique_ptr<ScavengerJobTask, default_delete<ScavengerJobTask>> {
    #[inline]
    pub unsafe fn destroy_scavenger_job_task(this: *mut Self) {
        Self::reset_scavenger_job_task(this, std::ptr::null_mut::<ScavengerJobTask>());
    }

    #[inline]
    pub unsafe fn reset_scavenger_job_task(this: *mut Self, __p: *mut ScavengerJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ScavengerJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_scavenger_job_task(tmp);
        }
    }
}

impl unique_ptr<StatisticsExtension, default_delete<StatisticsExtension>> {
    #[inline]
    pub unsafe fn destroy_statistics_extension(this: *mut Self) {
        Self::reset_statistics_extension(this, std::ptr::null_mut::<StatisticsExtension>());
    }

    #[inline]
    pub unsafe fn reset_statistics_extension(this: *mut Self, __p: *mut StatisticsExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StatisticsExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_statistics_extension(tmp);
        }
    }
}

impl unique_ptr<MajorSweeperJob, default_delete<MajorSweeperJob>> {
    #[inline]
    pub unsafe fn destroy_major_sweeper_job(this: *mut Self) {
        Self::reset_major_sweeper_job(this, std::ptr::null_mut::<MajorSweeperJob>());
    }

    #[inline]
    pub unsafe fn reset_major_sweeper_job(this: *mut Self, __p: *mut MajorSweeperJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MajorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }.call_major_sweeper_job(tmp);
        }
    }
}

impl unique_ptr<MinorSweeperJob, default_delete<MinorSweeperJob>> {
    #[inline]
    pub unsafe fn destroy_minor_sweeper_job(this: *mut Self) {
        Self::reset_minor_sweeper_job(this, std::ptr::null_mut::<MinorSweeperJob>());
    }

    #[inline]
    pub unsafe fn reset_minor_sweeper_job(this: *mut Self, __p: *mut MinorSweeperJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MinorSweeperJob> { _empty: 0, _of: std::marker::PhantomData }.call_minor_sweeper_job(tmp);
        }
    }
}

impl unique_ptr<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>> {
    #[inline]
    pub unsafe fn destroy_tracing_cpu_profiler_impl(this: *mut Self) {
        Self::reset_tracing_cpu_profiler_impl(this, std::ptr::null_mut::<TracingCpuProfilerImpl>());
    }

    #[inline]
    pub unsafe fn reset_tracing_cpu_profiler_impl(this: *mut Self, __p: *mut TracingCpuProfilerImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracingCpuProfilerImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_cpu_profiler_impl(tmp);
        }
    }
}

impl unique_ptr<TriggerFailureExtension, default_delete<TriggerFailureExtension>> {
    #[inline]
    pub unsafe fn destroy_trigger_failure_extension(this: *mut Self) {
        Self::reset_trigger_failure_extension(this, std::ptr::null_mut::<TriggerFailureExtension>());
    }

    #[inline]
    pub unsafe fn reset_trigger_failure_extension(this: *mut Self, __p: *mut TriggerFailureExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TriggerFailureExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_trigger_failure_extension(tmp);
        }
    }
}

impl unique_ptr<JobDispatcher, default_delete<JobDispatcher>> {
    #[inline]
    pub unsafe fn destroy_job_dispatcher(this: *mut Self) {
        Self::reset_job_dispatcher(this, std::ptr::null_mut::<JobDispatcher>());
    }

    #[inline]
    pub unsafe fn reset_job_dispatcher(this: *mut Self, __p: *mut JobDispatcher) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JobDispatcher> { _empty: 0, _of: std::marker::PhantomData }.call_job_dispatcher(tmp);
        }
    }
}

impl unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>> {
    #[inline]
    pub unsafe fn destroy_job_task(this: *mut Self) {
        Self::reset_job_task(this, std::ptr::null_mut::<MaglevConcurrentDispatcherJobTask>());
    }

    #[inline]
    pub unsafe fn reset_job_task(this: *mut Self, __p: *mut MaglevConcurrentDispatcherJobTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MaglevConcurrentDispatcherJobTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_job_task(tmp);
        }
    }
}

impl unique_ptr<RecorderTask, default_delete<RecorderTask>> {
    #[inline]
    pub unsafe fn destroy_recorder_task(this: *mut Self) {
        Self::reset_recorder_task(this, std::ptr::null_mut::<RecorderTask>());
    }

    #[inline]
    pub unsafe fn reset_recorder_task(this: *mut Self, __p: *mut RecorderTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RecorderTask> { _empty: 0, _of: std::marker::PhantomData }.call_recorder_task(tmp);
        }
    }
}

impl unique_ptr<BackgroundCompileJob, default_delete<BackgroundCompileJob>> {
    #[inline]
    pub unsafe fn destroy_background_compile_job(this: *mut Self) {
        Self::reset_background_compile_job(this, std::ptr::null_mut::<BackgroundCompileJob>());
    }

    #[inline]
    pub unsafe fn reset_background_compile_job(this: *mut Self, __p: *mut BackgroundCompileJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BackgroundCompileJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_background_compile_job(tmp);
        }
    }
}

impl unique_ptr<TriggerCodeCachingAfterTimeoutTask, default_delete<TriggerCodeCachingAfterTimeoutTask>> {
    #[inline]
    pub unsafe fn destroy_trigger_code_caching_after_timeout_task(this: *mut Self) {
        Self::reset_trigger_code_caching_after_timeout_task(
            this,
            std::ptr::null_mut::<TriggerCodeCachingAfterTimeoutTask>(),
        );
    }

    #[inline]
    pub unsafe fn reset_trigger_code_caching_after_timeout_task(
        this: *mut Self,
        __p: *mut TriggerCodeCachingAfterTimeoutTask,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TriggerCodeCachingAfterTimeoutTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_trigger_code_caching_after_timeout_task(tmp);
        }
    }
}

impl unique_ptr<ValidateFunctionsTask, default_delete<ValidateFunctionsTask>> {
    #[inline]
    pub unsafe fn destroy_validate_functions_task(this: *mut Self) {
        Self::reset_validate_functions_task(this, std::ptr::null_mut::<ValidateFunctionsTask>());
    }

    #[inline]
    pub unsafe fn reset_validate_functions_task(this: *mut Self, __p: *mut ValidateFunctionsTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ValidateFunctionsTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_validate_functions_task(tmp);
        }
    }
}

impl unique_ptr<WriteOutPGOTask, default_delete<WriteOutPGOTask>> {
    #[inline]
    pub unsafe fn destroy_write_out_pgo_task(this: *mut Self) {
        Self::reset_write_out_pgo_task(this, std::ptr::null_mut::<WriteOutPGOTask>());
    }

    #[inline]
    pub unsafe fn reset_write_out_pgo_task(this: *mut Self, __p: *mut WriteOutPGOTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WriteOutPGOTask> { _empty: 0, _of: std::marker::PhantomData }.call_write_out_pgo_task(tmp);
        }
    }
}

impl unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>> {
    #[inline]
    pub unsafe fn destroy_deserialize_code_task(this: *mut Self) {
        Self::reset_deserialize_code_task(this, std::ptr::null_mut::<DeserializeCodeTask>());
    }

    #[inline]
    pub unsafe fn reset_deserialize_code_task(this: *mut Self, __p: *mut DeserializeCodeTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DeserializeCodeTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_deserialize_code_task(tmp);
        }
    }
}

impl unique_ptr<ValidateFunctionsStreamingJob, default_delete<ValidateFunctionsStreamingJob>> {
    #[inline]
    pub unsafe fn destroy_validate_functions_streaming_job(this: *mut Self) {
        Self::reset_validate_functions_streaming_job(this, std::ptr::null_mut::<ValidateFunctionsStreamingJob>());
    }

    #[inline]
    pub unsafe fn reset_validate_functions_streaming_job(this: *mut Self, __p: *mut ValidateFunctionsStreamingJob) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ValidateFunctionsStreamingJob> { _empty: 0, _of: std::marker::PhantomData }
                .call_validate_functions_streaming_job(tmp);
        }
    }
}

impl unique_ptr<DefaultJobHandle, default_delete<DefaultJobHandle>> {
    #[inline]
    pub unsafe fn destroy_default_job_handle(this: *mut Self) {
        Self::reset_default_job_handle(this, std::ptr::null_mut::<DefaultJobHandle>());
    }

    #[inline]
    pub unsafe fn reset_default_job_handle(this: *mut Self, __p: *mut DefaultJobHandle) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultJobHandle> { _empty: 0, _of: std::marker::PhantomData }
                .call_default_job_handle(tmp);
        }
    }
}

impl unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>> {
    #[inline]
    pub unsafe fn destroy_default_job_worker(this: *mut Self) {
        Self::reset_default_job_worker(this, std::ptr::null_mut::<DefaultJobWorker>());
    }

    #[inline]
    pub unsafe fn reset_default_job_worker(this: *mut Self, __p: *mut DefaultJobWorker) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DefaultJobWorker> { _empty: 0, _of: std::marker::PhantomData }
                .call_default_job_worker(tmp);
        }
    }
}

impl unique_ptr<TraceBuffer, default_delete<TraceBuffer>> {
    #[inline]
    pub unsafe fn destroy_trace_buffer(this: *mut Self) {
        Self::reset_trace_buffer(this, std::ptr::null_mut::<TraceBuffer>());
    }

    #[inline]
    pub unsafe fn reset_trace_buffer(this: *mut Self, __p: *mut TraceBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceBuffer> { _empty: 0, _of: std::marker::PhantomData }.call_trace_buffer(tmp);
        }
    }
}

impl unique_ptr<TraceWriter, default_delete<TraceWriter>> {
    #[inline]
    pub unsafe fn destroy_trace_writer(this: *mut Self) {
        Self::reset_trace_writer(this, std::ptr::null_mut::<TraceWriter>());
    }

    #[inline]
    pub unsafe fn reset_trace_writer(this: *mut Self, __p: *mut TraceWriter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TraceWriter> { _empty: 0, _of: std::marker::PhantomData }.call_trace_writer(tmp);
        }
    }
}

impl unique_ptr<v8_tracing::TracingController, default_delete<v8_tracing::TracingController>> {
    #[inline]
    pub unsafe fn destroy_tracing_controller(this: *mut Self) {
        Self::reset_tracing_controller(this, std::ptr::null_mut::<v8_tracing::TracingController>());
    }

    #[inline]
    pub unsafe fn reset_tracing_controller(this: *mut Self, __p: *mut v8_tracing::TracingController) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<v8_tracing::TracingController> { _empty: 0, _of: std::marker::PhantomData }
                .call_tracing_controller(tmp);
        }
    }
}

impl unique_ptr<TracedValue, default_delete<TracedValue>> {
    #[inline]
    pub unsafe fn destroy_traced_value(this: *mut Self) {
        Self::reset_traced_value(this, std::ptr::null_mut::<TracedValue>());
    }

    #[inline]
    pub unsafe fn reset_traced_value(this: *mut Self, __p: *mut TracedValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TracedValue> { _empty: 0, _of: std::marker::PhantomData }.call_traced_value(tmp);
        }
    }
}

impl unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>> {
    #[inline]
    pub unsafe fn destroy_empty_string_buffer(this: *mut Self) {
        Self::reset_empty_string_buffer(this, std::ptr::null_mut::<EmptyStringBuffer>());
    }

    #[inline]
    pub unsafe fn reset_empty_string_buffer(this: *mut Self, __p: *mut EmptyStringBuffer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmptyStringBuffer> { _empty: 0, _of: std::marker::PhantomData }
                .call_empty_string_buffer(tmp);
        }
    }
}

impl unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>> {
    #[inline]
    pub unsafe fn destroy_heap_snapshot_progress(this: *mut Self) {
        Self::reset_heap_snapshot_progress(this, std::ptr::null_mut::<HeapSnapshotProgress>());
    }

    #[inline]
    pub unsafe fn reset_heap_snapshot_progress(this: *mut Self, __p: *mut HeapSnapshotProgress) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapSnapshotProgress> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_snapshot_progress(tmp);
        }
    }
}

impl unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>> {
    #[inline]
    pub unsafe fn destroy_inspectable_heap_object(this: *mut Self) {
        Self::reset_inspectable_heap_object(this, std::ptr::null_mut::<InspectableHeapObject>());
    }

    #[inline]
    pub unsafe fn reset_inspectable_heap_object(this: *mut Self, __p: *mut InspectableHeapObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InspectableHeapObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_inspectable_heap_object(tmp);
        }
    }
}

impl unique_ptr<StringBuffer16, default_delete<StringBuffer16>> {
    #[inline]
    pub unsafe fn destroy_string_buffer16(this: *mut Self) {
        Self::reset_string_buffer16(this, std::ptr::null_mut::<StringBuffer16>());
    }

    #[inline]
    pub unsafe fn reset_string_buffer16(this: *mut Self, __p: *mut StringBuffer16) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer16> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer16(tmp);
        }
    }
}

impl unique_ptr<StringBuffer8, default_delete<StringBuffer8>> {
    #[inline]
    pub unsafe fn destroy_string_buffer8(this: *mut Self) {
        Self::reset_string_buffer8(this, std::ptr::null_mut::<StringBuffer8>());
    }

    #[inline]
    pub unsafe fn reset_string_buffer8(this: *mut Self, __p: *mut StringBuffer8) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringBuffer8> { _empty: 0, _of: std::marker::PhantomData }.call_string_buffer8(tmp);
        }
    }
}

impl unique_ptr<V8HeapProfilerAgentImplGCTask, default_delete<V8HeapProfilerAgentImplGCTask>> {
    #[inline]
    pub unsafe fn destroy_gc_task(this: *mut Self) {
        Self::reset_gc_task(this, std::ptr::null_mut::<V8HeapProfilerAgentImplGCTask>());
    }

    #[inline]
    pub unsafe fn reset_gc_task(this: *mut Self, __p: *mut V8HeapProfilerAgentImplGCTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8HeapProfilerAgentImplGCTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_gc_task(tmp);
        }
    }
}

impl unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>> {
    #[inline]
    pub unsafe fn destroy_heap_snapshot_task(this: *mut Self) {
        Self::reset_heap_snapshot_task(this, std::ptr::null_mut::<HeapSnapshotTask>());
    }

    #[inline]
    pub unsafe fn reset_heap_snapshot_task(this: *mut Self, __p: *mut HeapSnapshotTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<HeapSnapshotTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_heap_snapshot_task(tmp);
        }
    }
}

impl unique_ptr<EvaluateScopeTerminateTask, default_delete<EvaluateScopeTerminateTask>> {
    #[inline]
    pub unsafe fn destroy_terminate_task(this: *mut Self) {
        Self::reset_terminate_task(this, std::ptr::null_mut::<EvaluateScopeTerminateTask>());
    }

    #[inline]
    pub unsafe fn reset_terminate_task(this: *mut Self, __p: *mut EvaluateScopeTerminateTask) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EvaluateScopeTerminateTask> { _empty: 0, _of: std::marker::PhantomData }
                .call_terminate_task(tmp);
        }
    }
}

impl unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>> {
    #[inline]
    pub unsafe fn destroy_v8_inspector_session(this: *mut Self) {
        Self::reset_v8_inspector_session(this, std::ptr::null_mut::<V8InspectorSession>());
    }

    #[inline]
    pub unsafe fn reset_v8_inspector_session(this: *mut Self, __p: *mut V8InspectorSession) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSession> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session(tmp);
        }
    }
}

impl unique_ptr<V8InspectorSessionImpl, default_delete<V8InspectorSessionImpl>> {
    #[inline]
    pub unsafe fn destroy_v8_inspector_session_impl(this: *mut Self) {
        Self::reset_v8_inspector_session_impl(this, std::ptr::null_mut::<V8InspectorSessionImpl>());
    }

    #[inline]
    pub unsafe fn reset_v8_inspector_session_impl(this: *mut Self, __p: *mut V8InspectorSessionImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_v8_inspector_session_impl(tmp);
        }
    }
}

impl unique_ptr<V8StackTrace, default_delete<V8StackTrace>> {
    #[inline]
    pub unsafe fn destroy_v8_stack_trace(this: *mut Self) {
        Self::reset_v8_stack_trace(this, std::ptr::null_mut::<V8StackTrace>());
    }

    #[inline]
    pub unsafe fn reset_v8_stack_trace(this: *mut Self, __p: *mut V8StackTrace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<V8StackTrace> { _empty: 0, _of: std::marker::PhantomData }.call_v8_stack_trace(tmp);
        }
    }
}

impl unique_ptr<SearchMatch, default_delete<SearchMatch>> {
    #[inline]
    pub unsafe fn destroy_search_match(this: *mut Self) {
        Self::reset_search_match(this, std::ptr::null_mut::<SearchMatch>());
    }

    #[inline]
    pub unsafe fn reset_search_match(this: *mut Self, __p: *mut SearchMatch) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SearchMatch> { _empty: 0, _of: std::marker::PhantomData }.call_search_match(tmp);
        }
    }
}

impl unique_ptr<Domain, default_delete<Domain>> {
    #[inline]
    pub unsafe fn destroy_domain(this: *mut Self) { Self::reset_domain(this, std::ptr::null_mut::<Domain>()); }

    #[inline]
    pub unsafe fn reset_domain(this: *mut Self, __p: *mut Domain) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Domain> { _empty: 0, _of: std::marker::PhantomData }.call_domain(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>) {
        unique_ptr::<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>::destroy_shared_memory(this)
    }
}

impl rt::Destroy for unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>) {
        unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::destroy_virtual_address_space(this)
    }
}

impl rt::Destroy for unique_ptr<SharedMemory, default_delete<SharedMemory>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedMemory, default_delete<SharedMemory>>) {
        unique_ptr::<SharedMemory, default_delete<SharedMemory>>::destroy_shared_memory(this)
    }
}

impl rt::Destroy for unique_ptr<SharedMemoryMapping, default_delete<SharedMemoryMapping>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SharedMemoryMapping, default_delete<SharedMemoryMapping>>) {
        unique_ptr::<SharedMemoryMapping, default_delete<SharedMemoryMapping>>::destroy_shared_memory_mapping(this)
    }
}

pub trait ConstructWithHeap_2<T>: Sized {
    unsafe fn construct(this: *mut Self, heap: *mut T);
}

#[inline]
pub unsafe fn make_unique_5<T: Copy, _Tp: Copy>(heap: *mut T) -> unique_ptr<_Tp, default_delete<_Tp>>
where
    _Tp: ConstructWithHeap_2<T>,
{
    let p = rt::operator_new(size_of::<_Tp>()) as *mut _Tp;
    <_Tp as ConstructWithHeap_2<T>>::construct(p, heap);
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_4<T: Copy, U: Copy, _Tp: Copy>(p1: T) -> U
where
    _Tp: ConstructCopy<T>,
    U: aggregate_of_impl::NewWithP<*mut _Tp, default_delete<_Tp>, (), ()>,
{
    let p = rt::operator_new(size_of::<_Tp>()) as *mut _Tp;
    <_Tp as ConstructCopy<T>>::construct_copy(p, p1);
    <U as aggregate_of_impl::NewWithP<*mut _Tp, default_delete<_Tp>, (), ()>>::new(p)
}

#[inline]
pub unsafe fn __assume_valid_range_fn(
    __first: *mut *mut Option<unsafe extern "C" fn(*mut Isolate)>,
    __last: *mut *mut Option<unsafe extern "C" fn(*mut Isolate)>,
) {
    std::convert::identity(*__first);
    std::convert::identity(*__last);
}
