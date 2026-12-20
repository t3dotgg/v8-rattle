// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-consistency.cc
// What libv8.so has in another form than src/heap/cppgc_internal/heap_consistency.rs, or alone.

use super::*;

pub unsafe fn disallow_garbage_collection_scope_is_garbage_collection_allowed_for_cxx(i0: usize) -> usize {
    let r = DisallowGarbageCollectionScope::is_garbage_collection_allowed(i0 as *mut HeapHandle);
    r as usize
}

pub unsafe fn disallow_garbage_collection_scope_enter_for_cxx(i0: usize) -> usize {
    DisallowGarbageCollectionScope::enter(i0 as *mut HeapHandle);
    0
}

pub unsafe fn disallow_garbage_collection_scope_leave_for_cxx(i0: usize) -> usize {
    DisallowGarbageCollectionScope::leave(i0 as *mut HeapHandle);
    0
}

pub unsafe fn disallow_garbage_collection_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    DisallowGarbageCollectionScope::construct(i0 as *mut DisallowGarbageCollectionScope, i1 as *mut HeapHandle);
    0
}

pub unsafe fn disallow_garbage_collection_scope_destroy_for_cxx(i0: usize) -> usize {
    DisallowGarbageCollectionScope::destroy(i0 as *mut DisallowGarbageCollectionScope);
    0
}

pub unsafe fn no_garbage_collection_scope_enter_for_cxx(i0: usize) -> usize {
    NoGarbageCollectionScope::enter(i0 as *mut HeapHandle);
    0
}

pub unsafe fn no_garbage_collection_scope_leave_for_cxx(i0: usize) -> usize {
    NoGarbageCollectionScope::leave(i0 as *mut HeapHandle);
    0
}

pub unsafe fn no_garbage_collection_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    NoGarbageCollectionScope::construct(i0 as *mut NoGarbageCollectionScope, i1 as *mut HeapHandle);
    0
}

pub unsafe fn no_garbage_collection_scope_destroy_for_cxx(i0: usize) -> usize {
    NoGarbageCollectionScope::destroy(i0 as *mut NoGarbageCollectionScope);
    0
}
