// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/platform.cc, src/heap/cppgc-internal/platform.h

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{PageAllocator, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::string::string;
use crate::src::base::{logging, page_allocator};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::base::platform::platform::{Stack, StackSlot};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandler {
    pub heap: *mut HeapBase,
    pub custom_handler: Option<unsafe fn(*const string, usize, *mut HeapBase)>,
}

impl FatalOutOfMemoryHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap: std::ptr::null_mut::<HeapBase>(), custom_handler: None } }

    #[inline]
    pub unsafe fn with_heap(heap: *mut HeapBase) -> Self { Self { heap, custom_handler: None } }
}

pub static G_PAGE_ALLOCATOR: rt::Global<*mut PageAllocator> = rt::Global::new(std::ptr::null_mut::<PageAllocator>());

pub unsafe fn create_allocator_if_needed(mut page_allocator: *mut PageAllocator) -> *mut PageAllocator {
    if page_allocator.is_null() {
        if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
            LeakyObject::<page_allocator::PageAllocator>::construct_2(DEFAULT_PAGE_ALLOCATOR.p());
            DEFAULT_PAGE_ALLOCATOR_GUARD.end();
        }
        page_allocator =
            LeakyObject::<page_allocator::PageAllocator>::get(DEFAULT_PAGE_ALLOCATOR.p()) as *mut PageAllocator;
    }
    page_allocator
}

pub static DEFAULT_PAGE_ALLOCATOR: rt::Global<LeakyObject<page_allocator::PageAllocator>> = rt::Global::zeroed();

pub static DEFAULT_PAGE_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn fatal(reason: *const string, loc: SourceLocation) {
    v8_fatal(c"%s".as_ptr(), rt::va!(string::c_str(reason)))
}

impl FatalOutOfMemoryHandler {
    pub unsafe fn call(this: *const Self, reason: *const string, loc: SourceLocation) -> ! {
        if (*this).custom_handler.is_some() {
            rt::known((*this).custom_handler)(reason, rt::same_bytes(loc), (*this).heap);
            logging::fatal!(c"Custom out of memory handler should not have returned");
        }
        v8_fatal(c"Oilpan: Out of memory (%s)".as_ptr(), rt::va!(string::c_str(reason)))
    }

    pub unsafe fn set_custom_handler(
        this: *mut Self,
        callback: Option<unsafe fn(*const string, usize, *mut HeapBase)>,
    ) {
        (*this).custom_handler = callback;
    }
}

/// Gets the global OOM handler that is not bound to any specific Heap instance.
pub unsafe fn get_global_oom_handler() -> *mut FatalOutOfMemoryHandler { OOM_HANDLER.p() }

pub static OOM_HANDLER: rt::Global<FatalOutOfMemoryHandler> = rt::Global::zeroed();

/// Gets the gobal PageAllocator that is not bound to any specific Heap instance.
pub unsafe fn get_global_page_allocator() -> *mut PageAllocator {
    check_not_null!(*G_PAGE_ALLOCATOR.p(), c"(g_page_allocator) != nullptr");
    *G_PAGE_ALLOCATOR.p()
}

impl Platform {
    /// Returns an instance of a `TracingController`. This must be non-nullptr. The
    /// default implementation returns an empty `TracingController` that consumes
    /// trace data without effect.
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        if TRACING_CONTROLLER_GUARD.begin() {
            LeakyObject::<TracingController>::construct_3(TRACING_CONTROLLER.p());
            TRACING_CONTROLLER_GUARD.end();
        }
        LeakyObject::<TracingController>::get(TRACING_CONTROLLER.p())
    }
}

pub static TRACING_CONTROLLER: rt::Global<LeakyObject<TracingController>> = rt::Global::zeroed();

pub static TRACING_CONTROLLER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn is_initialized() -> bool { !(*G_PAGE_ALLOCATOR.p()).is_null() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn initialize_process(page_allocator: *mut PageAllocator, desired_heap_size: usize) {
    let allocator = create_allocator_if_needed(page_allocator);
    check!((*G_PAGE_ALLOCATOR.p()).is_null(), c"!internal::g_page_allocator");
    SynchronizationPointSupport::initialize();
    GlobalGCInfoTable::initialize(allocator);
    CagedHeap::initialize_if_needed(allocator, desired_heap_size);
    *G_PAGE_ALLOCATOR.p() = allocator;
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn shutdown_process() { *G_PAGE_ALLOCATOR.p() = std::ptr::null_mut::<PageAllocator>(); }

impl StackStartScope {
    pub unsafe fn construct(this: *mut Self, stack_start: *mut rt::c_void) {
        (*this).previous_stack_start = Stack::set_current_thread_stack_start(StackSlot::new(stack_start)).to_void_ptr();
        check_not_null!(stack_start, c"(stack_start) != nullptr");
        rt::check!(
            (*this).previous_stack_start.is_null() || stack_start <= (*this).previous_stack_start,
            v8_fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        let stack_start =
            Stack::set_current_thread_stack_start(StackSlot::new((*this).previous_stack_start)).to_void_ptr();
        check_not_null!(stack_start, c"(stack_start) != nullptr");
        rt::check!(
            (*this).previous_stack_start.is_null() || stack_start <= (*this).previous_stack_start,
            v8_fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }
}

rt::forward!(StackStartScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
