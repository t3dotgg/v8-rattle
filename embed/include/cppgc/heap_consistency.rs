// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-consistency.h
// What libv8.so has in another form than include/cppgc/heap_consistency.rs, or alone.

use super::*;

impl HeapConsistency {
    /// Conservative Dijkstra-style write barrier that processes a range of
    /// elements if they have not yet been processed.
    ///
    /// \param params The parameters retrieved from `get_write_barrier_type()`.
    /// \param first_element Pointer to the first element that should be processed.
    ///  The slot itself must reside in an object that has been allocated using
    ///  `MakeGarbageCollected()`.
    /// \param element_size Size of the element in bytes.
    /// \param number_of_elements Number of elements that should be processed,
    ///  starting with `first_element`.
    /// \param trace_callback The trace callback that should be invoked for each
    ///  element if necessary.
    #[inline(always)]
    pub unsafe fn dijkstra_write_barrier_range(
        params: *const WriteBarrierParams,
        first_element: *const rt::c_void,
        element_size: usize,
        number_of_elements: usize,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    ) {
        WriteBarrier::dijkstra_marking_barrier_range(
            params,
            first_element,
            element_size,
            number_of_elements,
            trace_callback,
        );
    }
}
