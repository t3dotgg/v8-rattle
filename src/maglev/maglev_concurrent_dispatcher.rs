// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-concurrent-dispatcher.cc, src/maglev/maglev-concurrent-dispatcher.h

use std::ptr;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, eq_unique_ptr, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_519_VALUE, SOURCE_LOCATION_IMPL_68_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, Stack, default_current_frame_address};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::vector_of;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::compiler::{
    CompilationJobState, CompilationJobStatus, Compiler, OptimizedCompilationJob, is_maglev_enabled,
};
use crate::src::common::globals::{BlockingBehavior, CachedTieringDecision, RELAXED_LOAD, ThreadKind};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::init::v8::V8;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::maglev::maglev_compilation_info::{MaglevCompilationInfo, flags_might_enable_maglev_tracing};
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::maglev::maglev_pipeline_statistics::MaglevPipelineStatistics;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::locked_queue::LockedQueue;
use crate::src::utils::utils::{BytecodeOffset, printf};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

/// The job is a single actual compilation task.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationJob {
    pub base: OptimizedCompilationJob,
    pub bailout_reason: BailoutReason,
    pub info: unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
    /// TODO(pthier): Gather more fine grained stats for maglev compilation.
    /// Currently only totals are collected.
    pub zone_stats: ZoneStats,
    pub pipeline_statistics: unique_ptr<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>,
}

rt::derives!(MaglevCompilationJob, base: OptimizedCompilationJob);

impl MaglevCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MaglevCompilationJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<MaglevCompilationInfo> { self.info.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationJobVtable {
    pub destroy: unsafe fn(*mut MaglevCompilationJob),
    pub delete: unsafe fn(*mut MaglevCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut MaglevCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut MaglevCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut MaglevCompilationJob, *mut Isolate) -> u32,
}

pub static MAGLEV_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<MaglevCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MaglevCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
            finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
        },
    },));

/// The public API for Maglev concurrent compilation.
/// Keep this as minimal as possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher {
    pub isolate: Ptr<Isolate>,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub incoming_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
    pub outgoing_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
    pub destruction_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
}

impl MaglevConcurrentDispatcher {
    #[inline]
    pub unsafe fn is_enabled(&self) -> bool { self.job_handle.to_bool() }
}

impl JSHeapBroker {
    /// TODO(v8:7700): Refactor this once the broker is no longer
    /// Turbofan-specific.
    pub unsafe fn attach_local_isolate_for_maglev(
        &self,
        info: Ptr<MaglevCompilationInfo>,
        local_isolate: Ptr<LocalIsolate>,
    ) {
        rt::dcheck!(self.local_isolate.is_null());
        self.m().local_isolate = local_isolate;
        rt::dcheck!(!self.local_isolate.is_null());
        self.local_isolate.heap_mut().attach_persistent_handles(info.detach_persistent_handles());
    }

    pub unsafe fn detach_local_isolate_for_maglev(&self, info: Ptr<MaglevCompilationInfo>) {
        // DCHECK_NULL(ph);
        rt::dcheck!(!self.local_isolate.is_null());
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = self.local_isolate.heap_mut().detach_persistent_handles());
        self.m().local_isolate = Ptr::null();
        info.set_persistent_handles(ph.p());
    }
}

pub static MAGLEV_COMPILER_NAME: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Maglev"));

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub info: Ptr<MaglevCompilationInfo>,
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(info: Ptr<MaglevCompilationInfo>, local_isolate: Ptr<LocalIsolate>) -> Self {
        let this = Self { info };
        this.info.broker().attach_local_isolate_for_maglev(this.info, local_isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.info.broker().detach_local_isolate_for_maglev(self.info); }
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::destroy(&*this) }
}

impl MaglevCompilationJob {
    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        function: Handle_2<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::new_without_broker(isolate, function, osr_offset));
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(isolate, info.p());
        unique_ptr::with_ptr(p)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_pipeline_statistics(
    isolate: Ptr<Isolate>,
    compilation_info: Ptr<MaglevCompilationInfo>,
    zone_stats: Ptr<ZoneStats>,
) -> Ptr<MaglevPipelineStatistics> {
    let mut pipeline_stats: Ptr<MaglevPipelineStatistics> = Ptr::null();
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC95.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
            .dyn_get_category_group_enabled(c"disabled-by-default-v8.maglev".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC95.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.maglev_stats.to_value() || V8_FLAGS.maglev_stats_nvp.to_value() {
        let p = Malloced::operator_new(size_of::<MaglevPipelineStatistics>()).cast::<MaglevPipelineStatistics>();
        p.construct(compilation_info, isolate.get_maglev_statistics(), zone_stats);
        pipeline_stats = p;
    }
    pipeline_stats
}

pub static TRACE_EVENT_UNIQUE_ATOMIC95: rt::Global<isize> = rt::Global::new(0);

impl MaglevCompilationJob {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        info: Ptr<unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>>,
    ) {
        *self.p().cast::<OptimizedCompilationJob>().m() =
            OptimizedCompilationJob::new(MAGLEV_COMPILER_NAME.p().cast(), CompilationJobState::ReadyToPrepare);
        self.m().vptr = Ptr::new(rt::table!(MAGLEV_COMPILATION_JOB_VTABLE));
        self.m().bailout_reason = BailoutReason::NoReason;
        self.m().info = unique_ptr::new_move(info);
        self.zone_stats.construct(isolate.allocator());
        self.m().pipeline_statistics =
            unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>::with_ptr(
                create_pipeline_statistics(isolate, self.info.get(), self.zone_stats.p()),
            );
        rt::dcheck!(is_maglev_enabled());
    }

    pub unsafe fn destroy(&self) {
        self.pipeline_statistics.destroy::<(), (), (), ()>();
        self.zone_stats.destroy();
        self.info.destroy::<(), (), (), ()>();
        OptimizedCompilationJob::destroy(self);
    }

    pub unsafe fn abort_optimization(&self, isolate: Ptr<Isolate>, reason: BailoutReason) -> CompilationJobStatus {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        self.m().bailout_reason = reason;
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(self.function().shared(), isolate);
        shared.disable_optimization(isolate, reason);
        self.update_state(CompilationJobStatus::FAILED, CompilationJobState::Failed)
    }

    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        if self.function().shared().get_bytecode_array_isolate(isolate).length()
            > V8_FLAGS.max_maglev_optimized_bytecode_size.to_value()
        {
            return self.abort_optimization(isolate, BailoutReason::FunctionTooBig);
        }
        self.begin_phase_kind(c"V8.MaglevPrepareJob".p());
        if self.info().collect_source_positions() {
            SharedFunctionInfo::ensure_source_positions_available(
                isolate,
                DirectHandle::from_handle(handle::<_, Handle_2<SharedFunctionInfo>>(self.function().shared(), isolate)),
            );
        }
        if self.info().is_tracing_enabled() || self.info().trace_json_enabled() {
            // Warm up the CodeTracer on the main thread to avoid a data race if it is
            // initialized on the background thread.
            isolate.get_code_tracer();
        }
        synchronization_point!(string_view::of(c"MaglevPrepareJob"));
        self.end_phase_kind();
        // TODO(v8:7700): Actual return codes.
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        self.begin_phase_kind(c"V8.MaglevExecuteJob".p());
        synchronization_point!(string_view::of(c"MaglevExecuteJob"));
        self.info().create_broker(local_isolate.get_main_thread_isolate_unsafe());
        let success: bool;
        {
            let _scope = rt::scoped(LocalIsolateScope::new(self.info(), local_isolate));
            {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                self.info().initialize_broker();
            }
            success = MaglevCompiler::compile(local_isolate, self.info());
            if !success {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                self.info().broker().detach_canonical_handles_maglev_compilation_info(self.info());
            }
        }
        self.end_phase_kind();
        if !success {
            self.pipeline_statistics.reset::<(), (), (), ()>(Ptr::null());
            self.info().release_broker_and_zone();
            self.m().bailout_reason = BailoutReason::MaglevGraphBuildingFailed;
            return CompilationJobStatus::FAILED;
        }
        // TODO(v8:7700): Actual return codes.
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        self.begin_phase_kind(c"V8.MaglevFinalizeJob".p());
        let mut code = Handle_2::<Code>::new();
        let pair { first: maybe_code, second: bailout_reason } = MaglevCompiler::generate_code(isolate, self.info());
        if !maybe_code.to_handle(code.p()) {
            self.end_phase_kind();
            self.m().bailout_reason = bailout_reason;
            return CompilationJobStatus::FAILED;
        }
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if V8_FLAGS.profile_guided_optimization.to_value()
            && self.info().could_not_inline_all_candidates()
            && !matches!(
                self.info().toplevel_function().shared().cached_tiering_decision(),
                CachedTieringDecision::DelayMaglev
            )
        {
            self.info().toplevel_function().shared().set_cached_tiering_decision(CachedTieringDecision::Normal);
        }
        self.info().set_code(code);
        if V8_FLAGS.maglev_build_code_on_background.to_value() {
            self.register_weak_objects_in_optimized_code(
                isolate,
                DirectHandle::from_handle(self.info().broker().target_native_context().object()),
                DirectHandle::from_handle(code),
                self.info().code_generator().retained_maps(),
            );
        } else {
            rt::object!(
                SmallVector<Handle_2<Map>, 8>,
                maps = OptimizedCompilationJob::collect_retained_maps(
                    <DirectHandle<Code>>::from_handle(code),
                    self.info().detach_canonical_handles()
                )
            );
            self.register_weak_objects_in_optimized_code(
                isolate,
                DirectHandle::from_handle(self.info().broker().target_native_context().object()),
                DirectHandle::from_handle(code),
                vector_of::<_, Handle_2<Map>, SmallVector<Handle_2<Map>, 8>>(maps).to_vector(),
            );
        }
        self.end_phase_kind();
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn dispose_on_main_thread(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = self.info().detach_canonical_handles());
        if canonical_handles.to_bool() {
            canonical_handles.clear();
        }
    }

    pub unsafe fn code(&self) -> MaybeHandle<Code> { self.info.get_code() }

    pub unsafe fn function(&self) -> Handle_2<JSFunction> { self.info.toplevel_function() }

    pub unsafe fn osr_offset(&self) -> BytecodeOffset { self.info.toplevel_osr_offset() }

    pub unsafe fn is_osr(&self) -> bool { self.info.toplevel_is_osr() }

    pub unsafe fn specialize_to_function_context(&self) -> bool { self.info.specialize_to_function_context() }

    pub unsafe fn record_compilation_stats(&self, isolate: Ptr<Isolate>) {
        // Don't record samples from machines without high-resolution timers,
        // as that can cause serious reporting issues. See the thread at
        // http://g/chrome-metrics-team/NwwJEyL8odU/discussion for more details.
        if TimeTicks::is_high_resolution() {
            let counters = isolate.counters();
            counters.maglev_optimize_prepare().add_sample(self.time_taken_to_prepare.in_microseconds() as i32);
            counters.maglev_optimize_execute().add_sample(self.time_taken_to_execute.in_microseconds() as i32);
            counters.maglev_optimize_finalize().add_sample(self.time_taken_to_finalize.in_microseconds() as i32);
            counters.maglev_optimize_total_time().add_sample(self.elapsed_time().in_microseconds() as i32);
        }
        if V8_FLAGS.trace_opt_stats.to_value() {
            *COMPILATION_TIME.p().m() += self.time_taken_to_prepare.in_milliseconds_f()
                + self.time_taken_to_execute.in_milliseconds_f()
                + self.time_taken_to_finalize.in_milliseconds_f();
            *COMPILED_FUNCTIONS.p().m() = (*COMPILED_FUNCTIONS.p()).wrapping_add(1);
            let v = self.function().shared().source_size();
            *CODE_SIZE.p().m() = (*CODE_SIZE.p()).wrapping_add(v);
            printf(
                c"[maglev] Compiled: %d functions with %d byte source size in %fms.\n".p(),
                rt::va!(*COMPILED_FUNCTIONS.p(), *CODE_SIZE.p(), *COMPILATION_TIME.p()),
            );
        }
    }
}

pub static COMPILATION_TIME: rt::Global<f64> = rt::Global::new(0.0);

pub static COMPILED_FUNCTIONS: rt::Global<i32> = rt::Global::new(0);

pub static CODE_SIZE: rt::Global<i32> = rt::Global::new(0);

impl MaglevCompilationJob {
    /// Intended for use as a globally unique id in trace events.
    pub unsafe fn trace_id(&self) -> usize {
        // Xor together the this pointer, the info pointer, and the top level
        // function's Handle address, to try to make the id more unique on platforms
        // where just the `this` pointer is likely to be reused.
        self.p().raw() as usize
            ^ self.info.get().raw() as usize
            ^ self.info.toplevel_function().base.address()
            ^ self.info.toplevel_function().shared().function_literal_id(RELAXED_LOAD) as usize
    }

    pub unsafe fn begin_phase_kind(&self, name: Ptr<i8>) {
        if !eq_unique_ptr(self.pipeline_statistics, Ptr::null()) {
            self.pipeline_statistics.begin_phase_kind(name);
        }
    }

    pub unsafe fn end_phase_kind(&self) {
        if !eq_unique_ptr(self.pipeline_statistics, Ptr::null()) {
            self.pipeline_statistics.end_phase_kind();
        }
    }
}

/// The JobTask is posted to V8::get_current_platform(). It's responsible for
/// processing the incoming queue on a worker thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcherJobTask {
    pub base: JobTask,
    pub dispatcher: Ptr<MaglevConcurrentDispatcher>,
}

rt::derives!(MaglevConcurrentDispatcherJobTask, base: JobTask);

impl MaglevConcurrentDispatcherJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<MaglevConcurrentDispatcherJobTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(dispatcher: Ptr<MaglevConcurrentDispatcher>) -> Self {
        let mut this = Self { base: JobTask::new(), dispatcher };
        this.vptr = Ptr::new(rt::table!(MAGLEV_CONCURRENT_DISPATCHER_JOB_TASK_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        if self.incoming_queue().is_empty() && self.destruction_queue().is_empty() {
            return;
        }
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate(),
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        rt::dcheck!(local_isolate.heap_mut().is_parked());
        let _job_to_destruct =
            rt::scoped(unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
        while !delegate.should_yield() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.destruction_queue().dequeue(job.p()) {
                // Maglev jobs aren't cheap to destruct, so destroy them here in the
                // background thread rather than on the main thread. They go first:
                // that takes a small part of the time that a compilation does, and
                // each holds all of its memory until then. Behind the compilations,
                // hundreds of them pile up while the threads are busy.
                // DCHECK_NOT_NULL(job);
                job.reset::<(), (), (), ()>(Ptr::null());
            } else if self.incoming_queue().dequeue(job.p()) {
                // DCHECK_NOT_NULL(job);
                let status = job.execute_job(local_isolate.runtime_call_stats(), local_isolate);
                // A retry leaves the job in ReadyToExecute, which finalization cannot
                // handle, so it must never reach the outgoing queue.
                let _cmp = !matches!(status, CompilationJobStatus::RETRY_ON_MAIN_THREAD);
                rt::check!(_cmp, v8_fatal, c"status != CompilationJob::RETRY_ON_MAIN_THREAD");
                self.outgoing_queue().enqueue(unique_ptr::new_move(job.p()));
                // Requests the interrupt that finalizes the job on the main thread,
                // which happens even in case of failure.
                // TODO(victorgomes): Consider renaming this to
                // RequestMaglevJobFinalization.
                self.isolate().stack_guard().request_install_maglev_code();
            } else {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let num_tasks =
            self.incoming_queue().size().wrapping_add(self.destruction_queue().size()).wrapping_add(worker_count);
        let max_threads = V8_FLAGS.concurrent_maglev_max_threads.to_value() as usize;
        if max_threads > 0 {
            return max_threads.min(num_tasks);
        }
        num_tasks
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.dispatcher.isolate }

    #[inline]
    pub unsafe fn incoming_queue(
        &self,
    ) -> Ptr<LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>> {
        self.dispatcher.incoming_queue.p()
    }

    #[inline]
    pub unsafe fn outgoing_queue(
        &self,
    ) -> Ptr<LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>> {
        self.dispatcher.outgoing_queue.p()
    }

    #[inline]
    pub unsafe fn destruction_queue(
        &self,
    ) -> Ptr<LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>> {
        self.dispatcher.destruction_queue.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcherJobTaskVtable {
    pub destroy: unsafe fn(*mut MaglevConcurrentDispatcherJobTask),
    pub delete: unsafe fn(*mut MaglevConcurrentDispatcherJobTask),
    pub run: unsafe fn(*mut MaglevConcurrentDispatcherJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const MaglevConcurrentDispatcherJobTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static MAGLEV_CONCURRENT_DISPATCHER_JOB_TASK_VTABLE: rt::Const<(
    rt::VTable<MaglevConcurrentDispatcherJobTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevConcurrentDispatcherJobTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl MaglevConcurrentDispatcher {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.incoming_queue.construct();
        self.outgoing_queue.construct();
        self.destruction_queue.construct();
        let mut enable = V8_FLAGS.concurrent_recompilation.to_value() && is_maglev_enabled();
        if enable {
            if flags_might_enable_maglev_tracing() {
                OS::print_error(c"Concurrent maglev has been disabled for tracing.\n".p(), rt::va!());
                enable = false;
            }
        }
        if enable {
            let priority: TaskPriority = if V8_FLAGS.concurrent_maglev_high_priority_threads.to_value() {
                TaskPriority::UserBlocking
            } else {
                TaskPriority::UserVisible
            };
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    V8::get_current_platform().post_job(
                        priority,
                        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                            &mut rt::scoped(make_unique::<
                                _,
                                unique_ptr<
                                    MaglevConcurrentDispatcherJobTask,
                                    default_delete<MaglevConcurrentDispatcherJobTask>,
                                >,
                            >(MaglevConcurrentDispatcherJobTask::new(
                                self.p(),
                            )))
                            .0,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_519_VALUE.p() }),
                    ),
                )
                .0,
            ));
            rt::dcheck!(self.is_enabled());
            // DCHECK(!is_enabled());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        if self.is_enabled() && self.job_handle.is_valid() {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            self.job_handle.cancel();
        }
        self.destruction_queue.destroy();
        self.outgoing_queue.destroy();
        self.incoming_queue.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Called from the main thread.
    pub unsafe fn enqueue_job(&self, job: Ptr<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>) {
        rt::dcheck!(self.is_enabled());
        self.incoming_queue.enqueue(unique_ptr::new_move(job));
        self.job_handle.notify_concurrency_increase();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Called from the main thread.
    pub unsafe fn finalize_finished_jobs(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        while !self.outgoing_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            self.outgoing_queue.dequeue(job.p());
            Compiler::finalize_maglev_compilation_job(job.get(), self.isolate);
            job.dispose_on_main_thread(self.isolate);
            if V8_FLAGS.maglev_destroy_on_background.to_value() {
                // Maglev jobs aren't cheap to destruct, so re-enqueue them for
                // destruction on a background thread.
                self.destruction_queue.enqueue(unique_ptr::new_move(job.p()));
                self.job_handle.notify_concurrency_increase();
            } else {
                job.reset::<(), (), (), ()>(Ptr::null());
            }
        }
    }

    pub unsafe fn await_compile_jobs(&self) {
        // Use Join to wait until there are no more queued or running jobs.
        self.isolate
            .main_thread_local_isolate()
            .execute_main_thread_while_parked(AwaitCompileJobsClosure { this_: self.p() });
        // Join kills the job handle, so drop it and post a new one.
        let priority: TaskPriority = if V8_FLAGS.concurrent_maglev_high_priority_threads.to_value() {
            TaskPriority::UserBlocking
        } else {
            TaskPriority::UserVisible
        };
        self.job_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                V8::get_current_platform().post_job(
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<
                                MaglevConcurrentDispatcherJobTask,
                                default_delete<MaglevConcurrentDispatcherJobTask>,
                            >,
                        >(MaglevConcurrentDispatcherJobTask::new(self.p())))
                        .0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_68_VALUE.p() }),
                ),
            )
            .0,
        ));
        // DCHECK(incoming_queue.is_empty());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitCompileJobsClosure {
    pub this_: Ptr<MaglevConcurrentDispatcher>,
}

#[cfg(not(feature = "libv8.so"))]
impl AwaitCompileJobsClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.job_handle.join(); }
}

#[cfg(not(feature = "libv8.so"))]
impl MaglevConcurrentDispatcher {
    pub unsafe fn flush(&self, behavior: BlockingBehavior) {
        while !self.incoming_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.incoming_queue.dequeue(job.p()) {
                Compiler::dispose_maglev_compilation_job(job.get(), self.isolate);
            }
        }
        while !self.destruction_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            self.destruction_queue.dequeue(job.p());
        }
        if matches!(behavior, BlockingBehavior::Block) && self.job_handle.is_valid() {
            self.await_compile_jobs();
        }
        while !self.outgoing_queue.is_empty() {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if self.outgoing_queue.dequeue(job.p()) {
                Compiler::dispose_maglev_compilation_job(job.get(), self.isolate);
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/maglev/maglev_concurrent_dispatcher.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
