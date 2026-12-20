// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-concurrent-dispatcher.cc, src/maglev/maglev-concurrent-dispatcher.h

use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{Delete, default_delete, eq_unique_ptr, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_415_VALUE, SOURCE_LOCATION_IMPL_600_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, Stack};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::synchronization_point_support::synchronization_point;
use crate::src::base::vector::vector_of;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::compiler::{
    CompilationJob, CompilationJobState, CompilationJobStatus, Compiler, OptimizedCompilationJob, is_maglev_enabled,
};
use crate::src::common::globals::{BlockingBehavior, CachedTieringDecision, RELAXED_LOAD, ThreadKind};
use crate::src::compiler::heap_refs::{NativeContextRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::copies::base::logging::cmp_ne_impl_compilation_job_status;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{Call, LocalIsolate};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::{MaglevCompilationInfo, flags_might_enable_maglev_tracing};
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::maglev::maglev_pipeline_statistics::MaglevPipelineStatistics;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::NativeContext;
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
use crate::src::utils::utils::{BytecodeOffset, print_f};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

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

impl MaglevCompilationJob {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MaglevCompilationJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).info.get() }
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
        type_info: std::ptr::null(),
        slots: MaglevCompilationJobVtable {
            destroy: MaglevCompilationJob::destroy,
            delete: |p0| unsafe {
                MaglevCompilationJob::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            prepare_job_impl: |p0, p1| unsafe { MaglevCompilationJob::prepare_job_impl(p0, p1) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { MaglevCompilationJob::execute_job_impl(p0, p1, p2) as u32 },
            finalize_job_impl: |p0, p1| unsafe { MaglevCompilationJob::finalize_job_impl(p0, p1) as u32 },
        },
    },));

rt::forward!(MaglevCompilationJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// The public API for Maglev concurrent compilation.
/// Keep this as minimal as possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher {
    pub isolate: *mut Isolate,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub incoming_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
    pub outgoing_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
    pub destruction_queue: LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>,
}

impl MaglevConcurrentDispatcher {
    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { (*this).job_handle.to_bool() }
}

impl JSHeapBroker {
    /// TODO(v8:7700): Refactor this once the broker is no longer
    /// Turbofan-specific.
    pub unsafe fn attach_local_isolate_for_maglev(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).local_isolate = local_isolate;
        LocalHeap::attach_persistent_handles(
            LocalIsolate::heap_mut((*this).local_isolate),
            MaglevCompilationInfo::detach_persistent_handles(info),
        );
    }

    pub unsafe fn detach_local_isolate_for_maglev(this: *mut Self, info: *mut MaglevCompilationInfo) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = LocalHeap::detach_persistent_handles(LocalIsolate::heap_mut((*this).local_isolate)));
        (*this).local_isolate = std::ptr::null_mut::<LocalIsolate>();
        MaglevCompilationInfo::set_persistent_handles(info, &raw mut ph);
    }
}

pub static MAGLEV_COMPILER_NAME: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Maglev"));

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub info: *mut MaglevCompilationInfo,
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(info: *mut MaglevCompilationInfo, local_isolate: *mut LocalIsolate) -> Self {
        let this = Self { info };
        JSHeapBroker::attach_local_isolate_for_maglev(
            MaglevCompilationInfo::broker(this.info),
            this.info,
            local_isolate,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSHeapBroker::detach_local_isolate_for_maglev(MaglevCompilationInfo::broker((*this).info), (*this).info);
    }
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::destroy(this) }
}

impl MaglevCompilationJob {
    pub unsafe fn make(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(isolate, function, osr_offset));
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, isolate, &raw mut info);
        unique_ptr::with_p(p)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_pipeline_statistics(
    isolate: *mut Isolate,
    compilation_info: *mut MaglevCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut MaglevPipelineStatistics {
    let mut pipeline_stats: *mut MaglevPipelineStatistics = std::ptr::null_mut::<MaglevPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC94.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"disabled-by-default-v8.maglev".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC94.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    let tracing_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0;
    if tracing_enabled || V8_FLAGS.maglev_stats.to_bool() || V8_FLAGS.maglev_stats_nvp.to_bool() {
        let p = Malloced::operator_new(size_of::<MaglevPipelineStatistics>()) as *mut MaglevPipelineStatistics;
        MaglevPipelineStatistics::construct(p, compilation_info, Isolate::get_maglev_statistics(isolate), zone_stats);
        pipeline_stats = p;
    }
    pipeline_stats
}

pub static TRACE_EVENT_UNIQUE_ATOMIC94: rt::Global<isize> = rt::Global::new(0);

impl MaglevCompilationJob {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        info: *mut unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
    ) {
        *(this as *mut OptimizedCompilationJob) =
            OptimizedCompilationJob::new(MAGLEV_COMPILER_NAME.p() as *const i8, CompilationJobState::ReadyToPrepare);
        (*this).base.base.vptr = rt::table!(MAGLEV_COMPILATION_JOB_VTABLE);
        (*this).bailout_reason = BailoutReason::NoReason;
        (*this).info = unique_ptr::<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>::new_move(info);
        ZoneStats::construct(&raw mut (*this).zone_stats, Isolate::allocator(isolate));
        (*this).pipeline_statistics =
            unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>::with_p(
                create_pipeline_statistics(isolate, (*this).info.get(), &raw mut (*this).zone_stats),
            );
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>::destroy_6::<Malloced>(
            &raw mut (*this).pipeline_statistics,
        );
        ZoneStats::destroy(&raw mut (*this).zone_stats);
        unique_ptr::<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>::destroy_2::<()>(
            &raw mut (*this).info,
        );
        OptimizedCompilationJob::destroy(this as *mut OptimizedCompilationJob);
    }

    pub unsafe fn abort_optimization(
        this: *mut Self,
        isolate: *mut Isolate,
        reason: BailoutReason,
    ) -> CompilationJobStatus {
        (*this).bailout_reason = reason;
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(Self::function(this).arrow().arrow()),
            isolate,
        );
        SharedFunctionInfo::disable_optimization(shared.arrow().arrow().arrow(), isolate, reason);
        CompilationJob::update_state(
            this as *mut CompilationJob,
            CompilationJobStatus::FAILED,
            CompilationJobState::Failed,
        )
    }

    pub unsafe fn prepare_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        if BytecodeArray::length(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(Self::function(this).arrow().arrow()).arrow(),
                isolate,
            )
            .arrow(),
        ) > V8_FLAGS.max_maglev_optimized_bytecode_size.to_i32()
        {
            return Self::abort_optimization(this, isolate, BailoutReason::FunctionTooBig);
        }
        Self::begin_phase_kind(this, c"V8.MaglevPrepareJob".as_ptr());
        if MaglevCompilationInfo::collect_source_positions(Self::info(this)) {
            SharedFunctionInfo::ensure_source_positions_available(
                isolate,
                DirectHandle::<SharedFunctionInfo>::from_handle(SharedFunctionInfoRef::object(
                    &MaglevCompilationUnit::shared_function_info(MaglevCompilationInfo::toplevel_compilation_unit(
                        Self::info(this),
                    )),
                )),
            );
        }
        if MaglevCompilationInfo::is_tracing_enabled(Self::info(this))
            || MaglevCompilationInfo::trace_json_enabled(Self::info(this))
        {
            // Warm up the CodeTracer on the main thread to avoid a data race if it is
            // initialized on the background thread.
            Isolate::get_code_tracer(isolate);
        }
        synchronization_point!(string_view::of(c"MaglevPrepareJob"));
        Self::end_phase_kind(this);
        // TODO(v8:7700): Actual return codes.
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn execute_job_impl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJobStatus {
        Self::begin_phase_kind(this, c"V8.MaglevExecuteJob".as_ptr());
        synchronization_point!(string_view::of(c"MaglevExecuteJob"));
        let success: bool;
        {
            let _scope = rt::scoped(LocalIsolateScope::new(Self::info(this), local_isolate));
            success = MaglevCompiler::compile(local_isolate, Self::info(this));
            if !success {
                rt::object!(unparked_scope = UnparkedScopeIfNeeded::construct_with_local_isolate(local_isolate, true));
                JSHeapBroker::detach_canonical_handles::<MaglevCompilationInfo>(
                    MaglevCompilationInfo::broker(Self::info(this)),
                    Self::info(this),
                );
            }
        }
        Self::end_phase_kind(this);
        if !success {
            unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>::reset_ptr_3::<Malloced>(
                &raw mut (*this).pipeline_statistics,
                std::ptr::null_mut::<MaglevPipelineStatistics>(),
            );
            MaglevCompilationInfo::release_broker_and_zone(Self::info(this));
            (*this).bailout_reason = BailoutReason::MaglevGraphBuildingFailed;
            return CompilationJobStatus::FAILED;
        }
        // TODO(v8:7700): Actual return codes.
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn finalize_job_impl(this: *mut Self, isolate: *mut Isolate) -> CompilationJobStatus {
        Self::begin_phase_kind(this, c"V8.MaglevFinalizeJob".as_ptr());
        let mut code = Handle::<Code>::new();
        let pair { first: maybe_code, second: bailout_reason } =
            MaglevCompiler::generate_code(isolate, Self::info(this));
        if !maybe_code.to_handle(&raw mut code) {
            Self::end_phase_kind(this);
            (*this).bailout_reason = bailout_reason;
            return CompilationJobStatus::FAILED;
        }
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if V8_FLAGS.profile_guided_optimization.to_bool()
            && MaglevCompilationInfo::could_not_inline_all_candidates(Self::info(this))
            && !matches!(
                SharedFunctionInfo::cached_tiering_decision(
                    JSFunction::shared(MaglevCompilationInfo::toplevel_function(Self::info(this)).arrow().arrow())
                        .arrow()
                ),
                CachedTieringDecision::DelayMaglev
            )
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                JSFunction::shared(MaglevCompilationInfo::toplevel_function(Self::info(this)).arrow().arrow()).arrow(),
                CachedTieringDecision::Normal,
            );
        }
        MaglevCompilationInfo::set_code(Self::info(this), code);
        if V8_FLAGS.maglev_build_code_on_background.to_bool() {
            OptimizedCompilationJob::register_weak_objects_in_optimized_code(
                this as *mut OptimizedCompilationJob,
                isolate,
                DirectHandle::<NativeContext>::from_handle(NativeContextRef::object(
                    &JSHeapBroker::target_native_context(MaglevCompilationInfo::broker(Self::info(this))),
                )),
                DirectHandle::<Code>::from_handle(code),
                MaglevCodeGenerator::retained_maps(MaglevCompilationInfo::code_generator(Self::info(this))),
            );
        } else {
            rt::object!(
                SmallVector<Handle<Map>, 8>,
                maps = OptimizedCompilationJob::collect_retained_maps(
                    DirectHandle::<Code>::from_handle(code),
                    MaglevCompilationInfo::detach_canonical_handles(Self::info(this))
                )
            );
            OptimizedCompilationJob::register_weak_objects_in_optimized_code(
                this as *mut OptimizedCompilationJob,
                isolate,
                DirectHandle::<NativeContext>::from_handle(NativeContextRef::object(
                    &JSHeapBroker::target_native_context(MaglevCompilationInfo::broker(Self::info(this))),
                )),
                DirectHandle::<Code>::from_handle(code),
                vector_of::<SmallVector<Handle<Map>, 8>, Handle<Map>>(maps).to_map_handle_vector(),
            );
        }
        Self::end_phase_kind(this);
        CompilationJobStatus::SUCCEEDED
    }

    pub unsafe fn dispose_on_main_thread(this: *mut Self, isolate: *mut Isolate) {
        {
            rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = MaglevCompilationInfo::detach_canonical_handles(Self::info(this)));
            if canonical_handles.to_bool() {
                CanonicalHandlesMap::clear(canonical_handles.arrow());
            }
        }
    }

    pub unsafe fn code(this: *const Self) -> MaybeHandle<Code> { MaglevCompilationInfo::get_code((*this).info.arrow()) }

    pub unsafe fn function(this: *const Self) -> Handle<JSFunction> {
        MaglevCompilationInfo::toplevel_function((*this).info.arrow())
    }

    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset {
        MaglevCompilationInfo::toplevel_osr_offset((*this).info.arrow())
    }

    pub unsafe fn is_osr(this: *const Self) -> bool { MaglevCompilationInfo::toplevel_is_osr((*this).info.arrow()) }

    pub unsafe fn specialize_to_function_context(this: *const Self) -> bool {
        MaglevCompilationInfo::specialize_to_function_context((*this).info.arrow())
    }

    pub unsafe fn record_compilation_stats(this: *const Self, isolate: *mut Isolate) {
        // Don't record samples from machines without high-resolution timers,
        // as that can cause serious reporting issues. See the thread at
        // http://g/chrome-metrics-team/NwwJEyL8odU/discussion for more details.
        if TimeTicks::is_high_resolution() {
            let counters = Isolate::counters(isolate);
            Histogram::add_sample(
                Counters::maglev_optimize_prepare(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_prepare) as i32,
            );
            Histogram::add_sample(
                Counters::maglev_optimize_execute(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_execute) as i32,
            );
            Histogram::add_sample(
                Counters::maglev_optimize_finalize(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&raw const (*this).base.time_taken_to_finalize) as i32,
            );
            Histogram::add_sample(
                Counters::maglev_optimize_total_time(counters) as *mut Histogram,
                TimeDelta::in_microseconds(&OptimizedCompilationJob::elapsed_time(
                    this as *const OptimizedCompilationJob,
                )) as i32,
            );
        }
        if V8_FLAGS.trace_opt_stats.to_bool() {
            *COMPILATION_TIME.p() += TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_prepare)
                + TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_execute)
                + TimeDelta::in_milliseconds_f(&raw const (*this).base.time_taken_to_finalize);
            *COMPILED_FUNCTIONS.p() = (*COMPILED_FUNCTIONS.p()).wrapping_add(1);
            let v = SharedFunctionInfo::source_size(JSFunction::shared(Self::function(this).arrow().arrow()).arrow());
            *CODE_SIZE.p() = (*CODE_SIZE.p()).wrapping_add(v);
            print_f(
                c"[maglev] Compiled: %d functions with %d byte source size in %fms.\n".as_ptr(),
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
    pub unsafe fn trace_id(this: *const Self) -> usize {
        // Xor together the this pointer, the info pointer, and the top level
        // function's Handle address, to try to make the id more unique on platforms
        // where just the `this` pointer is likely to be reused.
        this as usize
            ^ (*this).info.get() as usize
            ^ MaglevCompilationInfo::toplevel_function((*this).info.arrow()).base.address()
            ^ SharedFunctionInfo::function_literal_id(
                JSFunction::shared(MaglevCompilationInfo::toplevel_function((*this).info.arrow()).arrow().arrow())
                    .arrow(),
                RELAXED_LOAD,
            ) as usize
    }

    pub unsafe fn begin_phase_kind(this: *mut Self, name: *const i8) {
        if !eq_unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>(
            (*this).pipeline_statistics,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            MaglevPipelineStatistics::begin_phase_kind((*this).pipeline_statistics.arrow(), name);
        }
    }

    pub unsafe fn end_phase_kind(this: *mut Self) {
        if !eq_unique_ptr::<MaglevPipelineStatistics, default_delete<MaglevPipelineStatistics>>(
            (*this).pipeline_statistics,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            MaglevPipelineStatistics::end_phase_kind((*this).pipeline_statistics.arrow());
        }
    }
}

/// The JobTask is posted to V8::get_current_platform(). It's responsible for
/// processing the incoming queue on a worker thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcherJobTask {
    pub base: JobTask,
    pub dispatcher: *mut MaglevConcurrentDispatcher,
}

impl MaglevConcurrentDispatcherJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const MaglevConcurrentDispatcherJobTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MaglevConcurrentDispatcherJobTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MaglevConcurrentDispatcherJobTask {
    #[inline]
    pub unsafe fn new(dispatcher: *mut MaglevConcurrentDispatcher) -> Self {
        let mut this = Self { base: JobTask::new(), dispatcher };
        this.base.vptr = rt::table!(MAGLEV_CONCURRENT_DISPATCHER_JOB_TASK_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        if LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            Self::incoming_queue(this),
        ) && LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            Self::destruction_queue(this),
        ) {
            return;
        }
        rt::object!(
            local_isolate = LocalIsolate::construct(
                Self::isolate(this),
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _job_to_destruct =
            rt::scoped(unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
        while !JobDelegate::should_yield(delegate) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                Self::incoming_queue(this),
                &raw mut job,
            ) {
                let status = OptimizedCompilationJob::execute_job(
                    job.arrow() as *mut OptimizedCompilationJob,
                    LocalIsolate::runtime_call_stats(local_isolate),
                    local_isolate,
                );
                // A retry leaves the job in ReadyToExecute, which finalization cannot
                // handle, so it must never reach the outgoing queue.
                let _cmp = cmp_ne_impl_compilation_job_status(status, CompilationJobStatus::RETRY_ON_MAIN_THREAD);
                rt::check!(_cmp, v8_fatal, c"status != CompilationJob::RETRY_ON_MAIN_THREAD");
                LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::enqueue_unique_ptr(Self::outgoing_queue(this), unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new_move(&raw mut job));
                // Requests the interrupt that finalizes the job on the main thread,
                // which happens even in case of failure.
                // TODO(victorgomes): Consider renaming this to
                // RequestMaglevJobFinalization.
                StackGuard::request_install_maglev_code(Isolate::stack_guard(Self::isolate(this)));
            } else if LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                Self::destruction_queue(this),
                &raw mut job,
            ) {
                // Maglev jobs aren't cheap to destruct, so destroy them here in the
                // background thread rather than on the main thread.
                unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::reset_ptr::<(), (), ()>(
                    &raw mut job,
                    std::ptr::null_mut::<MaglevCompilationJob>(),
                );
            } else {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let num_tasks = LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::size(
            Self::incoming_queue(this),
        )
        .wrapping_add(LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::size(
            Self::destruction_queue(this),
        ))
        .wrapping_add(worker_count);
        let max_threads = V8_FLAGS.concurrent_maglev_max_threads.to_u32() as usize;
        if max_threads > 0 {
            return max_threads.min(num_tasks);
        }
        num_tasks
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*(*this).dispatcher).isolate }

    #[inline]
    pub unsafe fn incoming_queue(
        this: *const Self,
    ) -> *mut LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>> {
        &raw mut (*(*this).dispatcher).incoming_queue
    }

    #[inline]
    pub unsafe fn outgoing_queue(
        this: *const Self,
    ) -> *mut LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>> {
        &raw mut (*(*this).dispatcher).outgoing_queue
    }

    #[inline]
    pub unsafe fn destruction_queue(
        this: *const Self,
    ) -> *mut LockedQueue<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>> {
        &raw mut (*(*this).dispatcher).destruction_queue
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
    type_info: std::ptr::null(),
    slots: MaglevConcurrentDispatcherJobTaskVtable {
        destroy: MaglevConcurrentDispatcherJobTask::destroy,
        delete: |p0| unsafe {
            MaglevConcurrentDispatcherJobTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MaglevConcurrentDispatcherJobTask::run,
        get_max_concurrency: MaglevConcurrentDispatcherJobTask::get_max_concurrency,
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl MaglevConcurrentDispatcher {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::construct(
            &raw mut (*this).incoming_queue,
        );
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::construct(
            &raw mut (*this).outgoing_queue,
        );
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::construct(
            &raw mut (*this).destruction_queue,
        );
        let mut enable = V8_FLAGS.concurrent_recompilation.to_bool() && is_maglev_enabled();
        if enable {
            if flags_might_enable_maglev_tracing() {
                OS::print_error(c"Concurrent maglev has been disabled for tracing.\n".as_ptr(), rt::va!());
                enable = false;
            }
        }
        if enable {
            let priority: TaskPriority = if V8_FLAGS.concurrent_maglev_high_priority_threads.to_bool() {
                TaskPriority::UserBlocking
            } else {
                TaskPriority::UserVisible
            };
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move::<(), (), ()>(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<
                            MaglevConcurrentDispatcherJobTask,
                            default_delete<MaglevConcurrentDispatcherJobTask>,
                        >,
                        MaglevConcurrentDispatcherJobTask,
                    >(
                        &mut rt::scoped(make_unique::<
                            MaglevConcurrentDispatcherJobTask,
                            unique_ptr<
                                MaglevConcurrentDispatcherJobTask,
                                default_delete<MaglevConcurrentDispatcherJobTask>,
                            >,
                        >(MaglevConcurrentDispatcherJobTask::new(this)))
                        .0,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_415_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_enabled(this) && JobHandle::is_valid((*this).job_handle.arrow()) {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            JobHandle::cancel((*this).job_handle.arrow());
        }
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::destroy(
            &raw mut (*this).destruction_queue,
        );
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::destroy(
            &raw mut (*this).outgoing_queue,
        );
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::destroy(
            &raw mut (*this).incoming_queue,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(&raw mut (*this).job_handle);
    }

    /// Called from the main thread.
    pub unsafe fn enqueue_job(
        this: *mut Self,
        job: *mut unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>,
    ) {
        LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::enqueue_unique_ptr(
            &raw mut (*this).incoming_queue,
            unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new_move(job),
        );
        JobHandle::notify_concurrency_increase((*this).job_handle.arrow());
    }

    /// Called from the main thread.
    pub unsafe fn finalize_finished_jobs(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        while !LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            &raw const (*this).outgoing_queue,
        ) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                &raw mut (*this).outgoing_queue,
                &raw mut job,
            );
            Compiler::finalize_maglev_compilation_job(job.get(), (*this).isolate);
            MaglevCompilationJob::dispose_on_main_thread(job.arrow(), (*this).isolate);
            if V8_FLAGS.maglev_destroy_on_background.to_bool() {
                // Maglev jobs aren't cheap to destruct, so re-enqueue them for
                // destruction on a background thread.
                LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::enqueue_unique_ptr(&raw mut (*this).destruction_queue, unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new_move(&raw mut job));
                JobHandle::notify_concurrency_increase((*this).job_handle.arrow());
            } else {
                unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::reset_ptr::<(), (), ()>(
                    &raw mut job,
                    std::ptr::null_mut::<MaglevCompilationJob>(),
                );
            }
        }
    }

    pub unsafe fn await_compile_jobs(this: *mut Self) {
        // Use Join to wait until there are no more queued or running jobs.
        LocalIsolate::execute_main_thread_while_parked::<AwaitCompileJobsClosure>(
            Isolate::main_thread_local_isolate((*this).isolate),
            AwaitCompileJobsClosure { this_: this },
        );
        // Join kills the job handle, so drop it and post a new one.
        let priority: TaskPriority = if V8_FLAGS.concurrent_maglev_high_priority_threads.to_bool() {
            TaskPriority::UserBlocking
        } else {
            TaskPriority::UserVisible
        };
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move::<(), (), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                V8::get_current_platform(),
                priority,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<MaglevConcurrentDispatcherJobTask, default_delete<MaglevConcurrentDispatcherJobTask>>,
                    MaglevConcurrentDispatcherJobTask,
                >(
                    &mut rt::scoped(make_unique::<
                        MaglevConcurrentDispatcherJobTask,
                        unique_ptr<
                            MaglevConcurrentDispatcherJobTask,
                            default_delete<MaglevConcurrentDispatcherJobTask>,
                        >,
                    >(MaglevConcurrentDispatcherJobTask::new(this)))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_600_VALUE.p() }),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitCompileJobsClosure {
    pub this_: *mut MaglevConcurrentDispatcher,
}

#[cfg(not(feature = "libv8.so"))]
impl AwaitCompileJobsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { JobHandle::join((*(*this).this_).job_handle.arrow()); }
}

rt::forward!(AwaitCompileJobsClosure as Call: call(this: *const Self) = Self::call);

#[cfg(not(feature = "libv8.so"))]
impl MaglevConcurrentDispatcher {
    pub unsafe fn flush(this: *mut Self, behavior: BlockingBehavior) {
        while !LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            &raw const (*this).incoming_queue,
        ) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                &raw mut (*this).incoming_queue,
                &raw mut job,
            ) {
                Compiler::dispose_maglev_compilation_job(job.get(), (*this).isolate);
            }
        }
        while !LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            &raw const (*this).destruction_queue,
        ) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                &raw mut (*this).destruction_queue,
                &raw mut job,
            );
        }
        if matches!(behavior, BlockingBehavior::Block) && JobHandle::is_valid((*this).job_handle.arrow()) {
            Self::await_compile_jobs(this);
        }
        while !LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::is_empty(
            &raw const (*this).outgoing_queue,
        ) {
            rt::scoped!(unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>, job = unique_ptr::<MaglevCompilationJob, default_delete<MaglevCompilationJob>>::new());
            if LockedQueue::<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>>::dequeue(
                &raw mut (*this).outgoing_queue,
                &raw mut job,
            ) {
                Compiler::dispose_maglev_compilation_job(job.get(), (*this).isolate);
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/maglev/maglev_concurrent_dispatcher.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
