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
use crate::lib::string::basic_string;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_StackSlot};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

pub static g_page_allocator: rt::Global<*mut PageAllocator> = rt::Global::new(std::ptr::null_mut::<PageAllocator>());

pub unsafe fn CreateAllocatorIfNeeded(mut page_allocator: *mut PageAllocator) -> *mut PageAllocator {
    if page_allocator.is_null() {
        if CreateAllocatorIfNeeded_default_page_allocator_guard.begin() {
            LeakyObject::<crate::src::base::page_allocator::PageAllocator, 24>::base_ctor_233_39f90(
                CreateAllocatorIfNeeded_default_page_allocator.p(),
            );
            CreateAllocatorIfNeeded_default_page_allocator_guard.end();
        }
        page_allocator = LeakyObject::<crate::src::base::page_allocator::PageAllocator, 24>::base_get_79fc9(
            CreateAllocatorIfNeeded_default_page_allocator.p(),
        ) as *mut PageAllocator;
    }
    page_allocator
}

pub static CreateAllocatorIfNeeded_default_page_allocator: rt::Global<
    LeakyObject<crate::src::base::page_allocator::PageAllocator, 24>,
> = rt::Global::zeroed();

pub static CreateAllocatorIfNeeded_default_page_allocator_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn Fatal(reason: *const basic_string<i8>, loc: SourceLocation) {
    V8_Fatal(c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(reason)))
}

impl FatalOutOfMemoryHandler {
    pub unsafe fn call(this: *const Self, reason: *const basic_string<i8>, loc: SourceLocation) -> ! {
        if (*this).custom_handler_.is_some() {
            rt::known((*this).custom_handler_)(reason, rt::same_bytes(loc), (*this).heap_);
            rt::fatal!(V8_Fatal, c"Custom out of memory handler should not have returned");
        }
        V8_Fatal(c"Oilpan: Out of memory (%s)".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(reason)))
    }

    pub unsafe fn SetCustomHandler(
        this: *mut Self,
        callback: Option<unsafe fn(*const basic_string<i8>, usize, *mut HeapBase)>,
    ) {
        (*this).custom_handler_ = callback;
    }
}

/// Gets the global OOM handler that is not bound to any specific Heap instance.
pub unsafe fn GetGlobalOOMHandler() -> *mut FatalOutOfMemoryHandler { GetGlobalOOMHandler_oom_handler.p() }

pub static GetGlobalOOMHandler_oom_handler: rt::Global<FatalOutOfMemoryHandler> = rt::Global::zeroed();

/// Gets the gobal PageAllocator that is not bound to any specific Heap instance.
pub unsafe fn GetGlobalPageAllocator() -> *mut PageAllocator {
    rt::check!(!(*g_page_allocator.p()).is_null(), V8_Fatal, c"(g_page_allocator) != nullptr");
    *g_page_allocator.p()
}

impl Platform {
    /// *
    /// Returns an instance of a `TracingController`. This must be non-nullptr. The
    /// default implementation returns an empty `TracingController` that consumes
    /// trace data without effect.
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        if Platform_GetTracingController_tracing_controller_guard.begin() {
            LeakyObject::<TracingController, 8>::base_ctor_233_9b7d5(
                Platform_GetTracingController_tracing_controller.p(),
            );
            Platform_GetTracingController_tracing_controller_guard.end();
        }
        LeakyObject::<TracingController, 8>::base_get_79fc9(Platform_GetTracingController_tracing_controller.p())
    }
}

pub static Platform_GetTracingController_tracing_controller: rt::Global<LeakyObject<TracingController, 8>> =
    rt::Global::zeroed();

pub static Platform_GetTracingController_tracing_controller_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn IsInitialized() -> bool { !(*g_page_allocator.p()).is_null() }

pub unsafe fn InitializeProcess(page_allocator: *mut PageAllocator, desired_heap_size: usize) {
    let allocator = CreateAllocatorIfNeeded(page_allocator);
    rt::check!((*g_page_allocator.p()).is_null(), V8_Fatal, c"!internal::g_page_allocator");
    SynchronizationPointSupport::Initialize();
    GlobalGCInfoTable::Initialize(allocator);
    CagedHeap::InitializeIfNeeded(allocator, desired_heap_size);
    *g_page_allocator.p() = allocator;
}

pub unsafe fn ShutdownProcess() { *g_page_allocator.p() = std::ptr::null_mut::<PageAllocator>(); }

impl StackStartScope {
    pub unsafe fn ctor(this: *mut Self, stack_start: *mut rt::c_void) {
        (*this).previous_stack_start_ =
            Stack::SetCurrentThreadStackStart(Stack_StackSlot::new(stack_start)).to_void_ptr();
        rt::check!(!stack_start.is_null(), V8_Fatal, c"(stack_start) != nullptr");
        rt::check!(
            (*this).previous_stack_start_.is_null() || stack_start <= (*this).previous_stack_start_,
            V8_Fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        let stack_start =
            Stack::SetCurrentThreadStackStart(Stack_StackSlot::new((*this).previous_stack_start_)).to_void_ptr();
        rt::check!(!stack_start.is_null(), V8_Fatal, c"(stack_start) != nullptr");
        rt::check!(
            (*this).previous_stack_start_.is_null() || stack_start <= (*this).previous_stack_start_,
            V8_Fatal,
            c"previous_stack_start_ implies stack_start <= previous_stack_start_"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandler {
    pub heap_: *mut HeapBase,
    pub custom_handler_: Option<unsafe fn(*const basic_string<i8>, usize, *mut HeapBase)>,
}

impl FatalOutOfMemoryHandler {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap_: std::ptr::null_mut::<HeapBase>(), custom_handler_: None } }

    #[inline]
    pub unsafe fn new_HeapBase_ptr(heap: *mut HeapBase) -> Self { Self { heap_: heap, custom_handler_: None } }
}
