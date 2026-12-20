// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/write-barrier.cc, src/heap/cppgc-internal/write-barrier.h
// What libv8.so has in another form than src/heap/cppgc_internal/write_barrier.rs, or alone.

use super::*;

pub unsafe fn write_barrier_dijkstra_marking_barrier_slow_with_sentinel_check_for_cxx(i0: usize) -> usize {
    WriteBarrier::dijkstra_marking_barrier_slow_with_sentinel_check(i0 as *const rt::c_void);
    0
}

pub unsafe fn write_barrier_dijkstra_marking_barrier_slow_for_cxx(i0: usize) -> usize {
    WriteBarrier::dijkstra_marking_barrier_slow(i0 as *const rt::c_void);
    0
}

impl WriteBarrier {
    #[inline(never)]
    pub unsafe fn dijkstra_marking_barrier_range_slow(
        heap_handle: *mut HeapHandle,
        first_element: *const rt::c_void,
        element_size: usize,
        mut number_of_elements: usize,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    ) {
        let heap_base = HeapBase::from_mut(heap_handle);
        // get_write_barrier_type() checks marking state.
        // No write barriers should be executed from atomic pause marking.
        rt::object!(
            disallow_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*heap_base).base_heap_handle)
        );
        let mut array = first_element as *const i8;
        while {
            let v = number_of_elements;
            number_of_elements = v.wrapping_sub(1);
            v
        } > 0
        {
            rt::known(trace_callback)(MarkerBase::visitor(HeapBase::marker(heap_base)), array as *const rt::c_void);
            array = array.add(element_size);
        }
    }
}

pub unsafe fn write_barrier_dijkstra_marking_barrier_range_slow_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    WriteBarrier::dijkstra_marking_barrier_range_slow(
        i0 as *mut HeapHandle,
        i1 as *const rt::c_void,
        i2 as usize,
        i3 as usize,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i4),
    );
    0
}

pub unsafe fn write_barrier_steele_marking_barrier_slow_with_sentinel_check_for_cxx(i0: usize) -> usize {
    WriteBarrier::steele_marking_barrier_slow_with_sentinel_check(i0 as *const rt::c_void);
    0
}

pub unsafe fn write_barrier_steele_marking_barrier_slow_for_cxx(i0: usize) -> usize {
    WriteBarrier::steele_marking_barrier_slow(i0 as *const rt::c_void);
    0
}

pub unsafe fn write_barrier_generational_barrier_slow_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    WriteBarrier::generational_barrier_slow(
        i0 as *const CagedHeapLocalData,
        i1 as *const AgeTable,
        i2 as *const rt::c_void,
        i3 as usize,
        i4 as *mut HeapHandle,
    );
    0
}

pub unsafe fn write_barrier_generational_barrier_for_uncompressed_slot_slow_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    WriteBarrier::generational_barrier_for_uncompressed_slot_slow(
        i0 as *const CagedHeapLocalData,
        i1 as *const AgeTable,
        i2 as *const rt::c_void,
        i3 as usize,
        i4 as *mut HeapHandle,
    );
    0
}

pub unsafe fn write_barrier_generational_barrier_for_source_object_slow_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    WriteBarrier::generational_barrier_for_source_object_slow(
        i0 as *const CagedHeapLocalData,
        i1 as *const rt::c_void,
        i2 as *mut HeapHandle,
    );
    0
}

pub unsafe fn write_barrier_combined_write_barrier_slow_for_cxx_compressed(i0: usize) -> usize {
    WriteBarrier::combined_write_barrier_slow_compressed(i0 as *const rt::c_void);
    0
}

pub unsafe fn write_barrier_combined_write_barrier_slow_for_cxx_uncompressed(i0: usize) -> usize {
    WriteBarrier::combined_write_barrier_slow_uncompressed(i0 as *const rt::c_void);
    0
}
