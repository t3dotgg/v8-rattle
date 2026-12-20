// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-concurrent-dispatcher.cc, src/maglev/maglev-concurrent-dispatcher.h

use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, TaskPriority, TracingController_vtable,
    task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, op_eq, unique_ptr_JobHandle,
    unique_ptr_MaglevCompilationInfo, unique_ptr_MaglevCompilationJob, unique_ptr_MaglevPipelineStatistics,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_a99ed, __Cr_source_location___impl_value_b9e5e, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_6be21};
use crate::src::base::platform::platform::{OS, Stack, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector_Handle_Map_8;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::base_VectorOf_T_256_5c07f;
use crate::src::codegen::bailout_reason::{BailoutReason, bailout_reason};
use crate::src::codegen::compiler::{
    CompilationJob, CompilationJob_Status, Compiler, IsMaglevEnabled, OptimizedCompilationJob, compilation_job_state,
};
use crate::src::common::globals::{BlockingBehavior, blocking_behavior, cached_tiering_decision, kRelaxedLoad, thread_kind};
use crate::src::compiler::heap_refs::{NativeContextRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::{FlagsMightEnableMaglevTracing, MaglevCompilationInfo};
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
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::utils::locked_queue::LockedQueue;
use crate::src::utils::utils::{BytecodeOffset, PrintF};

impl JSHeapBroker {
    /// TODO(v8:7700): Refactor this once the broker is no longer
    /// Turbofan-specific.
    pub unsafe fn AttachLocalIsolateForMaglev(
        this: *mut Self,
        info: *mut MaglevCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) {
        (*this).local_isolate_ = local_isolate;
        LocalHeap::AttachPersistentHandles(
            LocalIsolate::heap((*this).local_isolate_),
            MaglevCompilationInfo::DetachPersistentHandles(info),
        );
    }

    pub unsafe fn DetachLocalIsolateForMaglev(this: *mut Self, info: *mut MaglevCompilationInfo) {
        let mut ph = LocalHeap::DetachPersistentHandles(LocalIsolate::heap((*this).local_isolate_));
        let _ph = rt::guard(&raw mut ph);
        (*this).local_isolate_ = std::ptr::null_mut::<LocalIsolate>();
        MaglevCompilationInfo::set_persistent_handles(info, &raw mut ph);
    }
}

pub static kMaglevCompilerName: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"Maglev"));

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub info_: *mut MaglevCompilationInfo,
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::dtor(this) }
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(info: *mut MaglevCompilationInfo, local_isolate: *mut LocalIsolate) -> Self {
        let this = Self { info_: info };
        JSHeapBroker::AttachLocalIsolateForMaglev(MaglevCompilationInfo::broker(this.info_), this.info_, local_isolate);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSHeapBroker::DetachLocalIsolateForMaglev(MaglevCompilationInfo::broker((*this).info_), (*this).info_);
    }
}

impl MaglevCompilationJob {
    pub unsafe fn New(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr_MaglevCompilationJob {
        let mut info = MaglevCompilationInfo::New(isolate, function, osr_offset);
        let _info = rt::guard(&raw mut info);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, isolate, &raw mut info);
        unique_ptr_MaglevCompilationJob::new_165(p_1)
    }
}

pub unsafe fn CreatePipelineStatistics(
    isolate: *mut Isolate,
    compilation_info: *mut MaglevCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut MaglevPipelineStatistics {
    let mut pipeline_stats: *mut MaglevPipelineStatistics = std::ptr::null_mut::<MaglevPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled94 =
        Acquire_Load_isize(CreatePipelineStatistics_trace_event_unique_atomic94.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled94.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled94 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_1, c"disabled-by-default-v8.maglev".as_ptr()
        );
        Release_Store_isize(
            CreatePipelineStatistics_trace_event_unique_atomic94.p(),
            trace_event_unique_category_group_enabled94 as usize as isize,
        );
    }
    let tracing_enabled = (Relaxed_Load_i8(trace_event_unique_category_group_enabled94 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0;
    if tracing_enabled || (*v8_flags.p()).maglev_stats.to_bool() || (*v8_flags.p()).maglev_stats_nvp.to_bool() {
        let p_2 = Malloced::op_new(size_of::<MaglevPipelineStatistics>()) as *mut MaglevPipelineStatistics;
        MaglevPipelineStatistics::ctor(p_2, compilation_info, Isolate::GetMaglevStatistics(isolate), zone_stats);
        pipeline_stats = p_2;
    }
    pipeline_stats
}

pub static CreatePipelineStatistics_trace_event_unique_atomic94: rt::Global<isize> = rt::Global::new(0);

impl MaglevCompilationJob {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, info: *mut unique_ptr_MaglevCompilationInfo) {
        *(this as *mut OptimizedCompilationJob) =
            OptimizedCompilationJob::new(kMaglevCompilerName.p() as *const i8, compilation_job_state::kReadyToPrepare);
        (*this).base.base.vptr = &raw const MaglevCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).bailout_reason_ = bailout_reason::kNoReason;
        (*this).info_ = unique_ptr_MaglevCompilationInfo::new(info);
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        (*this).pipeline_statistics_ = unique_ptr_MaglevPipelineStatistics::new_165(CreatePipelineStatistics(
            isolate,
            (*this).info_.get(),
            &raw mut (*this).zone_stats_,
        ));
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MaglevPipelineStatistics::__Cr_dtor_51c64(&raw mut (*this).pipeline_statistics_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        unique_ptr_MaglevCompilationInfo::__Cr_dtor_8f934(&raw mut (*this).info_);
        OptimizedCompilationJob::dtor(this as *mut OptimizedCompilationJob);
    }

    pub unsafe fn AbortOptimization(
        this: *mut Self,
        isolate: *mut Isolate,
        reason: BailoutReason,
    ) -> CompilationJob_Status {
        (*this).bailout_reason_ = reason;
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        SharedFunctionInfo::DisableOptimization(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            reason,
        );
        CompilationJob::UpdateState(this as *mut CompilationJob, CompilationJob::FAILED, compilation_job_state::kFailed)
    }

    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        if BytecodeArray::length(
            SharedFunctionInfo::GetBytecodeArray_Isolate(
                JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                isolate,
            )
            .op_arrow(),
        ) > (*v8_flags.p()).max_maglev_optimized_bytecode_size.to_i32()
        {
            return Self::AbortOptimization(this, isolate, bailout_reason::kFunctionTooBig);
        }
        Self::BeginPhaseKind(this, c"V8.MaglevPrepareJob".as_ptr());
        if MaglevCompilationInfo::collect_source_positions(Self::info(this)) {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(SharedFunctionInfoRef::object(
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
            Isolate::GetCodeTracer(isolate);
        }
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MaglevPrepareJob".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
        );
        Self::EndPhaseKind(this);
        // TODO(v8:7700): Actual return codes.
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        Self::BeginPhaseKind(this, c"V8.MaglevExecuteJob".as_ptr());
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MaglevExecuteJob".as_ptr(),
                __size_: 16,
                _of: std::marker::PhantomData,
            },
        );
        let success: bool;
        {
            let _scope = rt::scoped(LocalIsolateScope::new(Self::info(this), local_isolate));
            success = MaglevCompiler::Compile(local_isolate, Self::info(this));
            if !success {
                rt::local!(unparked_scope, UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(unparked_scope, local_isolate, true);
                let _unparked_scope = rt::guard(unparked_scope);
                JSHeapBroker::DetachCanonicalHandles_MaglevCompilationInfo(
                    MaglevCompilationInfo::broker(Self::info(this)),
                    Self::info(this),
                );
            }
        }
        Self::EndPhaseKind(this);
        if !success {
            unique_ptr_MaglevPipelineStatistics::reset_MaglevPipelineStatistics_ptr(
                &raw mut (*this).pipeline_statistics_,
                std::ptr::null_mut::<MaglevPipelineStatistics>(),
            );
            MaglevCompilationInfo::ReleaseBrokerAndZone(Self::info(this));
            (*this).bailout_reason_ = bailout_reason::kMaglevGraphBuildingFailed;
            return CompilationJob::FAILED;
        }
        // TODO(v8:7700): Actual return codes.
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        Self::BeginPhaseKind(this, c"V8.MaglevFinalizeJob".as_ptr());
        let mut code = Handle::<Code>::new();
        let mut parts = MaglevCompiler::GenerateCode(isolate, Self::info(this));
        let maybe_code = __Cr_get_T_610_8d36b::<MaybeHandle<Code>, BailoutReason>(&raw mut parts);
        let bailout_reason = __Cr_get_T_610_04e97::<MaybeHandle<Code>, BailoutReason>(&raw mut parts);
        if !(*maybe_code).internal_ToHandle_T_const_64_1503d(&raw mut code) {
            Self::EndPhaseKind(this);
            (*this).bailout_reason_ = *bailout_reason;
            return CompilationJob::FAILED;
        }
        // Functions with many inline candidates are sensitive to correct call
        // frequency feedback and should therefore not be tiered up early.
        if (*v8_flags.p()).profile_guided_optimization.to_bool()
            && MaglevCompilationInfo::could_not_inline_all_candidates(Self::info(this))
            && SharedFunctionInfo::cached_tiering_decision(
                JSFunction::shared(
                    MaglevCompilationInfo::toplevel_function(Self::info(this))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow(),
            ) != cached_tiering_decision::kDelayMaglev
        {
            SharedFunctionInfo::set_cached_tiering_decision(
                JSFunction::shared(
                    MaglevCompilationInfo::toplevel_function(Self::info(this))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow(),
                cached_tiering_decision::kNormal,
            );
        }
        MaglevCompilationInfo::set_code(Self::info(this), code);
        if (*v8_flags.p()).maglev_build_code_on_background.to_bool() {
            OptimizedCompilationJob::RegisterWeakObjectsInOptimizedCode(
                this as *mut OptimizedCompilationJob,
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(NativeContextRef::object(
                    &JSHeapBroker::target_native_context(MaglevCompilationInfo::broker(Self::info(this))),
                )),
                DirectHandle::<Code>::internal_new_T_674_f08ef(code),
                MaglevCodeGenerator::retained_maps(MaglevCompilationInfo::code_generator(Self::info(this))),
            );
        } else {
            rt::local!(maps, SmallVector_Handle_Map_8);
            OptimizedCompilationJob::CollectRetainedMaps(
                maps,
                DirectHandle::<Code>::internal_new_T_674_f08ef(code),
                MaglevCompilationInfo::DetachCanonicalHandles(Self::info(this)),
            );
            let _maps = rt::guard(maps);
            OptimizedCompilationJob::RegisterWeakObjectsInOptimizedCode(
                this as *mut OptimizedCompilationJob,
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(NativeContextRef::object(
                    &JSHeapBroker::target_native_context(MaglevCompilationInfo::broker(Self::info(this))),
                )),
                DirectHandle::<Code>::internal_new_T_674_f08ef(code),
                base_VectorOf_T_256_5c07f::<Handle<Map>, 8, 64>(maps).to_Vector_const_Handle_Map_Handle_Map(),
            );
        }
        Self::EndPhaseKind(this);
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn DisposeOnMainThread(this: *mut Self, isolate: *mut Isolate) {
        {
            let mut canonical_handles = MaglevCompilationInfo::DetachCanonicalHandles(Self::info(this));
            let _canonical_handles = rt::guard(&raw mut canonical_handles);
            if canonical_handles.to_bool() {
                internal_IdentityMap_77165::<*mut usize>::Clear(canonical_handles.op_arrow());
            }
        }
    }

    pub unsafe fn code(this: *const Self) -> MaybeHandle<Code> {
        MaglevCompilationInfo::get_code((*this).info_.op_arrow())
    }

    pub unsafe fn function(this: *const Self) -> Handle<JSFunction> {
        MaglevCompilationInfo::toplevel_function((*this).info_.op_arrow())
    }

    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset {
        MaglevCompilationInfo::toplevel_osr_offset((*this).info_.op_arrow())
    }

    pub unsafe fn is_osr(this: *const Self) -> bool { MaglevCompilationInfo::toplevel_is_osr((*this).info_.op_arrow()) }

    pub unsafe fn specialize_to_function_context(this: *const Self) -> bool {
        MaglevCompilationInfo::specialize_to_function_context((*this).info_.op_arrow())
    }

    pub unsafe fn RecordCompilationStats(this: *const Self, isolate: *mut Isolate) {
        // Don't record samples from machines without high-resolution timers,
        // as that can cause serious reporting issues. See the thread at
        // http://g/chrome-metrics-team/NwwJEyL8odU/discussion for more details.
        if TimeTicks::IsHighResolution() {
            let counters = Isolate::counters(isolate);
            Histogram::AddSample(
                Counters::maglev_optimize_prepare(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_prepare_) as i32,
            );
            Histogram::AddSample(
                Counters::maglev_optimize_execute(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_execute_) as i32,
            );
            Histogram::AddSample(
                Counters::maglev_optimize_finalize(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&raw const (*this).base.time_taken_to_finalize_) as i32,
            );
            Histogram::AddSample(
                Counters::maglev_optimize_total_time(counters) as *mut Histogram,
                TimeDelta::InMicroseconds(&OptimizedCompilationJob::ElapsedTime(this as *const OptimizedCompilationJob))
                    as i32,
            );
        }
        if (*v8_flags.p()).trace_opt_stats.to_bool() {
            *MaglevCompilationJob_RecordCompilationStats_compilation_time.p() +=
                TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_prepare_)
                    + TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_execute_)
                    + TimeDelta::InMillisecondsF(&raw const (*this).base.time_taken_to_finalize_);
            *MaglevCompilationJob_RecordCompilationStats_compiled_functions.p() =
                (*MaglevCompilationJob_RecordCompilationStats_compiled_functions.p()).wrapping_add(1);
            let v_2 = SharedFunctionInfo::SourceSize(
                JSFunction::shared(Self::function(this).internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            );
            *MaglevCompilationJob_RecordCompilationStats_code_size.p() =
                (*MaglevCompilationJob_RecordCompilationStats_code_size.p()).wrapping_add(v_2);
            PrintF(
                c"[maglev] Compiled: %d functions with %d byte source size in %fms.\n".as_ptr(),
                rt::va!(
                    *MaglevCompilationJob_RecordCompilationStats_compiled_functions.p(),
                    *MaglevCompilationJob_RecordCompilationStats_code_size.p(),
                    *MaglevCompilationJob_RecordCompilationStats_compilation_time.p()
                ),
            );
        }
    }
}

pub static MaglevCompilationJob_RecordCompilationStats_compilation_time: rt::Global<f64> = rt::Global::new(0.0);

pub static MaglevCompilationJob_RecordCompilationStats_compiled_functions: rt::Global<i32> = rt::Global::new(0);

pub static MaglevCompilationJob_RecordCompilationStats_code_size: rt::Global<i32> = rt::Global::new(0);

impl MaglevCompilationJob {
    /// Intended for use as a globally unique id in trace events.
    pub unsafe fn trace_id(this: *const Self) -> usize {
        // Xor together the this pointer, the info pointer, and the top level
        // function's Handle address, to try to make the id more unique on platforms
        // where just the `this` pointer is likely to be reused.
        this as usize
            ^ (*this).info_.get() as usize
            ^ MaglevCompilationInfo::toplevel_function((*this).info_.op_arrow()).base.address()
            ^ SharedFunctionInfo::function_literal_id(
                JSFunction::shared(
                    MaglevCompilationInfo::toplevel_function((*this).info_.op_arrow())
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow(),
                kRelaxedLoad,
            ) as usize
    }

    pub unsafe fn BeginPhaseKind(this: *mut Self, name: *const i8) {
        if !op_eq::<MaglevPipelineStatistics, __Cr_default_delete_b7b17<MaglevPipelineStatistics>>(
            (*this).pipeline_statistics_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            MaglevPipelineStatistics::BeginPhaseKind((*this).pipeline_statistics_.op_arrow(), name);
        }
    }

    pub unsafe fn EndPhaseKind(this: *mut Self) {
        if !op_eq::<MaglevPipelineStatistics, __Cr_default_delete_b7b17<MaglevPipelineStatistics>>(
            (*this).pipeline_statistics_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            MaglevPipelineStatistics::EndPhaseKind((*this).pipeline_statistics_.op_arrow());
        }
    }
}

/// The JobTask is posted to V8::GetCurrentPlatform(). It's responsible for
/// processing the incoming queue on a worker thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher_JobTask {
    pub base: JobTask,
    pub dispatcher_: *mut MaglevConcurrentDispatcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher_JobTask_vtable {
    pub destroy: unsafe fn(*mut MaglevConcurrentDispatcher_JobTask),
    pub delete: unsafe fn(*mut MaglevConcurrentDispatcher_JobTask),
    pub Run: unsafe fn(*mut MaglevConcurrentDispatcher_JobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const MaglevConcurrentDispatcher_JobTask, usize) -> usize,
}

pub static MaglevConcurrentDispatcher_JobTask_VTABLE: rt::Const<(
    rt::VTable<MaglevConcurrentDispatcher_JobTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevConcurrentDispatcher_JobTask_vtable {
        destroy: MaglevConcurrentDispatcher_JobTask::dtor,
        delete: |p0| unsafe {
            MaglevConcurrentDispatcher_JobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MaglevConcurrentDispatcher_JobTask::Run,
        GetMaxConcurrency: MaglevConcurrentDispatcher_JobTask::GetMaxConcurrency,
    },
},));

impl MaglevConcurrentDispatcher_JobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(dispatcher: *mut MaglevConcurrentDispatcher) -> Self {
        let mut this = Self { base: JobTask::new(), dispatcher_: dispatcher };
        this.base.vptr = &raw const MaglevConcurrentDispatcher_JobTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        if LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(Self::incoming_queue(this))
            && LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(Self::destruction_queue(this))
        {
            return;
        }
        rt::local!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            Self::isolate(this),
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        let _job_to_destruct = rt::scoped(unique_ptr_MaglevCompilationJob::new_157());
        while !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
            let mut job = unique_ptr_MaglevCompilationJob::new_157();
            let _job = rt::guard(&raw mut job);
            if LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                Self::incoming_queue(this),
                &raw mut job,
            ) {
                let status = OptimizedCompilationJob::ExecuteJob(
                    job.op_arrow() as *mut OptimizedCompilationJob,
                    LocalIsolate::runtime_call_stats(local_isolate),
                    local_isolate,
                );
                // A retry leaves the job in kReadyToExecute, which finalization cannot
                // handle, so it must never reach the outgoing queue.
                let _cmp = base_CmpNEImpl_T_T_425_6be21(status, CompilationJob::RETRY_ON_MAIN_THREAD);
                rt::check!(_cmp, V8_Fatal, c"status != CompilationJob::RETRY_ON_MAIN_THREAD");
                LockedQueue::<unique_ptr_MaglevCompilationJob>::Enqueue_unique_ptr_MaglevCompilationJob(
                    Self::outgoing_queue(this),
                    unique_ptr_MaglevCompilationJob::new(&raw mut job),
                );
                // Requests the interrupt that finalizes the job on the main thread,
                // which happens even in case of failure.
                // TODO(victorgomes): Consider renaming this to
                // RequestMaglevJobFinalization.
                StackGuard::RequestInstallMaglevCode(Isolate::stack_guard(Self::isolate(this)));
            } else if LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                Self::destruction_queue(this),
                &raw mut job,
            ) {
                // Maglev jobs aren't cheap to destruct, so destroy them here in the
                // background thread rather than on the main thread.
                unique_ptr_MaglevCompilationJob::reset_MaglevCompilationJob_ptr(
                    &raw mut job,
                    std::ptr::null_mut::<MaglevCompilationJob>(),
                );
            } else {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let num_tasks = LockedQueue::<unique_ptr_MaglevCompilationJob>::size(Self::incoming_queue(this))
            .wrapping_add(LockedQueue::<unique_ptr_MaglevCompilationJob>::size(Self::destruction_queue(this)))
            .wrapping_add(worker_count);
        let max_threads = (*v8_flags.p()).concurrent_maglev_max_threads.to_u32() as usize;
        if max_threads > 0 {
            return max_threads.min(num_tasks);
        }
        num_tasks
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*(*this).dispatcher_).isolate_ }

    #[inline]
    pub unsafe fn incoming_queue(this: *const Self) -> *mut LockedQueue<unique_ptr_MaglevCompilationJob> {
        &raw mut (*(*this).dispatcher_).incoming_queue_
    }

    #[inline]
    pub unsafe fn outgoing_queue(this: *const Self) -> *mut LockedQueue<unique_ptr_MaglevCompilationJob> {
        &raw mut (*(*this).dispatcher_).outgoing_queue_
    }

    #[inline]
    pub unsafe fn destruction_queue(this: *const Self) -> *mut LockedQueue<unique_ptr_MaglevCompilationJob> {
        &raw mut (*(*this).dispatcher_).destruction_queue_
    }
}

impl MaglevConcurrentDispatcher {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).job_handle_ = unique_ptr_JobHandle::new_157();
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_ctor_72ca5(&raw mut (*this).incoming_queue_);
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_ctor_72ca5(&raw mut (*this).outgoing_queue_);
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_ctor_72ca5(&raw mut (*this).destruction_queue_);
        let mut enable = (*v8_flags.p()).concurrent_recompilation.to_bool() && IsMaglevEnabled();
        if enable {
            if FlagsMightEnableMaglevTracing() {
                OS::PrintError(c"Concurrent maglev has been disabled for tracing.\n".as_ptr(), rt::va!());
                enable = false;
            }
        }
        if enable {
            let priority: TaskPriority = if (*v8_flags.p()).concurrent_maglev_high_priority_threads.to_bool() {
                task_priority::kUserBlocking
            } else {
                task_priority::kUserVisible
            };
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    priority,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<MaglevConcurrentDispatcher_JobTask>(
                        &mut rt::scoped(make_unique_T_712::<MaglevConcurrentDispatcher_JobTask>(
                            MaglevConcurrentDispatcher_JobTask::new(this),
                        ))
                        .0,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9e5e.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if Self::is_enabled(this) && {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        } {
            // Wait for the job handle to complete, so that we know the queue
            // pointers are safe.
            let this_2 = (*this).job_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        }
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_dtor_ae33b(&raw mut (*this).destruction_queue_);
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_dtor_ae33b(&raw mut (*this).outgoing_queue_);
        LockedQueue::<unique_ptr_MaglevCompilationJob>::internal_dtor_ae33b(&raw mut (*this).incoming_queue_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
    }

    /// Called from the main thread.
    pub unsafe fn EnqueueJob(this: *mut Self, job: *mut unique_ptr_MaglevCompilationJob) {
        LockedQueue::<unique_ptr_MaglevCompilationJob>::Enqueue_unique_ptr_MaglevCompilationJob(
            &raw mut (*this).incoming_queue_,
            unique_ptr_MaglevCompilationJob::new(job),
        );
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
    }

    /// Called from the main thread.
    pub unsafe fn FinalizeFinishedJobs(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        while !LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(&raw const (*this).outgoing_queue_) {
            let mut job = unique_ptr_MaglevCompilationJob::new_157();
            let _job = rt::guard(&raw mut job);
            LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                &raw mut (*this).outgoing_queue_,
                &raw mut job,
            );
            Compiler::FinalizeMaglevCompilationJob(job.get(), (*this).isolate_);
            MaglevCompilationJob::DisposeOnMainThread(job.op_arrow(), (*this).isolate_);
            if (*v8_flags.p()).maglev_destroy_on_background.to_bool() {
                // Maglev jobs aren't cheap to destruct, so re-enqueue them for
                // destruction on a background thread.
                LockedQueue::<unique_ptr_MaglevCompilationJob>::Enqueue_unique_ptr_MaglevCompilationJob(
                    &raw mut (*this).destruction_queue_,
                    unique_ptr_MaglevCompilationJob::new(&raw mut job),
                );
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
            } else {
                unique_ptr_MaglevCompilationJob::reset_MaglevCompilationJob_ptr(
                    &raw mut job,
                    std::ptr::null_mut::<MaglevCompilationJob>(),
                );
            }
        }
    }

    pub unsafe fn AwaitCompileJobs(this: *mut Self) {
        // Use Join to wait until there are no more queued or running jobs.
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_4908f(
            Isolate::main_thread_local_isolate((*this).isolate_),
            MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda { this_: this },
        );
        // Join kills the job handle, so drop it and post a new one.
        let priority: TaskPriority = if (*v8_flags.p()).concurrent_maglev_high_priority_threads.to_bool() {
            task_priority::kUserBlocking
        } else {
            task_priority::kUserVisible
        };
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).job_handle_,
            &mut rt::scoped(Platform::PostJob(
                V8::GetCurrentPlatform(),
                priority,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<MaglevConcurrentDispatcher_JobTask>(
                    &mut rt::scoped(make_unique_T_712::<MaglevConcurrentDispatcher_JobTask>(
                        MaglevConcurrentDispatcher_JobTask::new(this),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a99ed.p() }),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda {
    pub this_: *mut MaglevConcurrentDispatcher,
}

impl MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let this_1 = (*(*this).this_).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
    }
}

impl MaglevConcurrentDispatcher {
    pub unsafe fn Flush(this: *mut Self, behavior: BlockingBehavior) {
        while !LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(&raw const (*this).incoming_queue_) {
            let mut job = unique_ptr_MaglevCompilationJob::new_157();
            let _job = rt::guard(&raw mut job);
            if LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                &raw mut (*this).incoming_queue_,
                &raw mut job,
            ) {
                Compiler::DisposeMaglevCompilationJob(job.get(), (*this).isolate_);
            }
        }
        while !LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(&raw const (*this).destruction_queue_) {
            let mut job = unique_ptr_MaglevCompilationJob::new_157();
            let _job_2 = rt::guard(&raw mut job);
            LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                &raw mut (*this).destruction_queue_,
                &raw mut job,
            );
        }
        if behavior == blocking_behavior::kBlock && {
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        } {
            Self::AwaitCompileJobs(this);
        }
        while !LockedQueue::<unique_ptr_MaglevCompilationJob>::IsEmpty(&raw const (*this).outgoing_queue_) {
            let mut job = unique_ptr_MaglevCompilationJob::new_157();
            let _job_3 = rt::guard(&raw mut job);
            if LockedQueue::<unique_ptr_MaglevCompilationJob>::Dequeue_unique_ptr_MaglevCompilationJob_ptr(
                &raw mut (*this).outgoing_queue_,
                &raw mut job,
            ) {
                Compiler::DisposeMaglevCompilationJob(job.get(), (*this).isolate_);
            }
        }
    }
}

/// The job is a single actual compilation task.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationJob {
    pub base: OptimizedCompilationJob,
    pub bailout_reason_: BailoutReason,
    pub info_: unique_ptr_MaglevCompilationInfo,
    /// TODO(pthier): Gather more fine grained stats for maglev compilation.
    /// Currently only totals are collected.
    pub zone_stats_: ZoneStats,
    pub pipeline_statistics_: unique_ptr_MaglevPipelineStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCompilationJob_vtable {
    pub destroy: unsafe fn(*mut MaglevCompilationJob),
    pub delete: unsafe fn(*mut MaglevCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut MaglevCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut MaglevCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut MaglevCompilationJob, *mut Isolate) -> CompilationJob_Status,
}

pub static MaglevCompilationJob_VTABLE: rt::Const<(rt::VTable<MaglevCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevCompilationJob_vtable {
            destroy: MaglevCompilationJob::dtor,
            delete: |p0| unsafe {
                MaglevCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: MaglevCompilationJob::PrepareJobImpl,
            ExecuteJobImpl: MaglevCompilationJob::ExecuteJobImpl,
            FinalizeJobImpl: MaglevCompilationJob::FinalizeJobImpl,
        },
    },));

impl MaglevCompilationJob {
    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut MaglevCompilationInfo { (*this).info_.get() }
}

/// The public API for Maglev concurrent compilation.
/// Keep this as minimal as possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevConcurrentDispatcher {
    pub isolate_: *mut Isolate,
    pub job_handle_: unique_ptr_JobHandle,
    pub incoming_queue_: LockedQueue<unique_ptr_MaglevCompilationJob>,
    pub outgoing_queue_: LockedQueue<unique_ptr_MaglevCompilationJob>,
    pub destruction_queue_: LockedQueue<unique_ptr_MaglevCompilationJob>,
}

impl MaglevConcurrentDispatcher {
    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { (*this).job_handle_.to_bool() }
}
