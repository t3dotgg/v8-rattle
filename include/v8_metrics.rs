// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-metrics.h

use crate::include::v8_isolate::{Isolate, IsolatePriority};
use crate::include::v8_maybe::New;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::vector;
use crate::src::base::flags::Eq;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::Internals;
#[cfg(not(feature = "libv8.so"))]
use crate::src::logging::metrics::DynAddMainThreadEvent;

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
    /// The priority of the isolate during the GC cycle. A nullopt value denotes a
    /// mixed priority cycle, meaning the Isolate's priority was changed while the
    /// cycle was in progress.
    pub priority: optional<IsolatePriority>,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).reason = -1;
        (*this).incremental_marking_reason = -1;
        (*this).growing_mode = -1;
        (*this).priority = optional::<IsolatePriority>::from_nullopt_t_isolate_priority(NULLOPT);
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

rt::forward!(GarbageCollectionFullMainThreadIncrementalMark as New: new() -> Self = Self::new);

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

rt::forward!(GarbageCollectionFullMainThreadIncrementalSweep as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionBatchedEvents<EventType> {
    pub events: vector<EventType, allocator<EventType>>,
}

pub type GarbageCollectionFullMainThreadBatchedIncrementalMark =
    GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>;

impl<EventType: Copy> GarbageCollectionBatchedEvents<EventType> {
    #[inline]
    pub unsafe fn new() -> Self { Self { events: vector::new() } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        vector::assign_move(&raw mut (*this).events, &raw mut (*other).events);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).events); }
}

pub type GarbageCollectionFullMainThreadBatchedIncrementalSweep =
    GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>;

impl<EventType: Copy> rt::Destroy for GarbageCollectionBatchedEvents<EventType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GarbageCollectionBatchedEvents<EventType>) {
        GarbageCollectionBatchedEvents::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectionYoungCycle {
    pub reason: i32,
    /// The priority of the isolate during the GC cycle. A nullopt value denotes a
    /// mixed priority cycle, meaning the Isolate's priority was changed while the
    /// cycle was in progress.
    pub priority: optional<IsolatePriority>,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).reason = -1;
        (*this).priority = optional::<IsolatePriority>::from_nullopt_t_isolate_priority(NULLOPT);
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

/// Note: These structs do not define any constructor, and declare most fields as
/// const, to force initializing them when using aggregate (designated)
/// initialization.
/// Those structs are meant to be created in V8 and read by embedders.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleDecoded {
    pub async_: bool,
    pub streamed: bool,
    pub success: bool,
    pub module_size_in_bytes: usize,
    pub function_count: usize,
    /// Optional field; only set if a high-resolution clock is available.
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
    /// Optional field; only set if a high-resolution clock is available.
    pub wall_clock_duration_in_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleInstantiated {
    pub async_: bool,
    pub success: bool,
    pub imported_function_count: usize,
    /// Optional field; only set if a high-resolution clock is available.
    pub wall_clock_duration_in_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModulesPerIsolate {
    pub count: usize,
}

/// This class serves as a base class for recording event-based metrics in V8.
/// There a two kinds of metrics, those which are expected to be thread-safe and
/// whose implementation is required to fulfill this requirement and those whose
/// implementation does not have that requirement and only needs to be
/// executable on the main thread. If such an event is triggered from a
/// background thread, it will be delayed and executed by the foreground task
/// runner.
///
/// The embedder is expected to call v8::Isolate::set_metrics_recorder()
/// providing its implementation and have the virtual methods overwritten
/// for the events it cares about.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Recorder {
    pub vptr: *const rt::Table,
}

impl Recorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(RECORDER_VTABLE) } }
}

/// A unique identifier for a context in this Isolate.
/// It is guaranteed to not be reused throughout the lifetime of the Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderContextId {
    pub id: usize,
}

impl RecorderContextId {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: Self::EMPTY_ID } }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.id == Self::EMPTY_ID }

    #[inline]
    pub unsafe fn empty() -> Self { Self::with_id(Self::EMPTY_ID) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.id == other.id }

    #[inline]
    pub unsafe fn with_id(id: usize) -> Self { Self { id } }

    pub const EMPTY_ID: usize = 0;
}

impl Recorder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event(
        this: *mut Self,
        p1: *const GarbageCollectionFullCycle,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event(this: *mut Self, p1: *const GarbageCollectionFullCycle, p2: RecorderContextId) {
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadIncrementalMark,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_3)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
        p2: RecorderContextId,
    ) {
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadIncrementalSweep,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_5)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        this: *mut Self,
        p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_garbage_collection_young_cycle(
        this: *mut Self,
        p1: *const GarbageCollectionYoungCycle,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_6)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_young_cycle(
        this: *mut Self,
        p1: *const GarbageCollectionYoungCycle,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_wasm_module_decoded(
        this: *mut Self,
        p1: *const WasmModuleDecoded,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_7)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_decoded(
        this: *mut Self,
        p1: *const WasmModuleDecoded,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_wasm_module_compiled(
        this: *mut Self,
        p1: *const WasmModuleCompiled,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_8)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        this: *mut Self,
        p1: *const WasmModuleCompiled,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_wasm_module_instantiated(
        this: *mut Self,
        p1: *const WasmModuleInstantiated,
        p2: RecorderContextId,
    ) {
        ((**(this as *const *const RecorderVtable)).add_main_thread_event_9)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        this: *mut Self,
        p1: *const WasmModuleInstantiated,
        p2: RecorderContextId,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_add_thread_safe_event(this: *mut Self, p1: *const WasmModulesPerIsolate) {
        ((**(this as *const *const RecorderVtable)).add_thread_safe_event)(this, p1)
    }

    #[inline]
    pub unsafe fn add_thread_safe_event(this: *mut Self, p1: *const WasmModulesPerIsolate) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_notify_isolate_disposal(this: *mut Self) {
        ((**(this as *const *const RecorderVtable)).notify_isolate_disposal)(this)
    }

    #[inline]
    pub unsafe fn notify_isolate_disposal(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderVtable {
    pub destroy: unsafe fn(*mut Recorder),
    pub delete: unsafe fn(*mut Recorder),
    pub add_main_thread_event: unsafe fn(*mut Recorder, *const GarbageCollectionFullCycle, usize),
    pub add_main_thread_event_2: unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub add_main_thread_event_3:
        unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalMark, usize),
    pub add_main_thread_event_4:
        unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub add_main_thread_event_5:
        unsafe fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, usize),
    pub add_main_thread_event_6: unsafe fn(*mut Recorder, *const GarbageCollectionYoungCycle, usize),
    pub add_main_thread_event_7: unsafe fn(*mut Recorder, *const WasmModuleDecoded, usize),
    pub add_main_thread_event_8: unsafe fn(*mut Recorder, *const WasmModuleCompiled, usize),
    pub add_main_thread_event_9: unsafe fn(*mut Recorder, *const WasmModuleInstantiated, usize),
    pub add_thread_safe_event: unsafe fn(*mut Recorder, *const WasmModulesPerIsolate),
    pub notify_isolate_disposal: unsafe fn(*mut Recorder),
}

#[cfg(not(feature = "libv8.so"))]
pub static RECORDER_VTABLE: rt::Const<(rt::VTable<RecorderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RecorderVtable {
        destroy: Recorder::destroy,
        delete: |p0| unsafe {
            Recorder::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        add_main_thread_event: |p0, p1, p2| unsafe { Recorder::add_main_thread_event(p0, p1, rt::same_bytes(p2)) },
        add_main_thread_event_2: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_3: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_4: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_5: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
                p0,
                p1,
                rt::same_bytes(p2),
            )
        },
        add_main_thread_event_6: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_garbage_collection_young_cycle(p0, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_7: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_wasm_module_decoded(p0, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_8: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_wasm_module_compiled(p0, p1, rt::same_bytes(p2))
        },
        add_main_thread_event_9: |p0, p1, p2| unsafe {
            Recorder::add_main_thread_event_wasm_module_instantiated(p0, p1, rt::same_bytes(p2))
        },
        add_thread_safe_event: Recorder::add_thread_safe_event,
        notify_isolate_disposal: Recorder::notify_isolate_disposal,
    },
},));

rt::forward!(RecorderContextId as Eq<RecorderContextId>: eq(this: Self, other: Self) -> bool = Self::eq);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<GarbageCollectionFullCycle>: dyn_add_main_thread_event(this: *mut Self, p1: *const GarbageCollectionFullCycle, p2: RecorderContextId) = Self::dyn_add_main_thread_event);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<GarbageCollectionFullMainThreadBatchedIncrementalMark>: dyn_add_main_thread_event(this: *mut Self, p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark, p2: RecorderContextId) = Self::dyn_add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<GarbageCollectionFullMainThreadBatchedIncrementalSweep>: dyn_add_main_thread_event(this: *mut Self, p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, p2: RecorderContextId) = Self::dyn_add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<GarbageCollectionYoungCycle>: dyn_add_main_thread_event(this: *mut Self, p1: *const GarbageCollectionYoungCycle, p2: RecorderContextId) = Self::dyn_add_main_thread_event_garbage_collection_young_cycle);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<WasmModuleDecoded>: dyn_add_main_thread_event(this: *mut Self, p1: *const WasmModuleDecoded, p2: RecorderContextId) = Self::dyn_add_main_thread_event_wasm_module_decoded);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<WasmModuleCompiled>: dyn_add_main_thread_event(this: *mut Self, p1: *const WasmModuleCompiled, p2: RecorderContextId) = Self::dyn_add_main_thread_event_wasm_module_compiled);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(Recorder as DynAddMainThreadEvent<WasmModuleInstantiated>: dyn_add_main_thread_event(this: *mut Self, p1: *const WasmModuleInstantiated, p2: RecorderContextId) = Self::dyn_add_main_thread_event_wasm_module_instantiated);

/// Experimental API intended for the LongTasks UKM (crbug.com/1173527).
/// The Reset() method should be called at the start of a potential
/// long task. The Get() method returns durations of V8 work that
/// happened during the task.
///
/// This API is experimental and may be removed/changed in the future.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LongTaskStats {
    pub gc_full_atomic_wall_clock_duration_us: isize,
    pub gc_full_incremental_wall_clock_duration_us: isize,
    pub gc_young_wall_clock_duration_us: isize,
    /// Only collected with --slow-histograms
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

    /// Resets durations of V8 work for the new task.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn reset(isolate: *mut Isolate) { Internals::increment_long_tasks_stats_counter(isolate); }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_metrics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
