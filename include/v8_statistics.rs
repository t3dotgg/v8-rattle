// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-statistics.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::lib::span::span;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[cfg(not(feature = "libv8.so"))]
/// Controls how the default MeasureMemoryDelegate reports the result of
/// the memory measurement to JS. With Summary only the total size is reported.
/// With kDetailed the result includes the size of each native context.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeasureMemoryMode {
    Summary,
    Detailed,
}

#[cfg(not(feature = "libv8.so"))]
/// Controls how promptly a memory measurement request is executed.
/// By default the measurement is folded with the next scheduled GC which may
/// happen after a while and is forced after some timeout.
/// The Eager mode starts incremental GC right away and is useful for testing.
/// The Lazy mode does not force GC.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MeasureMemoryExecution {
    Default,
    Eager,
    Lazy,
}

/// The delegate is used in Isolate::measure_memory API.
///
/// It specifies the contexts that need to be measured and gets called when
/// the measurement is completed to report the results.
///
/// Both measurement_complete() callbacks will be invoked on completion.
/// Each implementation of this class should hence implement only one of them,
/// and leave the other empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate {
    pub vptr: *const rt::Table,
}

impl MeasureMemoryDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(MEASURE_MEMORY_DELEGATE_VTABLE) } }
}

/// Holds the result of a memory measurement request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateResult {
    /// Two spans of equal length: the first includes each context for which
    /// should_measure returned true and that was not garbage collected while
    /// the memory measurement was in progress; the second includes the size
    /// of the respective context.
    pub contexts: *const span<Local<Context>, *const Local<Context>>,
    pub sizes_in_bytes: *const span<usize, *const usize>,
    /// Total size of objects that were not attributed to any context (i.e. are
    /// likely shared objects).
    pub unattributed_size_in_bytes: usize,
    /// Total size of generated code for Wasm (shared across contexts).
    pub wasm_code_size_in_bytes: usize,
    /// Total size of Wasm metadata (except code; shared across contexts).
    pub wasm_metadata_size_in_bytes: usize,
}

impl MeasureMemoryDelegate {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MeasureMemoryDelegateVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if the size of the given context needs to be measured.
    #[inline(always)]
    pub unsafe fn should_measure(this: *mut Self, context: Local<Context>) -> bool {
        ((**(this as *const *const MeasureMemoryDelegateVtable)).should_measure)(this, rt::same_bytes(context))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_measurement_complete(this: *mut Self, result: MeasureMemoryDelegateResult) {
        ((**(this as *const *const MeasureMemoryDelegateVtable)).measurement_complete)(this, result)
    }

    /// This function is called when memory measurement finishes.
    ///
    /// \param result the result of the measurement.
    #[inline]
    pub unsafe fn measurement_complete(this: *mut Self, result: MeasureMemoryDelegateResult) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateVtable {
    pub destroy: unsafe fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MeasureMemoryDelegate),
    pub should_measure: unsafe fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

#[cfg(not(feature = "libv8.so"))]
pub static MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MeasureMemoryDelegateVtable {
            destroy: MeasureMemoryDelegate::destroy,
            delete: |p0| unsafe {
                MeasureMemoryDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            should_measure: |p0, p1| rt::pure_virtual(),
            measurement_complete: MeasureMemoryDelegate::measurement_complete,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MeasureMemoryDelegate as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Collection of shared per-process V8 memory information.
///
/// Instances of this class can be passed to
/// v8::V8::get_shared_memory_statistics to get shared memory statistics from V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryStatistics {
    pub read_only_space_size: usize,
    pub read_only_space_used_size: usize,
    pub read_only_space_physical_size: usize,
}

/// Collection of V8 heap information.
///
/// Instances of this class can be passed to v8::Isolate::get_heap_statistics to
/// get heap statistics from V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics {
    pub total_heap_size: usize,
    pub total_heap_size_executable: usize,
    pub total_physical_size: usize,
    pub total_available_size: usize,
    pub used_heap_size: usize,
    pub heap_size_limit: usize,
    pub malloced_memory: usize,
    pub external_memory: usize,
    pub peak_malloced_memory: usize,
    pub does_zap_garbage: bool,
    pub number_of_native_contexts: usize,
    pub number_of_detached_contexts: usize,
    pub total_global_handles_size: usize,
    pub used_global_handles_size: usize,
    pub total_allocated_bytes: usize,
}

impl HeapStatistics {
    #[inline]
    pub unsafe fn total_heap_size(this: *mut Self) -> usize { (*this).total_heap_size }

    #[inline]
    pub unsafe fn total_heap_size_executable(this: *mut Self) -> usize { (*this).total_heap_size_executable }

    #[inline]
    pub unsafe fn total_physical_size(this: *mut Self) -> usize { (*this).total_physical_size }

    #[inline]
    pub unsafe fn total_available_size(this: *mut Self) -> usize { (*this).total_available_size }

    #[inline]
    pub unsafe fn used_heap_size(this: *mut Self) -> usize { (*this).used_heap_size }

    #[inline]
    pub unsafe fn heap_size_limit(this: *mut Self) -> usize { (*this).heap_size_limit }

    #[inline]
    pub unsafe fn malloced_memory(this: *mut Self) -> usize { (*this).malloced_memory }

    #[inline]
    pub unsafe fn external_memory(this: *mut Self) -> usize { (*this).external_memory }

    #[inline]
    pub unsafe fn peak_malloced_memory(this: *mut Self) -> usize { (*this).peak_malloced_memory }

    #[inline]
    pub unsafe fn number_of_native_contexts(this: *mut Self) -> usize { (*this).number_of_native_contexts }

    #[inline]
    pub unsafe fn number_of_detached_contexts(this: *mut Self) -> usize { (*this).number_of_detached_contexts }

    /// Returns the total number of bytes allocated since the Isolate was created.
    /// This includes all heap objects allocated in any space (new, old, code,
    /// etc.).
    #[inline]
    pub unsafe fn total_allocated_bytes(this: *mut Self) -> usize { (*this).total_allocated_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSpaceStatistics {
    pub space_name: *const i8,
    pub space_size: usize,
    pub space_used_size: usize,
    pub space_available_size: usize,
    pub physical_space_size: usize,
}

impl HeapSpaceStatistics {
    #[inline]
    pub unsafe fn space_name(this: *mut Self) -> *const i8 { (*this).space_name }

    #[inline]
    pub unsafe fn space_size(this: *mut Self) -> usize { (*this).space_size }

    #[inline]
    pub unsafe fn space_used_size(this: *mut Self) -> usize { (*this).space_used_size }

    #[inline]
    pub unsafe fn space_available_size(this: *mut Self) -> usize { (*this).space_available_size }

    #[inline]
    pub unsafe fn physical_space_size(this: *mut Self) -> usize { (*this).physical_space_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectStatistics {
    pub object_type: *const i8,
    pub object_sub_type: *const i8,
    pub object_count: usize,
    pub object_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCodeStatistics {
    pub code_and_metadata_size: usize,
    pub bytecode_and_metadata_size: usize,
    pub external_script_source_size: usize,
    pub cpu_profiler_metadata_size: usize,
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_statistics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
