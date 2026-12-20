// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.cc, src/logging/counters.h
// What libv8.so has in another form than src/logging/counters.rs, or alone.

use super::*;
use crate::lib::atomic::AtomicPtrI32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsTable {
    pub lookup_function: Option<unsafe extern "C" fn(*const i8) -> *mut i32>,
    pub create_histogram_function: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_function: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
}

impl StatsTable {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples.
    #[inline]
    pub unsafe fn set_create_histogram_function(
        this: *mut Self,
        f: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        (*this).create_histogram_function = f;
    }

    /// Register an application-defined function to add a sample
    /// to a histogram created with create_histogram function.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(
        this: *mut Self,
        f: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
    ) {
        (*this).add_histogram_sample_function = f;
    }
}

/// StatsCounters are dynamically created values which can be tracked in the
/// StatsTable. They are designed to be lightweight to create and easy to use.
///
/// Internally, a counter represents a value in a row of a StatsTable.
/// The row has a 32bit value for each process/thread in the table and also
/// a name (stored in the table metadata). Since the storage location can be
/// thread-specific, this class cannot be shared across threads.
/// This class is thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounter {
    pub counters: *mut Counters,
    pub name: *const i8,
    /// A pointer to an atomic, set atomically in {get_ptr}.
    pub ptr: AtomicPtrI32,
}

impl StatsCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            counters: std::ptr::null_mut::<Counters>(),
            name: std::ptr::null::<i8>(),
            ptr: AtomicPtrI32::from_d(std::ptr::null_mut::<atomic<i32, AtomicBaseTrue<i32>>>()),
        }
    }
}

/// A Histogram represents a dynamically created histogram in the
/// StatsTable.  Note: This class is thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Histogram {
    pub name: *const i8,
    pub min: i32,
    pub max: i32,
    pub num_buckets: i32,
    pub histogram: AtomicPtr<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>,
    pub counters: *mut Counters,
    pub mutex: Mutex,
}

impl Histogram {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).histogram = AtomicPtr::<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        (*this).name = name;
        (*this).min = min;
        (*this).max = max;
        (*this).num_buckets = num_buckets;
        AtomicPtr::<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>::assign(
            &raw mut (*this).histogram,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).counters = counters;
    }

    /// Reset the cached internal pointer to nullptr; the histogram will be
    /// created lazily, the first time it is needed.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        AtomicPtr::<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>::assign(
            &raw mut (*this).histogram,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

impl Counters {
    /// Register an application-defined function to add a sample
    /// to a histogram. Will be used in all subsequent sample additions.
    /// Note: Must be called on the main thread.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(
        this: *mut Self,
        f: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>,
    ) {
        StatsTable::set_add_histogram_sample_function(&raw mut (*this).stats_table, f);
    }
}

impl StatsTable {
    /// Register an application-defined function for recording
    /// subsequent counter statistics.
    pub unsafe fn set_counter_function(this: *mut Self, f: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        (*this).lookup_function = f;
    }
}

impl Counters {
    /// Register an application-defined function for recording
    /// subsequent counter statistics. Note: Must be called on the main
    /// thread.
    pub unsafe fn reset_counter_function(this: *mut Self, f: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        StatsTable::set_counter_function(&raw mut (*this).stats_table, f);
        let mut resetter = StatsCounterResetter::new(this);
        CountersVisitor::start(&raw mut resetter.base);
    }
}

impl Counters {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples. Note: Must be called on
    /// the main thread.
    pub unsafe fn reset_create_histogram_function(
        this: *mut Self,
        f: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        StatsTable::set_create_histogram_function(&raw mut (*this).stats_table, f);
        let mut resetter = HistogramResetter::new(this);
        CountersVisitor::start(&raw mut resetter.base);
    }
}

impl DelayedCounterUpdates {
    #[inline(never)]
    pub unsafe fn publish_impl(this: *mut Self, isolate: *mut Isolate) {
        rt::scoped!(vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>, updates = vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::new());
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::swap(
                &raw mut updates,
                &raw mut (*this).outstanding_updates,
            );
            __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                &raw mut (*this).has_updates.base,
                false,
                MEMORY_ORDER_RELAXED,
            );
        }
        for update in rt::each(
            vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::begin_mut(&raw mut updates).__i,
            vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::end_mut(&raw mut updates).__i,
        ) {
            let histogram_update = get_if_2::<VariantStatsCounterUpdate, HistogramUpdate, 0>(update);
            if !histogram_update.is_null() {
                let object = Isolate::counters(isolate);
                let histogram: *mut Histogram =
                    (*histogram_update).fn_.get::<unsafe fn(*mut Counters) -> *mut Histogram, _>(object)(
                        (*histogram_update).fn_.adjust(object),
                    );
                Histogram::add_sample(histogram, (*histogram_update).sample);
            } else {
                let timed_histogram_update = get_if_2::<VariantStatsCounterUpdate, TimedHistogramUpdate, 1>(update);
                if !timed_histogram_update.is_null() {
                    let object = Isolate::counters(isolate);
                    let histogram: *mut TimedHistogram = (*timed_histogram_update).fn_.get::<unsafe fn(
                        *mut Counters,
                    )
                        -> *mut TimedHistogram, _>(
                        object
                    )(
                        (*timed_histogram_update).fn_.adjust(object)
                    );
                    TimedHistogram::add_timed_sample(histogram, (*timed_histogram_update).sample);
                } else {
                    let stats_counter_update = *get_3::<VariantStatsCounterUpdate, StatsCounterUpdate, 0>(update);
                    let object = Isolate::counters(isolate);
                    let stats_counter: *mut StatsCounter =
                        stats_counter_update.fn_.get::<unsafe fn(*mut Counters) -> *mut StatsCounter, _>(object)(
                            stats_counter_update.fn_.adjust(object),
                        );
                    StatsCounter::increment(stats_counter, stats_counter_update.increment);
                }
            }
        }
    }
}
