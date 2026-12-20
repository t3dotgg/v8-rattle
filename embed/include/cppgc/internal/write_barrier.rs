// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/write-barrier.h
// What libv8.so has in another form than include/cppgc/internal/write_barrier.rs, or alone.

use super::*;

impl WriteBarrier {
    #[inline(always)]
    pub unsafe fn dijkstra_marking_barrier_range(
        params: *const WriteBarrierParams,
        first_element: *const rt::c_void,
        element_size: usize,
        number_of_elements: usize,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    ) {
        Self::dijkstra_marking_barrier_range_slow(
            (*params).heap,
            first_element,
            element_size,
            number_of_elements,
            trace_callback,
        );
    }
}
