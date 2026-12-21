// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.cc, src/logging/counters.h
// What libv8.so has in another form than src/logging/counters.rs, or alone.

use super::*;
use crate::lib::atomic::{AtomicBaseI32, AtomicPtrI32};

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
        &self,
        f: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        self.m().create_histogram_function = f;
    }

    /// Register an application-defined function to add a sample
    /// to a histogram created with create_histogram function.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(&self, f: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>) {
        self.m().add_histogram_sample_function = f;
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
    pub counters: Ptr<Counters>,
    pub name: Ptr<i8>,
    /// A pointer to an atomic, set atomically in {get_ptr}.
    pub ptr: AtomicPtrI32,
}

impl StatsCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { counters: Ptr::null(), name: Ptr::null(), ptr: AtomicPtrI32::from_value(Ptr::null()) }
    }

    /// Reset the cached internal pointer.
    #[inline]
    pub unsafe fn reset(&self) { AtomicBaseI32::store(&self.ptr, Ptr::null(), MEMORY_ORDER_RELAXED); }

    /// Returns the cached address of this counter location.
    #[inline]
    pub unsafe fn get_ptr(&self) -> Ptr<atomic<i32, __atomic_base<i32>>> {
        let ptr = AtomicBaseI32::load(&self.ptr, MEMORY_ORDER_ACQUIRE);
        if !ptr.is_null() {
            return ptr;
        }
        self.setup_ptr_from_stats_table()
    }
}

/// A Histogram represents a dynamically created histogram in the
/// StatsTable.  Note: This class is thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Histogram {
    pub name: Ptr<i8>,
    pub min: i32,
    pub max: i32,
    pub num_buckets: i32,
    pub histogram: AtomicPtr<Ptr<rt::c_void>, __cxx_atomic_base_impl<Ptr<rt::c_void>>>,
    pub counters: Ptr<Counters>,
    pub mutex: Mutex,
}

impl Histogram {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().histogram = AtomicPtr::<Ptr<rt::c_void>, __cxx_atomic_base_impl<Ptr<rt::c_void>>>::new();
        self.mutex.construct();
    }
}

impl Counters {
    /// Register an application-defined function to add a sample
    /// to a histogram. Will be used in all subsequent sample additions.
    /// Note: Must be called on the main thread.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(&self, f: Option<unsafe extern "C" fn(*mut rt::c_void, i32)>) {
        self.stats_table.set_add_histogram_sample_function(f);
    }
}

impl StatsTable {
    /// Register an application-defined function for recording
    /// subsequent counter statistics.
    pub unsafe fn set_counter_function(&self, f: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        self.m().lookup_function = f;
    }
}

impl StatsCounter {
    #[inline(never)]
    pub unsafe fn setup_ptr_from_stats_table(&self) -> Ptr<atomic<i32, __atomic_base<i32>>> {
        // {Init} must have been called.
        let location = self.counters.find_location(self.name);
        let ptr: Ptr<atomic<i32, __atomic_base<i32>>> =
            if !location.is_null() { as_atomic_ptr(location) } else { UNUSED_COUNTER_DUMP.p() };
        AtomicBaseI32::store(&self.ptr, ptr, MEMORY_ORDER_RELEASE);
        ptr
    }
}

impl Counters {
    /// Register an application-defined function for recording
    /// subsequent counter statistics. Note: Must be called on the main
    /// thread.
    pub unsafe fn reset_counter_function(&self, f: Option<unsafe extern "C" fn(*const i8) -> *mut i32>) {
        self.stats_table.set_counter_function(f);
        let resetter = StatsCounterResetter::new(self.p());
        resetter.start();
    }
}

impl Counters {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples. Note: Must be called on
    /// the main thread.
    pub unsafe fn reset_create_histogram_function(
        &self,
        f: Option<unsafe extern "C" fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        self.stats_table.set_create_histogram_function(f);
        let resetter = HistogramResetter::new(self.p());
        resetter.start();
    }
}
