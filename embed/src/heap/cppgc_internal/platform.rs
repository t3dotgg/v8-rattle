// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/platform.cc, src/heap/cppgc-internal/platform.h
// What libv8.so has in another form than src/heap/cppgc_internal/platform.rs, or alone.

use super::*;

pub unsafe fn fatal_for_cxx(i0: usize, i1: usize) -> usize {
    fatal(Ptr::new(i0 as *mut string), rt::from_c_words::<SourceLocation, 1>([i1]));
    0
}

pub unsafe fn platform_get_tracing_controller_for_cxx(i0: usize) -> usize {
    let r = Platform::get_tracing_controller(rt::this(Ptr::new(i0 as *mut Platform)));
    r.raw() as usize
}

pub unsafe fn is_initialized_for_cxx() -> usize {
    let r = is_initialized();
    r as usize
}

pub unsafe fn initialize_process_for_cxx(i0: usize, i1: usize) -> usize {
    initialize_process(Ptr::new(i0 as *mut PageAllocator), i1 as usize);
    0
}

/// Process-global initialization of the garbage collector. Must be called before
/// creating a Heap.
///
/// Can be called multiple times when paired with `shutdown_process()`.
///
/// \param page_allocator The allocator used for maintaining meta data. Must stay
///  always alive and not change between multiple calls to initialize_process. If
///  no allocator is provided, a default internal version will be used.
/// \param desired_heap_size Desired amount of virtual address space to reserve
///  for the heap, in bytes. Actual size will be clamped to minimum and maximum
///  values based on compile-time settings and may be rounded up. If this
///  parameter is zero, a default value will be used.
pub unsafe fn initialize_process(page_allocator: Ptr<PageAllocator>, desired_heap_size: usize) {
    let allocator = create_allocator_if_needed(page_allocator);
    check!((*G_PAGE_ALLOCATOR.p()).is_null(), c"!internal::g_page_allocator");
    SynchronizationPointSupport::initialize();
    GlobalGCInfoTable::initialize(allocator);
    CagedHeap::initialize_if_needed(allocator, desired_heap_size);
    *G_PAGE_ALLOCATOR.p().m() = allocator;
}

pub unsafe fn shutdown_process_for_cxx() -> usize {
    shutdown_process();
    0
}

/// Must be called after destroying the last used heap. Some process-global
/// metadata may not be returned and reused upon a subsequent
/// `initialize_process()` call.
pub unsafe fn shutdown_process() { *G_PAGE_ALLOCATOR.p().m() = Ptr::null(); }

pub unsafe fn stack_start_scope_construct_for_cxx(i0: usize, i1: usize) -> usize {
    StackStartScope::construct(rt::this(Ptr::new(i0 as *mut StackStartScope)), Ptr::new(i1 as *mut rt::c_void));
    0
}

pub unsafe fn stack_start_scope_destroy_for_cxx(i0: usize) -> usize {
    StackStartScope::destroy(rt::this(Ptr::new(i0 as *mut StackStartScope)));
    0
}
