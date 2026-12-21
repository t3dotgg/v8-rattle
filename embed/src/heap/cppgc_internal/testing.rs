// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/testing.cc
// What libv8.so has in another form than src/heap/cppgc_internal/testing.rs, or alone.

use super::*;

pub unsafe fn override_embedder_stack_state_scope_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    OverrideEmbedderStackStateScope::construct(
        rt::this(Ptr::new(i0 as *mut OverrideEmbedderStackStateScope)),
        Ptr::new(i1 as *mut HeapHandle),
        EmbedderStackState::from_raw(i2 as i32),
    );
    0
}

pub unsafe fn override_embedder_stack_state_scope_destroy_for_cxx(i0: usize) -> usize {
    OverrideEmbedderStackStateScope::destroy(rt::this(Ptr::new(i0 as *mut OverrideEmbedderStackStateScope)));
    0
}

pub unsafe fn standalone_testing_heap_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StandaloneTestingHeap::construct(
        rt::this(Ptr::new(i0 as *mut StandaloneTestingHeap)),
        Ptr::new(i1 as *mut HeapHandle),
    );
    0
}

pub unsafe fn standalone_testing_heap_start_garbage_collection_for_cxx(i0: usize) -> usize {
    StandaloneTestingHeap::start_garbage_collection(rt::this(Ptr::new(i0 as *mut StandaloneTestingHeap)));
    0
}

pub unsafe fn standalone_testing_heap_perform_marking_step_for_cxx(i0: usize, i1: usize) -> usize {
    let r = StandaloneTestingHeap::perform_marking_step(
        rt::this(Ptr::new(i0 as *mut StandaloneTestingHeap)),
        EmbedderStackState::from_raw(i1 as i32),
    );
    r as usize
}

pub unsafe fn standalone_testing_heap_finalize_garbage_collection_for_cxx(i0: usize, i1: usize) -> usize {
    StandaloneTestingHeap::finalize_garbage_collection(
        rt::this(Ptr::new(i0 as *mut StandaloneTestingHeap)),
        EmbedderStackState::from_raw(i1 as i32),
    );
    0
}

pub unsafe fn standalone_testing_heap_toggle_main_thread_marking_for_cxx(i0: usize, i1: usize) -> usize {
    StandaloneTestingHeap::toggle_main_thread_marking(
        rt::this(Ptr::new(i0 as *mut StandaloneTestingHeap)),
        i1 as u8 != 0,
    );
    0
}

pub unsafe fn standalone_testing_heap_force_compaction_for_next_garbage_collection_for_cxx(i0: usize) -> usize {
    StandaloneTestingHeap::force_compaction_for_next_garbage_collection(rt::this(Ptr::new(
        i0 as *mut StandaloneTestingHeap,
    )));
    0
}

pub unsafe fn is_heap_object_old_for_cxx(i0: usize) -> usize {
    let r = is_heap_object_old(Ptr::new(i0 as *mut rt::c_void));
    r as usize
}
