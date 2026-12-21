// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/platform.cc, src/heap/cppgc-internal/platform.h

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::platform::Platform;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandler {
    pub heap: Ptr<HeapBase>,
    pub custom_handler: Option<unsafe fn(*const string, usize, *mut HeapBase)>,
}

impl FatalOutOfMemoryHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap: Ptr::null(), custom_handler: None } }

    #[inline]
    pub unsafe fn with_heap(heap: Ptr<HeapBase>) -> Self { Self { heap, custom_handler: None } }
}

pub static G_PAGE_ALLOCATOR: rt::Global<Ptr<PageAllocator>> = rt::Global::new(Ptr::null());

pub unsafe fn create_allocator_if_needed(mut page_allocator: Ptr<PageAllocator>) -> Ptr<PageAllocator> {
    if page_allocator.is_null() {
        if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
            DEFAULT_PAGE_ALLOCATOR.p().construct_page_allocator();
            DEFAULT_PAGE_ALLOCATOR_GUARD.end();
        }
        page_allocator = DEFAULT_PAGE_ALLOCATOR.p().get().cast();
    }
    page_allocator
}

pub static DEFAULT_PAGE_ALLOCATOR: rt::Global<LeakyObject<page_allocator::PageAllocator>> = rt::Global::zeroed();

pub static DEFAULT_PAGE_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn fatal(reason: Ptr<string>, loc: SourceLocation) { v8_fatal(c"%s".p(), rt::va!(reason.c_str())) }

impl FatalOutOfMemoryHandler {
    pub unsafe fn call(&self, reason: Ptr<string>, loc: SourceLocation) -> ! {
        if self.custom_handler.is_some() {
            rt::known(self.custom_handler)(reason.raw(), rt::same_bytes(loc), self.heap.raw());
            logging::fatal!(c"Custom out of memory handler should not have returned");
        }
        v8_fatal(c"Oilpan: Out of memory (%s)".p(), rt::va!(reason.c_str()))
    }

    pub unsafe fn set_custom_handler(&self, callback: Option<unsafe fn(*const string, usize, *mut HeapBase)>) {
        self.m().custom_handler = callback;
    }
}

/// Gets the global OOM handler that is not bound to any specific Heap instance.
pub unsafe fn get_global_oom_handler() -> Ptr<FatalOutOfMemoryHandler> { OOM_HANDLER.p() }

pub static OOM_HANDLER: rt::Global<FatalOutOfMemoryHandler> = rt::Global::zeroed();

/// Gets the gobal PageAllocator that is not bound to any specific Heap instance.
pub unsafe fn get_global_page_allocator() -> Ptr<PageAllocator> {
    check_not_null!(*G_PAGE_ALLOCATOR.p(), c"(g_page_allocator) != nullptr");
    *G_PAGE_ALLOCATOR.p()
}

impl Platform {
    /// Returns an instance of a `TracingController`. This must be non-nullptr. The
    /// default implementation returns an empty `TracingController` that consumes
    /// trace data without effect.
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        if TRACING_CONTROLLER_GUARD.begin() {
            TRACING_CONTROLLER.p().construct();
            TRACING_CONTROLLER_GUARD.end();
        }
        TRACING_CONTROLLER.p().get()
    }
}

pub static TRACING_CONTROLLER: rt::Global<LeakyObject<TracingController>> = rt::Global::zeroed();

pub static TRACING_CONTROLLER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn is_initialized() -> bool { !(*G_PAGE_ALLOCATOR.p()).is_null() }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn initialize_process(page_allocator: Ptr<PageAllocator>, desired_heap_size: usize) {
    let allocator = create_allocator_if_needed(page_allocator);
    check!((*G_PAGE_ALLOCATOR.p()).is_null(), c"!internal::g_page_allocator");
    SynchronizationPointSupport::initialize();
    GlobalGCInfoTable::initialize(allocator);
    CagedHeap::initialize_if_needed(allocator, desired_heap_size);
    *G_PAGE_ALLOCATOR.p().m() = allocator;
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn shutdown_process() { *G_PAGE_ALLOCATOR.p().m() = Ptr::null(); }

impl StackStartScope {
    pub unsafe fn construct(&self, stack_start: Ptr<rt::c_void>) {
        self.m().previous_stack_start =
            Stack::set_current_thread_stack_start(StackSlot::new(stack_start)).to_void_ptr();
        check_not_null!(stack_start, c"(stack_start) != nullptr");
        rt::check!(
            self.previous_stack_start.is_null() || stack_start <= self.previous_stack_start,
            v8_fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }

    pub unsafe fn destroy(&self) {
        let stack_start =
            Stack::set_current_thread_stack_start(StackSlot::new(self.previous_stack_start)).to_void_ptr();
        check_not_null!(stack_start, c"(stack_start) != nullptr");
        rt::check!(
            self.previous_stack_start.is_null() || stack_start <= self.previous_stack_start,
            v8_fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
