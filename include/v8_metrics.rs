// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-metrics.h

use crate::include::v8_internal::Internals;
use crate::include::v8_isolate::Isolate;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::copies::lib::__optional::optional::optional_Priority;
use crate::src::copies::lib::__vector::vector::{vector_06e0, vector_2f5f};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionPhases {
    pub total_wall_clock_duration_in_us: isize,
    pub compact_wall_clock_duration_in_us: isize,
    pub mark_wall_clock_duration_in_us: isize,
    pub sweep_wall_clock_duration_in_us: isize,
    pub weak_wall_clock_duration_in_us: isize,
}

impl GarbageCollectionPhases {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            total_wall_clock_duration_in_us: -1,
            compact_wall_clock_duration_in_us: -1,
            mark_wall_clock_duration_in_us: -1,
            sweep_wall_clock_duration_in_us: -1,
            weak_wall_clock_duration_in_us: -1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionSizes {
    pub bytes_before: isize,
    pub bytes_after: isize,
    pub bytes_freed: isize,
}

impl GarbageCollectionSizes {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytes_before: -1, bytes_after: -1, bytes_freed: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionLimits {
    pub bytes_baseline: isize,
    pub bytes_limit: isize,
    pub bytes_current: isize,
    pub bytes_max: isize,
}

impl GarbageCollectionLimits {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytes_baseline: -1, bytes_limit: -1, bytes_current: -1, bytes_max: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionFullCycle {
    pub reason: i32,
    pub incremental_marking_reason: i32,
    pub growing_mode: i32,
    // The priority of the isolate during the GC cycle. A nullopt value denotes a
    // mixed priority cycle, meaning the Isolate's priority was changed while the
    // cycle was in progress.
    pub priority: optional_Priority,
    pub reduce_memory: bool,
    pub is_loading: bool,
    pub is_input_handling: bool,
    pub total: GarbageCollectionPhases,
    pub total_cpp: GarbageCollectionPhases,
    pub main_thread: GarbageCollectionPhases,
    pub main_thread_cpp: GarbageCollectionPhases,
    pub main_thread_atomic: GarbageCollectionPhases,
    pub main_thread_atomic_cpp: GarbageCollectionPhases,
    pub main_thread_incremental: GarbageCollectionPhases,
    pub main_thread_incremental_cpp: GarbageCollectionPhases,
    pub objects: GarbageCollectionSizes,
    pub objects_cpp: GarbageCollectionSizes,
    pub memory: GarbageCollectionSizes,
    pub memory_cpp: GarbageCollectionSizes,
    pub old_generation_consumed: GarbageCollectionLimits,
    pub global_consumed: GarbageCollectionLimits,
    pub external_memory_bytes: isize,
    pub found_js_global_proxies: isize,
    pub collection_rate_in_percent: f64,
    pub collection_rate_cpp_in_percent: f64,
    pub efficiency_in_bytes_per_us: f64,
    pub efficiency_cpp_in_bytes_per_us: f64,
    pub main_thread_efficiency_in_bytes_per_us: f64,
    pub main_thread_efficiency_cpp_in_bytes_per_us: f64,
    pub collection_weight_in_percent: f64,
    pub collection_weight_cpp_in_percent: f64,
    pub main_thread_collection_weight_in_percent: f64,
    pub main_thread_collection_weight_cpp_in_percent: f64,
    pub incremental_marking_start_stop_wall_clock_duration_in_us: isize,
    pub total_duration_since_last_mark_compact: isize,
}

impl GarbageCollectionFullCycle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).reason = -1;
        (*this).incremental_marking_reason = -1;
        (*this).growing_mode = -1;
        (*this).priority = optional_Priority::new(nullopt);
        (*this).reduce_memory = false;
        (*this).is_loading = false;
        (*this).is_input_handling = false;
        (*this).total = GarbageCollectionPhases::new();
        (*this).total_cpp = GarbageCollectionPhases::new();
        (*this).main_thread = GarbageCollectionPhases::new();
        (*this).main_thread_cpp = GarbageCollectionPhases::new();
        (*this).main_thread_atomic = GarbageCollectionPhases::new();
        (*this).main_thread_atomic_cpp = GarbageCollectionPhases::new();
        (*this).main_thread_incremental = GarbageCollectionPhases::new();
        (*this).main_thread_incremental_cpp = GarbageCollectionPhases::new();
        (*this).objects = GarbageCollectionSizes::new();
        (*this).objects_cpp = GarbageCollectionSizes::new();
        (*this).memory = GarbageCollectionSizes::new();
        (*this).memory_cpp = GarbageCollectionSizes::new();
        (*this).old_generation_consumed = GarbageCollectionLimits::new();
        (*this).global_consumed = GarbageCollectionLimits::new();
        (*this).external_memory_bytes = -1;
        (*this).found_js_global_proxies = -1;
        (*this).collection_rate_in_percent = -1.0;
        (*this).collection_rate_cpp_in_percent = -1.0;
        (*this).efficiency_in_bytes_per_us = -1.0;
        (*this).efficiency_cpp_in_bytes_per_us = -1.0;
        (*this).main_thread_efficiency_in_bytes_per_us = -1.0;
        (*this).main_thread_efficiency_cpp_in_bytes_per_us = -1.0;
        (*this).collection_weight_in_percent = -1.0;
        (*this).collection_weight_cpp_in_percent = -1.0;
        (*this).main_thread_collection_weight_in_percent = -1.0;
        (*this).main_thread_collection_weight_cpp_in_percent = -1.0;
        (*this).incremental_marking_start_stop_wall_clock_duration_in_us = -1;
        (*this).total_duration_since_last_mark_compact = -1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionFullMainThreadIncrementalMark {
    pub wall_clock_duration_in_us: isize,
    pub cpp_wall_clock_duration_in_us: isize,
}

impl GarbageCollectionFullMainThreadIncrementalMark {
    #[inline]
    pub unsafe fn new() -> Self { Self { wall_clock_duration_in_us: -1, cpp_wall_clock_duration_in_us: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionFullMainThreadIncrementalSweep {
    pub wall_clock_duration_in_us: isize,
    pub cpp_wall_clock_duration_in_us: isize,
}

impl GarbageCollectionFullMainThreadIncrementalSweep {
    #[inline]
    pub unsafe fn new() -> Self { Self { wall_clock_duration_in_us: -1, cpp_wall_clock_duration_in_us: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionFullMainThreadBatchedIncrementalMark {
    pub events: vector_06e0,
}

impl rt::Destroy for GarbageCollectionFullMainThreadBatchedIncrementalMark {
    #[inline(always)]
    unsafe fn destroy(this: *mut GarbageCollectionFullMainThreadBatchedIncrementalMark) {
        GarbageCollectionFullMainThreadBatchedIncrementalMark::dtor(this)
    }
}

impl GarbageCollectionFullMainThreadBatchedIncrementalMark {
    #[inline]
    pub unsafe fn new() -> Self { Self { events: vector_06e0::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_06e0::op_assign(&raw mut (*this).events, &raw mut (*p1).events);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_06e0::dtor(&raw mut (*this).events); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionFullMainThreadBatchedIncrementalSweep {
    pub events: vector_2f5f,
}

impl rt::Destroy for GarbageCollectionFullMainThreadBatchedIncrementalSweep {
    #[inline(always)]
    unsafe fn destroy(this: *mut GarbageCollectionFullMainThreadBatchedIncrementalSweep) {
        GarbageCollectionFullMainThreadBatchedIncrementalSweep::dtor(this)
    }
}

impl GarbageCollectionFullMainThreadBatchedIncrementalSweep {
    #[inline]
    pub unsafe fn new() -> Self { Self { events: vector_2f5f::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_2f5f::op_assign(&raw mut (*this).events, &raw mut (*p1).events);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_2f5f::dtor(&raw mut (*this).events); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionYoungCycle {
    pub reason: i32,
    // The priority of the isolate during the GC cycle. A nullopt value denotes a
    // mixed priority cycle, meaning the Isolate's priority was changed while the
    // cycle was in progress.
    pub priority: optional_Priority,
    pub total_wall_clock_duration_in_us: isize,
    pub main_thread_wall_clock_duration_in_us: isize,
    pub collection_rate_in_percent: f64,
    pub efficiency_in_bytes_per_us: f64,
    pub main_thread_efficiency_in_bytes_per_us: f64,
    pub total_cpp: GarbageCollectionPhases,
    pub objects_cpp: GarbageCollectionSizes,
    pub memory_cpp: GarbageCollectionSizes,
    pub collection_rate_cpp_in_percent: f64,
    pub efficiency_cpp_in_bytes_per_us: f64,
    pub main_thread_efficiency_cpp_in_bytes_per_us: f64,
}

impl GarbageCollectionYoungCycle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).reason = -1;
        (*this).priority = optional_Priority::new(nullopt);
        (*this).total_wall_clock_duration_in_us = -1;
        (*this).main_thread_wall_clock_duration_in_us = -1;
        (*this).collection_rate_in_percent = -1.0;
        (*this).efficiency_in_bytes_per_us = -1.0;
        (*this).main_thread_efficiency_in_bytes_per_us = -1.0;
        (*this).total_cpp = GarbageCollectionPhases::new();
        (*this).objects_cpp = GarbageCollectionSizes::new();
        (*this).memory_cpp = GarbageCollectionSizes::new();
        (*this).collection_rate_cpp_in_percent = -1.0;
        (*this).efficiency_cpp_in_bytes_per_us = -1.0;
        (*this).main_thread_efficiency_cpp_in_bytes_per_us = -1.0;
    }
}

// Note: These structs do not define any constructor, and declare most fields as
// const, to force initializing them when using aggregate (designated)
// initialization.
// Those structs are meant to be created in V8 and read by embedders.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleDecoded {
    pub async_: bool,
    pub streamed: bool,
    pub success: bool,
    pub module_size_in_bytes: usize,
    pub function_count: usize,
    // Optional field; only set if a high-resolution clock is available.
    pub wall_clock_duration_in_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleCompiled {
    pub async_: bool,
    pub streamed: bool,
    pub cached: bool,
    pub deserialized: bool,
    pub lazy: bool,
    pub success: bool,
    pub code_size_in_bytes: usize,
    pub liftoff_bailout_count: usize,
    // Optional field; only set if a high-resolution clock is available.
    pub wall_clock_duration_in_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleInstantiated {
    pub async_: bool,
    pub success: bool,
    pub imported_function_count: usize,
    // Optional field; only set if a high-resolution clock is available.
    pub wall_clock_duration_in_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModulesPerIsolate {
    pub count: usize,
}

// *
// This class serves as a base class for recording event-based metrics in V8.
// There a two kinds of metrics, those which are expected to be thread-safe and
// whose implementation is required to fulfill this requirement and those whose
// implementation does not have that requirement and only needs to be
// executable on the main thread. If such an event is triggered from a
// background thread, it will be delayed and executed by the foreground task
// runner.
//
// The embedder is expected to call v8::Isolate::SetMetricsRecorder()
// providing its implementation and have the virtual methods overwritten
// for the events it cares about.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_vtable {
    pub destroy: unsafe fn(*mut Recorder),
    pub delete: unsafe fn(*mut Recorder),
    pub AddMainThreadEvent: unsafe fn(*mut Recorder, *const GarbageCollectionFullCycle, usize),
    pub AddMainThreadEvent_2: unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub AddMainThreadEvent_3:
        unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalMark, usize),
    pub AddMainThreadEvent_4: unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub AddMainThreadEvent_5:
        unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, usize),
    pub AddMainThreadEvent_6: unsafe fn(*mut Recorder, *const GarbageCollectionYoungCycle, usize),
    pub AddMainThreadEvent_7: unsafe fn(*mut Recorder, *const WasmModuleDecoded, usize),
    pub AddMainThreadEvent_8: unsafe fn(*mut Recorder, *const WasmModuleCompiled, usize),
    pub AddMainThreadEvent_9: unsafe fn(*mut Recorder, *const WasmModuleInstantiated, usize),
    pub AddThreadSafeEvent: unsafe fn(*mut Recorder, *const WasmModulesPerIsolate),
    pub NotifyIsolateDisposal: unsafe fn(*mut Recorder),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder {
    pub vptr: *const rt::Table,
}

pub static Recorder_VTABLE: rt::Const<(rt::VTable<Recorder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Recorder_vtable {
        destroy: Recorder::dtor,
        delete: |p0| unsafe {
            Recorder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AddMainThreadEvent: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullCycle_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_2: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalMark_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_3: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalMark_ref(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_4: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalSweep_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_5: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalSweep_ref(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        AddMainThreadEvent_6: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_GarbageCollectionYoungCycle_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_7: |p0, p1, p2| unsafe { Recorder::AddMainThreadEvent(p0, p1, rt::same_bytes(p2)) },
        AddMainThreadEvent_8: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_WasmModuleCompiled_ref(p0, p1, rt::same_bytes(p2))
        },
        AddMainThreadEvent_9: |p0, p1, p2| unsafe {
            Recorder::AddMainThreadEvent_WasmModuleInstantiated_ref(p0, p1, rt::same_bytes(p2))
        },
        AddThreadSafeEvent: Recorder::AddThreadSafeEvent,
        NotifyIsolateDisposal: Recorder::NotifyIsolateDisposal,
    },
},));

impl Recorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Recorder_VTABLE.0.0.slots as *const rt::Table } }
}

// A unique identifier for a context in this Isolate.
// It is guaranteed to not be reused throughout the lifetime of the Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder_ContextId {
    pub id_: usize,
}

impl Recorder_ContextId {
    #[inline]
    pub unsafe fn new() -> Self { Self { id_: Self::kEmptyId } }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.id_ == Self::kEmptyId }

    #[inline]
    pub unsafe fn Empty() -> Self { Self::new_usize(Self::kEmptyId) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.id_ == other.id_ }

    #[inline]
    pub unsafe fn new_usize(id: usize) -> Self { Self { id_: id } }

    pub const kEmptyId: usize = 0;
}

impl Recorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullCycle_ref(
        this: *mut Self,
        p1: *const GarbageCollectionFullCycle,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalMark_ref(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadIncrementalMark,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalMark_ref(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullMainThreadIncrementalSweep_ref(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadIncrementalSweep,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionFullMainThreadBatchedIncrementalSweep_ref(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_GarbageCollectionYoungCycle_ref(
        this: *mut Self,
        p1: *const GarbageCollectionYoungCycle,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent(this: *mut Self, p1: *const WasmModuleDecoded, p2: Recorder_ContextId) {}

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleCompiled_ref(
        this: *mut Self,
        p1: *const WasmModuleCompiled,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_WasmModuleInstantiated_ref(
        this: *mut Self,
        p1: *const WasmModuleInstantiated,
        p2: Recorder_ContextId,
    ) {
    }

    #[inline]
    pub unsafe fn AddThreadSafeEvent(this: *mut Self, p1: *const WasmModulesPerIsolate) {}

    #[inline]
    pub unsafe fn NotifyIsolateDisposal(this: *mut Self) {}
}

// *
// Experimental API intended for the LongTasks UKM (crbug.com/1173527).
// The Reset() method should be called at the start of a potential
// long task. The Get() method returns durations of V8 work that
// happened during the task.
//
// This API is experimental and may be removed/changed in the future.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LongTaskStats {
    pub gc_full_atomic_wall_clock_duration_us: isize,
    pub gc_full_incremental_wall_clock_duration_us: isize,
    pub gc_young_wall_clock_duration_us: isize,
    // Only collected with --slow-histograms
    pub v8_execute_us: isize,
}

impl LongTaskStats {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            gc_full_atomic_wall_clock_duration_us: 0,
            gc_full_incremental_wall_clock_duration_us: 0,
            gc_young_wall_clock_duration_us: 0,
            v8_execute_us: 0,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn Reset(isolate: *mut Isolate) { Internals::IncrementLongTasksStatsCounter(isolate); }
}
