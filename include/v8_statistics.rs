// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-statistics.h

use crate::lib::span::{__Cr_span_af3c9, span_const_Local_Context};

/// *
/// Controls how the default MeasureMemoryDelegate reports the result of
/// the memory measurement to JS. With kSummary only the total size is reported.
/// With kDetailed the result includes the size of each native context.
pub type MeasureMemoryMode = i32;
pub mod measure_memory_mode {
    pub const kSummary: i32 = 0;
    pub const kDetailed: i32 = 1;
}

/// *
/// Controls how promptly a memory measurement request is executed.
/// By default the measurement is folded with the next scheduled GC which may
/// happen after a while and is forced after some timeout.
/// The kEager mode starts incremental GC right away and is useful for testing.
/// The kLazy mode does not force GC.
pub type MeasureMemoryExecution = i32;
pub mod measure_memory_execution {
    pub const kDefault: i32 = 0;
    pub const kEager: i32 = 1;
    pub const kLazy: i32 = 2;
}

/// *
/// The delegate is used in Isolate::MeasureMemory API.
///
/// It specifies the contexts that need to be measured and gets called when
/// the measurement is completed to report the results.
///
/// Both MeasurementComplete() callbacks will be invoked on completion.
/// Each implementation of this class should hence implement only one of them,
/// and leave the other empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate_vtable {
    pub destroy: unsafe fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MeasureMemoryDelegate),
    pub ShouldMeasure: unsafe fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub MeasurementComplete: unsafe fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegate_Result_),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate {
    pub vptr: *const rt::Table,
}

pub static MeasureMemoryDelegate_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MeasureMemoryDelegate_vtable {
            destroy: MeasureMemoryDelegate::dtor,
            delete: |p0| unsafe {
                MeasureMemoryDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ShouldMeasure: |p0, p1| rt::pure_virtual(),
            MeasurementComplete: MeasureMemoryDelegate::MeasurementComplete,
        },
    },));

impl MeasureMemoryDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const MeasureMemoryDelegate_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// * Holds the result of a memory measurement request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegate_Result_ {
    /// *
    /// Two spans of equal length: the first includes each context for which
    /// ShouldMeasure returned true and that was not garbage collected while
    /// the memory measurement was in progress; the second includes the size
    /// of the respective context.
    pub contexts: *const span_const_Local_Context,
    pub sizes_in_bytes: *const __Cr_span_af3c9<usize, *const usize>,
    /// *
    /// Total size of objects that were not attributed to any context (i.e. are
    /// likely shared objects).
    pub unattributed_size_in_bytes: usize,
    /// * Total size of generated code for Wasm (shared across contexts).
    pub wasm_code_size_in_bytes: usize,
    /// * Total size of Wasm metadata (except code; shared across contexts).
    pub wasm_metadata_size_in_bytes: usize,
}

impl MeasureMemoryDelegate {
    /// *
    /// This function is called when memory measurement finishes.
    ///
    /// \param result the result of the measurement.
    #[inline]
    pub unsafe fn MeasurementComplete(this: *mut Self, result: MeasureMemoryDelegate_Result_) {}
}

/// *
/// Collection of shared per-process V8 memory information.
///
/// Instances of this class can be passed to
/// v8::V8::GetSharedMemoryStatistics to get shared memory statistics from V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryStatistics {
    pub read_only_space_size_: usize,
    pub read_only_space_used_size_: usize,
    pub read_only_space_physical_size_: usize,
}

/// *
/// Collection of V8 heap information.
///
/// Instances of this class can be passed to v8::Isolate::GetHeapStatistics to
/// get heap statistics from V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics {
    pub total_heap_size_: usize,
    pub total_heap_size_executable_: usize,
    pub total_physical_size_: usize,
    pub total_available_size_: usize,
    pub used_heap_size_: usize,
    pub heap_size_limit_: usize,
    pub malloced_memory_: usize,
    pub external_memory_: usize,
    pub peak_malloced_memory_: usize,
    pub does_zap_garbage_: bool,
    pub number_of_native_contexts_: usize,
    pub number_of_detached_contexts_: usize,
    pub total_global_handles_size_: usize,
    pub used_global_handles_size_: usize,
    pub total_allocated_bytes_: usize,
}

impl HeapStatistics {
    #[inline]
    pub unsafe fn total_heap_size(this: *mut Self) -> usize { (*this).total_heap_size_ }

    #[inline]
    pub unsafe fn total_heap_size_executable(this: *mut Self) -> usize { (*this).total_heap_size_executable_ }

    #[inline]
    pub unsafe fn total_physical_size(this: *mut Self) -> usize { (*this).total_physical_size_ }

    #[inline]
    pub unsafe fn total_available_size(this: *mut Self) -> usize { (*this).total_available_size_ }

    #[inline]
    pub unsafe fn used_heap_size(this: *mut Self) -> usize { (*this).used_heap_size_ }

    #[inline]
    pub unsafe fn heap_size_limit(this: *mut Self) -> usize { (*this).heap_size_limit_ }

    #[inline]
    pub unsafe fn malloced_memory(this: *mut Self) -> usize { (*this).malloced_memory_ }

    #[inline]
    pub unsafe fn external_memory(this: *mut Self) -> usize { (*this).external_memory_ }

    #[inline]
    pub unsafe fn peak_malloced_memory(this: *mut Self) -> usize { (*this).peak_malloced_memory_ }

    #[inline]
    pub unsafe fn number_of_native_contexts(this: *mut Self) -> usize { (*this).number_of_native_contexts_ }

    #[inline]
    pub unsafe fn number_of_detached_contexts(this: *mut Self) -> usize { (*this).number_of_detached_contexts_ }

    /// *
    /// Returns the total number of bytes allocated since the Isolate was created.
    /// This includes all heap objects allocated in any space (new, old, code,
    /// etc.).
    #[inline]
    pub unsafe fn total_allocated_bytes(this: *mut Self) -> usize { (*this).total_allocated_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSpaceStatistics {
    pub space_name_: *const i8,
    pub space_size_: usize,
    pub space_used_size_: usize,
    pub space_available_size_: usize,
    pub physical_space_size_: usize,
}

impl HeapSpaceStatistics {
    #[inline]
    pub unsafe fn space_name(this: *mut Self) -> *const i8 { (*this).space_name_ }

    #[inline]
    pub unsafe fn space_size(this: *mut Self) -> usize { (*this).space_size_ }

    #[inline]
    pub unsafe fn space_used_size(this: *mut Self) -> usize { (*this).space_used_size_ }

    #[inline]
    pub unsafe fn space_available_size(this: *mut Self) -> usize { (*this).space_available_size_ }

    #[inline]
    pub unsafe fn physical_space_size(this: *mut Self) -> usize { (*this).physical_space_size_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectStatistics {
    pub object_type_: *const i8,
    pub object_sub_type_: *const i8,
    pub object_count_: usize,
    pub object_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapCodeStatistics {
    pub code_and_metadata_size_: usize,
    pub bytecode_and_metadata_size_: usize,
    pub external_script_source_size_: usize,
    pub cpu_profiler_metadata_size_: usize,
}
