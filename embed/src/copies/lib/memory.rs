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
// From third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/valid_range.h
// What libv8.so has in another form than src/copies/lib/memory.rs, or alone.

use super::*;
use crate::gen_::include::inspector::Debugger::SearchMatchVtable;
use crate::gen_::include::inspector::Schema::DomainVtable;
use crate::include::cppgc::custom_space::CustomSpaceBaseVtable;
use crate::include::cppgc::heap::HeapVtable;
use crate::include::cppgc::visitor::VisitorVtable;
use crate::include::libplatform::v8_tracing::{TraceBufferVtable, TraceWriterVtable};
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;
use crate::include::v8_cppgc::{CppHeapVtable, CustomSpaceStatisticsReceiverVtable};
use crate::include::v8_extension::ExtensionVtable;
use crate::include::v8_inspector::{
    StringBufferVtable, V8InspectorSessionInspectableVtable, V8InspectorSessionVtable, V8InspectorVtable,
    V8StackTraceVtable,
};
use crate::include::v8_platform::{
    ConvertableToTraceFormatVtable, IdleTaskVtable, JobHandleVtable, JobTaskVtable, PageAllocatorVtable,
    PlatformVtable, ScopedBlockingCallVtable, ScopedBoostablePriorityVtable, TaskVtable, TracingControllerVtable,
};
use crate::include::v8_profiler::{AllocationProfileVtable, DiscardedSamplesDelegateVtable, EmbedderGraphNodeVtable};
use crate::include::v8_script::{
    ExternalSourceStreamBaseVtable, ExternalSourceStreamVtable, FlexibleExternalSourceStreamVtable,
};
use crate::include::v8_statistics::MeasureMemoryDelegateVtable;
use crate::src::base::bounded_page_allocator::BoundedPageAllocatorVtable;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspaceVtable;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocatorVtable;
use crate::src::baseline::baseline_batch_compiler::JobDispatcherVtable;
use crate::src::builtins::builtins_trace::JsonTraceValueVtable;
use crate::src::codegen::compiler::SourceStreamVtable;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcherJobTaskVtable;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskExecutorCompileTaskVtable;
use crate::src::extensions::cputracemark_extension::CpuTraceMarkExtensionVtable;
use crate::src::extensions::externalize_string_extension::ExternalizeStringExtensionVtable;
use crate::src::extensions::gc_extension::GCExtensionVtable;
use crate::src::extensions::statistics_extension::StatisticsExtensionVtable;
use crate::src::extensions::trigger_failure_extension::TriggerFailureExtensionVtable;
use crate::src::heap::array_buffer_sweeper::SweepingJobVtable;
use crate::src::heap::concurrent_marking::{JobTaskMajorVtable, JobTaskMinorVtable};
use crate::src::heap::cppgc_internal::concurrent_marker::ConcurrentMarkingTaskVtable;
use crate::src::heap::cppgc_internal::gc_invoker::GCInvokerImplGCTaskVtable;
use crate::src::heap::cppgc_internal::marker::{IncrementalMarkingTaskVtable, WeakCallbackJobTaskVtable};
use crate::src::heap::cppgc_internal::marking_verifier::VerificationVisitorVtable;
use crate::src::heap::cppgc_internal::marking_visitor::ConcurrentMarkingVisitorVtable;
use crate::src::heap::cppgc_internal::sweeper::{ConcurrentSweepTaskVtable, IncrementalSweepTaskVtable};
use crate::src::heap::cppgc_js::cpp_heap::CollectCustomSpaceStatisticsAtLastGCTaskVtable;
use crate::src::heap::cppgc_js::unified_heap_marking_verifier::UnifiedHeapVerificationVisitorVtable;
use crate::src::heap::cppgc_js::unified_heap_marking_visitor::ConcurrentUnifiedHeapMarkingVisitorVtable;
use crate::src::heap::mark_compact::{PageEvacuationJobVtable, ParallelClearingJobVtable, PointersUpdatingJobVtable};
use crate::src::heap::scavenger::{QuarantinedPageSweeperJobTaskVtable, ScavengerJobTaskVtable};
use crate::src::heap::sweeper::{MajorSweeperJobVtable, MinorSweeperJobVtable};
use crate::src::inspector::string_util::{EmptyStringBufferVtable, StringBuffer16Vtable, StringBuffer8Vtable};
use crate::src::inspector::v8_heap_profiler_agent_impl::{
    HeapSnapshotProgressVtable, HeapSnapshotTaskVtable, InspectableHeapObjectVtable,
    V8HeapProfilerAgentImplGCTaskVtable,
};
use crate::src::inspector::v8_inspector_impl::EvaluateScopeTerminateTaskVtable;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImplVtable;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunnerVtable;
use crate::src::libplatform::default_job::{DefaultJobHandleVtable, DefaultJobWorkerVtable};
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerVtable;
use crate::src::logging::metrics::RecorderTaskVtable;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcherJobTaskVtable;
use crate::src::parsing::parallel_preparser::ParallelPreparserJobVtable;
use crate::src::profiler::profile_generator::CpuProfileMaxSamplesCallbackTaskVtable;
use crate::src::profiler::tracing_cpu_profiler::{RunInterruptsTaskVtable, TracingCpuProfilerImplVtable};
use crate::src::tracing::traced_value::TracedValueVtable;
use crate::src::wasm::module_compiler::{
    BackgroundCompileJobVtable, TriggerCodeCachingAfterTimeoutTaskVtable, ValidateFunctionsStreamingJobVtable,
};
use crate::src::wasm::module_decoder::ValidateFunctionsTaskVtable;
use crate::src::wasm::module_instantiate::WriteOutPGOTaskVtable;
use crate::src::wasm::wasm_serialization::DeserializeCodeTaskVtable;

#[inline]
pub unsafe fn __destroy_at_default_foreground_task_runner(__loc: Ptr<DefaultForegroundTaskRunner>) {
    ((*__loc.cast::<Ptr<DefaultForegroundTaskRunnerVtable>>()).destroy)(__loc.raw());
}

#[inline]
pub unsafe fn __destroy_at_default_worker_threads_task_runner(__loc: Ptr<DefaultWorkerThreadsTaskRunner>) {
    ((*__loc.cast::<Ptr<DefaultWorkerThreadsTaskRunnerVtable>>()).destroy)(__loc.raw());
}

impl default_delete<CustomSpaceBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CustomSpaceBase>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CustomSpaceBaseVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<heap::Heap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<heap::Heap>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<HeapVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Visitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Visitor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<VisitorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ConcurrentMarkingTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentMarkingTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ConcurrentMarkingTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentSweepTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ConcurrentSweepTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<VerificationVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VerificationVisitor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<VerificationVisitorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentMarkingVisitor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ConcurrentMarkingVisitorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<GCInvokerImplGCTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCInvokerImplGCTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<GCInvokerImplGCTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<IncrementalMarkingTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalMarkingTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<IncrementalMarkingTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<IncrementalSweepTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IncrementalSweepTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<IncrementalSweepTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<WeakCallbackJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WeakCallbackJobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<WeakCallbackJobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<AllocationProfile> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AllocationProfile>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<AllocationProfileVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ArrayBufferAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ArrayBufferAllocator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ArrayBufferAllocatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ConvertableToTraceFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConvertableToTraceFormat>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ConvertableToTraceFormatVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<CppHeap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CppHeap>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CppHeapVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<CustomSpaceStatisticsReceiver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CustomSpaceStatisticsReceiver>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CustomSpaceStatisticsReceiverVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DiscardedSamplesDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DiscardedSamplesDelegate>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DiscardedSamplesDelegateVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<EmbedderGraphNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmbedderGraphNode>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<EmbedderGraphNodeVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Extension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Extension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<IdleTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<IdleTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<IdleTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JobHandle> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobHandle>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JobHandleVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MeasureMemoryDelegate>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<MeasureMemoryDelegateVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<PageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageAllocator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PageAllocatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Platform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Platform>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PlatformVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ScopedBlockingCall> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopedBlockingCall>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ScopedBlockingCallVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ScopedBoostablePriority> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScopedBoostablePriority>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ScopedBoostablePriorityVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ExternalSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalSourceStream>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ExternalSourceStreamVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ExternalSourceStreamBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalSourceStreamBase>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ExternalSourceStreamBaseVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<FlexibleExternalSourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FlexibleExternalSourceStream>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<FlexibleExternalSourceStreamVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Task> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<Task>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TracingController> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TracingController>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TracingControllerVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<BoundedPageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BoundedPageAllocator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<BoundedPageAllocatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<EmulatedVirtualAddressSubspace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmulatedVirtualAddressSubspace>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<EmulatedVirtualAddressSubspaceVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<page_allocator::PageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<page_allocator::PageAllocator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<page_allocator::PageAllocatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<VirtualAddressSpacePageAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<VirtualAddressSpacePageAllocator>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<VirtualAddressSpacePageAllocatorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<CollectCustomSpaceStatisticsAtLastGCTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CollectCustomSpaceStatisticsAtLastGCTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CollectCustomSpaceStatisticsAtLastGCTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JsonTraceValue> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JsonTraceValue>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JsonTraceValueVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ParallelClearingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelClearingJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ParallelClearingJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<RunInterruptsTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RunInterruptsTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<RunInterruptsTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SourceStream> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SourceStream>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SourceStreamVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<UnifiedHeapVerificationVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<UnifiedHeapVerificationVisitor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<UnifiedHeapVerificationVisitorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SweepingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<SweepingJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SweepingJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JobTaskMajor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTaskMajor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JobTaskMajorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JobTaskMinor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobTaskMinor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JobTaskMinorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ConcurrentUnifiedHeapMarkingVisitor> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ConcurrentUnifiedHeapMarkingVisitor>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ConcurrentUnifiedHeapMarkingVisitorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<CpuProfileMaxSamplesCallbackTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuProfileMaxSamplesCallbackTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CpuProfileMaxSamplesCallbackTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<CpuTraceMarkExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<CpuTraceMarkExtension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<CpuTraceMarkExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ExternalizeStringExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ExternalizeStringExtension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ExternalizeStringExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<GCExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<GCExtension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<GCExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<LazyCompileDispatcherJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LazyCompileDispatcherJobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<LazyCompileDispatcherJobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<memory_measurement::MeasureMemoryDelegate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<memory_measurement::MeasureMemoryDelegate>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<memory_measurement::MeasureMemoryDelegateVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<OptimizingCompileTaskExecutorCompileTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<OptimizingCompileTaskExecutorCompileTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<OptimizingCompileTaskExecutorCompileTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<PageEvacuationJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PageEvacuationJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PageEvacuationJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ParallelPreparserJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ParallelPreparserJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ParallelPreparserJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<PointersUpdatingJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PointersUpdatingJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<PointersUpdatingJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<QuarantinedPageSweeperJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<QuarantinedPageSweeperJobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<QuarantinedPageSweeperJobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ScavengerJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ScavengerJobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ScavengerJobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<StatisticsExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StatisticsExtension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StatisticsExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<MajorSweeperJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MajorSweeperJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<MajorSweeperJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<MinorSweeperJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MinorSweeperJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<MinorSweeperJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TracingCpuProfilerImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TracingCpuProfilerImpl>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TracingCpuProfilerImplVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TriggerFailureExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TriggerFailureExtension>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TriggerFailureExtensionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<JobDispatcher> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<JobDispatcher>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<JobDispatcherVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<MaglevConcurrentDispatcherJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MaglevConcurrentDispatcherJobTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<MaglevConcurrentDispatcherJobTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<RecorderTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RecorderTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<RecorderTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<BackgroundCompileJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<BackgroundCompileJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<BackgroundCompileJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TriggerCodeCachingAfterTimeoutTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TriggerCodeCachingAfterTimeoutTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TriggerCodeCachingAfterTimeoutTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<ValidateFunctionsTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ValidateFunctionsTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ValidateFunctionsTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<WriteOutPGOTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WriteOutPGOTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<WriteOutPGOTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DeserializeCodeTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DeserializeCodeTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DeserializeCodeTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<OffsetsProvider> {
    #[inline]
    pub unsafe fn call_offsets_provider(self, __ptr: Ptr<OffsetsProvider>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ValidateFunctionsStreamingJob> {
    #[inline]
    pub unsafe fn call_validate_functions_streaming_job(self, __ptr: Ptr<ValidateFunctionsStreamingJob>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<ValidateFunctionsStreamingJobVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DefaultJobHandle> {
    #[inline]
    pub unsafe fn call_default_job_handle(self, __ptr: Ptr<DefaultJobHandle>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DefaultJobHandleVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<DefaultJobWorker> {
    #[inline]
    pub unsafe fn call_default_job_worker(self, __ptr: Ptr<DefaultJobWorker>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DefaultJobWorkerVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TraceBuffer> {
    #[inline]
    pub unsafe fn call_trace_buffer(self, __ptr: Ptr<TraceBuffer>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TraceBufferVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TraceWriter> {
    #[inline]
    pub unsafe fn call_trace_writer(self, __ptr: Ptr<TraceWriter>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TraceWriterVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<v8_tracing::TracingController> {
    #[inline]
    pub unsafe fn call_tracing_controller(self, __ptr: Ptr<v8_tracing::TracingController>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<v8_tracing::TracingControllerVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<TracedValue> {
    #[inline]
    pub unsafe fn call_traced_value(self, __ptr: Ptr<TracedValue>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<TracedValueVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<EmptyStringBuffer> {
    #[inline]
    pub unsafe fn call_empty_string_buffer(self, __ptr: Ptr<EmptyStringBuffer>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<EmptyStringBufferVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<HeapSnapshotProgress> {
    #[inline]
    pub unsafe fn call_heap_snapshot_progress(self, __ptr: Ptr<HeapSnapshotProgress>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<HeapSnapshotProgressVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<InspectableHeapObject> {
    #[inline]
    pub unsafe fn call_inspectable_heap_object(self, __ptr: Ptr<InspectableHeapObject>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<InspectableHeapObjectVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<StringBuffer16> {
    #[inline]
    pub unsafe fn call_string_buffer16(self, __ptr: Ptr<StringBuffer16>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StringBuffer16Vtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<StringBuffer8> {
    #[inline]
    pub unsafe fn call_string_buffer8(self, __ptr: Ptr<StringBuffer8>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StringBuffer8Vtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<StringBuffer> {
    #[inline]
    pub unsafe fn call_string_buffer(self, __ptr: Ptr<StringBuffer>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<StringBufferVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8HeapProfilerAgentImplGCTask> {
    #[inline]
    pub unsafe fn call_gc_task(self, __ptr: Ptr<V8HeapProfilerAgentImplGCTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8HeapProfilerAgentImplGCTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<HeapSnapshotTask> {
    #[inline]
    pub unsafe fn call_heap_snapshot_task(self, __ptr: Ptr<HeapSnapshotTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<HeapSnapshotTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8Inspector> {
    #[inline]
    pub unsafe fn call_v8_inspector(self, __ptr: Ptr<V8Inspector>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8InspectorVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<EvaluateScopeTerminateTask> {
    #[inline]
    pub unsafe fn call_terminate_task(self, __ptr: Ptr<EvaluateScopeTerminateTask>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<EvaluateScopeTerminateTaskVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8InspectorSessionInspectable> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_inspectable(self, __ptr: Ptr<V8InspectorSessionInspectable>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8InspectorSessionInspectableVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8InspectorSession> {
    #[inline]
    pub unsafe fn call_v8_inspector_session(self, __ptr: Ptr<V8InspectorSession>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8InspectorSessionVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn call_v8_inspector_session_impl(self, __ptr: Ptr<V8InspectorSessionImpl>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8InspectorSessionImplVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8StackTrace> {
    #[inline]
    pub unsafe fn call_v8_stack_trace(self, __ptr: Ptr<V8StackTrace>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8StackTraceVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<V8StackTraceImpl> {
    #[inline]
    pub unsafe fn call_v8_stack_trace_impl(self, __ptr: Ptr<V8StackTraceImpl>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<V8StackTraceImplVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<SearchMatch> {
    #[inline]
    pub unsafe fn call_search_match(self, __ptr: Ptr<SearchMatch>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<SearchMatchVtable>>()).delete)(__ptr.raw());
        }
    }
}

impl default_delete<Domain> {
    #[inline]
    pub unsafe fn call_domain(self, __ptr: Ptr<Domain>) {
        if !__ptr.is_null() {
            ((*__ptr.cast::<Ptr<DomainVtable>>()).delete)(__ptr.raw());
        }
    }
}

#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: Ptr<ScriptStreamingData>,
    isolate: Ptr<isolate::Isolate>,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: Ptr<CompilationDetails>,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()).cast::<BackgroundCompileTask>();
    p.construct_with_streamed_data(
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: Ptr<isolate::Isolate>,
    code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
) -> unique_ptr<JitLogger, default_delete<JitLogger>> {
    let p = rt::operator_new(size_of::<JitLogger>()).cast::<JitLogger>();
    p.construct(isolate, code_event_handler);
    unique_ptr::with_ptr(p)
}
