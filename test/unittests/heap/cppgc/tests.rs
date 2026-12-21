// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/tests.cc, test/unittests/heap/cppgc/tests.h

use std::ptr;
use crate::imports::strncmp;
use crate::include::v8_initialization;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{Heap, HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver, TracingController};
use crate::lib::memory::{allocator, default_delete, make_shared_with_arg, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::init::v8::V8;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, UnitTest,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelegatingTracingController {
    pub base: TracingController,
    pub tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
}

rt::derives!(DelegatingTracingController, base: TracingController);

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TracingController::new(), tracing_controller: make_unique(TracingController::new()) };
        this.vptr = Ptr::new(rt::table!(DELEGATING_TRACING_CONTROLLER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<DelegatingTracingControllerVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DELEGATING_TRACING_CONTROLLER_VTABLE));
        self.tracing_controller.destroy::<(), (), (), ()>();
        TracingController::destroy(self);
    }

    #[inline]
    pub unsafe fn get_category_group_enabled(&self, name: Ptr<i8>) -> Ptr<u8> {
        if DISABLED_BY_DEFAULT_TAG_GUARD.begin() {
            *DISABLED_BY_DEFAULT_TAG.start().m() =
                string::with_value(c"disabled-by-default-".p(), rt::zeroed!(allocator<i8>));
            DISABLED_BY_DEFAULT_TAG_GUARD.end();
        }
        if strncmp(name.raw(), DISABLED_BY_DEFAULT_TAG.p().c_str().raw(), DISABLED_BY_DEFAULT_TAG.p().length()) == 0 {
            return GET_CATEGORY_GROUP_ENABLED_NO.p();
        }
        GET_CATEGORY_GROUP_ENABLED_YES.p()
    }
}

pub static DISABLED_BY_DEFAULT_TAG: rt::Late<string> = rt::Late::zeroed();

pub static DISABLED_BY_DEFAULT_TAG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static GET_CATEGORY_GROUP_ENABLED_YES: rt::Global<u8> = rt::Global::new(1);

pub static GET_CATEGORY_GROUP_ENABLED_NO: rt::Global<u8> = rt::Global::new(0);

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        self.tracing_controller.dyn_add_trace_event(
            phase,
            category_enabled_flag,
            name,
            scope,
            id,
            bind_id,
            num_args,
            arg_names,
            arg_types,
            arg_values,
            arg_convertables,
            flags,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelegatingTracingControllerVtable {
    pub destroy: unsafe fn(*mut DelegatingTracingController),
    pub delete: unsafe fn(*mut DelegatingTracingController),
    pub get_category_group_enabled: unsafe fn(*mut DelegatingTracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe fn(
        *mut DelegatingTracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe fn(
        *mut DelegatingTracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe fn(*mut DelegatingTracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe fn(*mut DelegatingTracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe fn(*mut DelegatingTracingController, *mut TraceStateObserver),
}

pub static DELEGATING_TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<DelegatingTracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DelegatingTracingControllerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_category_group_enabled: |p0, p1| unsafe {
                (*p0).get_category_group_enabled(Ptr::new(p1)).raw() as *const u8
            },
            add_trace_event: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                (*p0).add_trace_event(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                )
            },
            add_trace_event_with_timestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                Ptr::new(p0 as *mut TracingController).add_trace_event_with_timestamp(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                    p13,
                )
            },
            update_trace_event_duration: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TracingController).update_trace_event_duration(Ptr::new(p1), Ptr::new(p2), p3)
            },
            add_trace_state_observer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TracingController).add_trace_state_observer(Ptr::new(p1))
            },
            remove_trace_state_observer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TracingController).remove_trace_state_observer(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform {
    pub base: Test,
}

rt::derives!(TestWithPlatform, base: Test);

impl TestWithPlatform {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PLATFORM_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn get_platform(&self) -> Ptr<TestPlatform> { (*TEST_WITH_PLATFORM_PLATFORM.p()).deref() }

    #[inline]
    pub unsafe fn get_platform_handle(&self) -> shared_ptr<TestPlatform> {
        shared_ptr::new_copy(*TEST_WITH_PLATFORM_PLATFORM.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformVtable {
    pub destroy: unsafe fn(*mut TestWithPlatform),
    pub delete: unsafe fn(*mut TestWithPlatform),
    pub set_up: unsafe fn(*mut TestWithPlatform),
    pub tear_down: unsafe fn(*mut TestWithPlatform),
    pub test_body: unsafe fn(*mut TestWithPlatform),
    pub setup: unsafe fn(*mut TestWithPlatform) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestWithPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeap {
    pub base: TestWithPlatform,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
    pub allocation_handle: Ptr<AllocationHandle>,
}

rt::derives!(TestWithHeap, base: TestWithPlatform);

impl TestWithHeap {
    #[inline]
    pub unsafe fn precise_gc(&self) {
        self.heap.force_garbage_collection_slow(
            UnitTest::get_instance().current_test_info().name(),
            c"Testing".p(),
            EmbedderStackState::NoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn conservative_gc(&self) {
        self.heap.force_garbage_collection_slow(
            UnitTest::get_instance().current_test_info().name(),
            c"Testing".p(),
            EmbedderStackState::MayContainHeapPointers,
        );
    }

    /// GC that also discards unused memory and thus changes the resident size
    /// size of the heap and corresponding pages.
    #[inline]
    pub unsafe fn conservative_memory_discarding_gc(&self) {
        heap::Heap::from_mut(self.get_heap()).collect_garbage(GCConfig {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::ReleaseMemory,
            is_forced_gc: IsForcedGC::NotForced,
        });
    }

    #[inline]
    pub unsafe fn get_heap(&self) -> Ptr<Heap> { self.heap.get() }

    #[inline]
    pub unsafe fn get_allocation_handle(&self) -> Ptr<AllocationHandle> { self.allocation_handle }

    #[inline]
    pub unsafe fn get_heap_handle(&self) -> Ptr<HeapHandle> { self.get_heap().get_heap_handle() }

    #[inline]
    pub unsafe fn get_marker_ref(&self) -> Ptr<unique_ptr<MarkerBase, default_delete<MarkerBase>>> {
        heap::Heap::from_mut(self.get_heap()).get_marker_ref_for_testing()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapVtable {
    pub destroy: unsafe fn(*mut TestWithHeap),
    pub delete: unsafe fn(*mut TestWithHeap),
    pub set_up: unsafe fn(*mut TestWithHeap),
    pub tear_down: unsafe fn(*mut TestWithHeap),
    pub test_body: unsafe fn(*mut TestWithHeap),
    pub setup: unsafe fn(*mut TestWithHeap) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_HEAP_VTABLE: rt::Const<(rt::VTable<TestWithHeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithHeapVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Restrictive test fixture that supports allocation but will make sure no
/// garbage collection is triggered. This is useful for writing idiomatic
/// tests where object are allocated on the managed heap while still avoiding
/// far reaching test consequences of full garbage collection calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSupportingAllocationOnly {
    pub base: TestWithHeap,
    pub no_gc_scope: NoGarbageCollectionScope,
}

rt::derives!(TestSupportingAllocationOnly, base: TestWithHeap);

impl TestSupportingAllocationOnly {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_SUPPORTING_ALLOCATION_ONLY_VTABLE));
        self.no_gc_scope.destroy();
        TestWithHeap::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSupportingAllocationOnlyVtable {
    pub destroy: unsafe fn(*mut TestSupportingAllocationOnly),
    pub delete: unsafe fn(*mut TestSupportingAllocationOnly),
    pub set_up: unsafe fn(*mut TestSupportingAllocationOnly),
    pub tear_down: unsafe fn(*mut TestSupportingAllocationOnly),
    pub test_body: unsafe fn(*mut TestSupportingAllocationOnly),
    pub setup: unsafe fn(*mut TestSupportingAllocationOnly) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_SUPPORTING_ALLOCATION_ONLY_VTABLE: rt::Const<(rt::VTable<TestSupportingAllocationOnlyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestSupportingAllocationOnlyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub static TEST_WITH_PLATFORM_PLATFORM: rt::Global<shared_ptr<TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_test_with_platform_platform() {
    rt::at_exit!(TEST_WITH_PLATFORM_PLATFORM.p());
}

impl TestWithPlatform {
    pub unsafe fn set_up_test_suite() {
        TEST_WITH_PLATFORM_PLATFORM.p().assign_move(Ptr::to(
            &mut rt::scoped(make_shared_with_arg::<
                TestPlatform,
                _,
                Ptr<unique_ptr<DelegatingTracingController, default_delete<DelegatingTracingController>>>,
            >(Ptr::to(
                &mut rt::scoped(make_unique::<
                    _,
                    unique_ptr<DelegatingTracingController, default_delete<DelegatingTracingController>>,
                >(DelegatingTracingController::new()))
                .0,
            )))
            .0,
        ));
        // For non-standalone builds, we need to initialize V8's platform so that it
        // can be looked-up by trace-event.h.
        V8::initialize_platform_for_testing(TEST_WITH_PLATFORM_PLATFORM.p().get_v8_platform());
        v8_initialization::V8::initialize();
    }

    pub unsafe fn tear_down_test_suite() {
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        TEST_WITH_PLATFORM_PLATFORM.p().reset();
    }
}

impl TestWithHeap {
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_VTABLE));
        self.m().heap = {
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        };
        self.m().allocation_handle = self.heap.get_allocation_handle();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_HEAP_VTABLE));
        self.heap.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    pub unsafe fn reset_linear_allocation_buffers(&self) {
        heap::Heap::from_mut(self.get_heap()).object_allocator().reset_linear_allocation_buffers();
    }
}

impl TestSupportingAllocationOnly {
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_SUPPORTING_ALLOCATION_ONLY_VTABLE));
        self.no_gc_scope.construct(self.get_heap().get_heap_handle());
    }
}
