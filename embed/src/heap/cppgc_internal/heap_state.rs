// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-state.cc
// What libv8.so has in another form than src/heap/cppgc_internal/heap_state.rs, or alone.

use super::*;

pub unsafe fn heap_state_is_marking_for_cxx(i0: usize) -> usize {
    let r = HeapState::is_marking(Ptr::new(i0 as *mut HeapHandle));
    r as usize
}

pub unsafe fn heap_state_is_sweeping_for_cxx(i0: usize) -> usize {
    let r = HeapState::is_sweeping(Ptr::new(i0 as *mut HeapHandle));
    r as usize
}

pub unsafe fn heap_state_is_sweeping_on_owning_thread_for_cxx(i0: usize) -> usize {
    let r = HeapState::is_sweeping_on_owning_thread(Ptr::new(i0 as *mut HeapHandle));
    r as usize
}

pub unsafe fn heap_state_is_in_atomic_pause_for_cxx(i0: usize) -> usize {
    let r = HeapState::is_in_atomic_pause(Ptr::new(i0 as *mut HeapHandle));
    r as usize
}

pub unsafe fn heap_state_previous_gc_was_conservative_for_cxx(i0: usize) -> usize {
    let r = HeapState::previous_gc_was_conservative(Ptr::new(i0 as *mut HeapHandle));
    r as usize
}
