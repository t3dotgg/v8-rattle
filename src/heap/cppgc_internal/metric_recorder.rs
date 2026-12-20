// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/metric-recorder.h

/// *
/// Base class used for reporting GC statistics histograms. Embedders interested
/// in collecting histograms should implement the virtual AddMainThreadEvent
/// methods below and pass an instance of the implementation during Heap
/// creation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_vtable {
    pub destroy: unsafe fn(*mut MetricRecorder),
    pub delete: unsafe fn(*mut MetricRecorder),
    pub AddMainThreadEvent: unsafe fn(*mut MetricRecorder, *const MetricRecorder_GCCycle),
    pub AddMainThreadEvent_2: unsafe fn(*mut MetricRecorder, *const MetricRecorder_MainThreadIncrementalMark),
    pub AddMainThreadEvent_3: unsafe fn(*mut MetricRecorder, *const MetricRecorder_MainThreadIncrementalSweep),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder {
    pub vptr: *const rt::Table,
}

pub static MetricRecorder_VTABLE: rt::Const<(rt::VTable<MetricRecorder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorder_vtable {
        destroy: MetricRecorder::dtor,
        delete: |p0| unsafe {
            MetricRecorder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AddMainThreadEvent: MetricRecorder::AddMainThreadEvent,
        AddMainThreadEvent_2: MetricRecorder::AddMainThreadEvent_MainThreadIncrementalMark_ref,
        AddMainThreadEvent_3: MetricRecorder::AddMainThreadEvent_MainThreadIncrementalSweep_ref,
    },
},));

impl MetricRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const MetricRecorder_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_GCCycle {
    pub type_: MetricRecorder_GCCycle_Type,
    pub total: MetricRecorder_GCCycle_Phases,
    pub main_thread: MetricRecorder_GCCycle_Phases,
    pub main_thread_atomic: MetricRecorder_GCCycle_Phases,
    pub main_thread_incremental: MetricRecorder_GCCycle_IncrementalPhases,
    pub objects: MetricRecorder_GCCycle_Sizes,
    pub memory: MetricRecorder_GCCycle_Sizes,
    pub collection_rate_in_percent: f64,
    pub efficiency_in_bytes_per_us: f64,
    pub main_thread_efficiency_in_bytes_per_us: f64,
}

impl MetricRecorder_GCCycle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_ = metric_recorder_gc_cycle_type::kMajor;
        (*this).total = MetricRecorder_GCCycle_Phases::new();
        (*this).main_thread = MetricRecorder_GCCycle_Phases::new();
        (*this).main_thread_atomic = MetricRecorder_GCCycle_Phases::new();
        (*this).main_thread_incremental = MetricRecorder_GCCycle_IncrementalPhases::new();
        (*this).objects = MetricRecorder_GCCycle_Sizes::new();
        (*this).memory = MetricRecorder_GCCycle_Sizes::new();
    }
}

pub type MetricRecorder_GCCycle_Type = i32;
pub mod metric_recorder_gc_cycle_type {
    pub const kMinor: i32 = 0;
    pub const kMajor: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_GCCycle_IncrementalPhases {
    pub mark_duration_us: isize,
    pub sweep_duration_us: isize,
}

impl MetricRecorder_GCCycle_IncrementalPhases {
    #[inline]
    pub unsafe fn new() -> Self { Self { mark_duration_us: -1, sweep_duration_us: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_GCCycle_Phases {
    pub base: MetricRecorder_GCCycle_IncrementalPhases,
    pub weak_duration_us: isize,
    pub compact_duration_us: isize,
}

impl MetricRecorder_GCCycle_Phases {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: MetricRecorder_GCCycle_IncrementalPhases::new(), weak_duration_us: -1, compact_duration_us: -1 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_GCCycle_Sizes {
    pub before_bytes: isize,
    pub after_bytes: isize,
    pub freed_bytes: isize,
}

impl MetricRecorder_GCCycle_Sizes {
    #[inline]
    pub unsafe fn new() -> Self { Self { before_bytes: -1, after_bytes: -1, freed_bytes: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_MainThreadIncrementalMark {
    pub duration_us: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorder_MainThreadIncrementalSweep {
    pub duration_us: isize,
}

impl MetricRecorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn AddMainThreadEvent(this: *mut Self, event: *const MetricRecorder_GCCycle) {}

    #[inline]
    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalMark_ref(
        this: *mut Self,
        event: *const MetricRecorder_MainThreadIncrementalMark,
    ) {
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalSweep_ref(
        this: *mut Self,
        event: *const MetricRecorder_MainThreadIncrementalSweep,
    ) {
    }
}
