// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/metric-recorder.h

use std::ptr;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
/// Base class used for reporting GC statistics histograms. Embedders interested
/// in collecting histograms should implement the virtual add_main_thread_event
/// methods below and pass an instance of the implementation during Heap
/// creation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder {
    pub vptr: Ptr<rt::Table>,
}

impl MetricRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(METRIC_RECORDER_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCycle {
    pub type_: GCCycleType,
    pub total: GCCyclePhases,
    pub main_thread: GCCyclePhases,
    pub main_thread_atomic: GCCyclePhases,
    pub main_thread_incremental: IncrementalPhases,
    pub objects: GCCycleSizes,
    pub memory: GCCycleSizes,
    pub collection_rate_in_percent: f64,
    pub efficiency_in_bytes_per_us: f64,
    pub main_thread_efficiency_in_bytes_per_us: f64,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCCycleType {
    Minor,
    Major,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalPhases {
    pub mark_duration_us: isize,
    pub sweep_duration_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCyclePhases {
    pub base: IncrementalPhases,
    pub weak_duration_us: isize,
    pub compact_duration_us: isize,
}

rt::derives!(GCCyclePhases, base: IncrementalPhases);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCycleSizes {
    pub before_bytes: isize,
    pub after_bytes: isize,
    pub freed_bytes: isize,
}

impl IncrementalPhases {
    #[inline]
    pub unsafe fn new() -> Self { Self { mark_duration_us: -1, sweep_duration_us: -1 } }
}

impl GCCyclePhases {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: IncrementalPhases::new(), weak_duration_us: -1, compact_duration_us: -1 }
    }
}

impl GCCycleSizes {
    #[inline]
    pub unsafe fn new() -> Self { Self { before_bytes: -1, after_bytes: -1, freed_bytes: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainThreadIncrementalMark {
    pub duration_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MainThreadIncrementalSweep {
    pub duration_us: isize,
}

impl GCCycle {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().type_ = GCCycleType::Major;
        self.m().total = GCCyclePhases::new();
        self.m().main_thread = GCCyclePhases::new();
        self.m().main_thread_atomic = GCCyclePhases::new();
        self.m().main_thread_incremental = IncrementalPhases::new();
        self.m().objects = GCCycleSizes::new();
        self.m().memory = GCCycleSizes::new();
    }
}

impl MetricRecorder {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MetricRecorderVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event(&self, event: Ptr<GCCycle>) {
        ((*self.p().cast::<Ptr<MetricRecorderVtable>>()).add_main_thread_event)(self.p().raw(), event.raw())
    }

    #[inline]
    pub unsafe fn add_main_thread_event(&self, event: Ptr<GCCycle>) {}

    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_main_thread_incremental_mark(&self, event: Ptr<MainThreadIncrementalMark>) {
        ((*self.p().cast::<Ptr<MetricRecorderVtable>>()).add_main_thread_event_2)(self.p().raw(), event.raw())
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_mark(&self, event: Ptr<MainThreadIncrementalMark>) {}

    #[inline(always)]
    pub unsafe fn dyn_add_main_thread_event_main_thread_incremental_sweep(
        &self,
        event: Ptr<MainThreadIncrementalSweep>,
    ) {
        ((*self.p().cast::<Ptr<MetricRecorderVtable>>()).add_main_thread_event_3)(self.p().raw(), event.raw())
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(&self, event: Ptr<MainThreadIncrementalSweep>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderVtable {
    pub destroy: unsafe fn(*mut MetricRecorder),
    pub delete: unsafe fn(*mut MetricRecorder),
    pub add_main_thread_event: unsafe fn(*mut MetricRecorder, *const GCCycle),
    pub add_main_thread_event_2: unsafe fn(*mut MetricRecorder, *const MainThreadIncrementalMark),
    pub add_main_thread_event_3: unsafe fn(*mut MetricRecorder, *const MainThreadIncrementalSweep),
}

pub static METRIC_RECORDER_VTABLE: rt::Const<(rt::VTable<MetricRecorderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MetricRecorderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        add_main_thread_event: |p0, p1| unsafe { (*p0).add_main_thread_event(Ptr::new(p1)) },
        add_main_thread_event_2: |p0, p1| unsafe {
            (*p0).add_main_thread_event_main_thread_incremental_mark(Ptr::new(p1))
        },
        add_main_thread_event_3: |p0, p1| unsafe {
            (*p0).add_main_thread_event_main_thread_incremental_sweep(Ptr::new(p1))
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/metric_recorder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
