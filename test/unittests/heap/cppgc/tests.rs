// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/tests.cc, test/unittests/heap/cppgc/tests.h

use crate::imports::strncmp;
use crate::include::v8_initialization;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver, TracingController};
use crate::lib::memory::{Delete, allocator, default_delete, make_shared, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::init::v8::V8;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelegatingTracingController {
    pub base: TracingController,
    pub tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
}

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TracingController::new(),
            tracing_controller: make_unique::<
                TracingController,
                unique_ptr<TracingController, default_delete<TracingController>>,
            >(TracingController::new()),
        };
        this.base.vptr = rt::table!(DELEGATING_TRACING_CONTROLLER_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const DelegatingTracingControllerVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DELEGATING_TRACING_CONTROLLER_VTABLE);
        unique_ptr::<TracingController, default_delete<TracingController>>::destroy::<(), (), ()>(
            &raw mut (*this).tracing_controller,
        );
        TracingController::destroy(this as *mut TracingController);
    }
}

rt::forward!(DelegatingTracingController as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn get_category_group_enabled(this: *mut Self, name: *const i8) -> *const u8 {
        if DISABLED_BY_DEFAULT_TAG_GUARD.begin() {
            *DISABLED_BY_DEFAULT_TAG.start() =
                string::with_s(c"disabled-by-default-".as_ptr(), rt::zeroed!(allocator<i8>));
            DISABLED_BY_DEFAULT_TAG_GUARD.end();
        }
        if strncmp(name, string::c_str(DISABLED_BY_DEFAULT_TAG.p()), string::length(DISABLED_BY_DEFAULT_TAG.p())) == 0 {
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
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
    ) -> usize {
        TracingController::dyn_add_trace_event(
            (*this).tracing_controller.arrow(),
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
        *mut *const i8,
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
        *mut *const i8,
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
        type_info: std::ptr::null(),
        slots: DelegatingTracingControllerVtable {
            destroy: DelegatingTracingController::destroy,
            delete: |p0| unsafe {
                DelegatingTracingController::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_category_group_enabled: DelegatingTracingController::get_category_group_enabled,
            add_trace_event: DelegatingTracingController::add_trace_event,
            add_trace_event_with_timestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                TracingController::add_trace_event_with_timestamp(
                    p0 as *mut TracingController,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                    p7,
                    p8,
                    p9,
                    p10,
                    p11,
                    p12,
                    p13,
                )
            },
            update_trace_event_duration: |p0, p1, p2, p3| unsafe {
                TracingController::update_trace_event_duration(p0 as *mut TracingController, p1, p2, p3)
            },
            add_trace_state_observer: |p0, p1| unsafe {
                TracingController::add_trace_state_observer(p0 as *mut TracingController, p1)
            },
            remove_trace_state_observer: |p0, p1| unsafe {
                TracingController::remove_trace_state_observer(p0 as *mut TracingController, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform {
    pub base: Test,
}

impl TestWithPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(TEST_WITH_PLATFORM_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn get_platform(this: *const Self) -> *mut TestPlatform { (*TEST_WITH_PLATFORM_PLATFORM.p()).deref() }

    #[inline]
    pub unsafe fn get_platform_handle(this: *const Self) -> shared_ptr<TestPlatform> {
        <shared_ptr<TestPlatform>>::new_copy(*TEST_WITH_PLATFORM_PLATFORM.p())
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
    type_info: std::ptr::null(),
    slots: TestWithPlatformVtable {
        destroy: TestWithPlatform::destroy,
        delete: |p0| unsafe {
            TestWithPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeap {
    pub base: TestWithPlatform,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
    pub allocation_handle: *mut AllocationHandle,
}

impl TestWithHeap {
    #[inline]
    pub unsafe fn precise_gc(this: *mut Self) {
        Heap::force_garbage_collection_slow(
            (*this).heap.arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::get_instance())),
            c"Testing".as_ptr(),
            EmbedderStackState::NoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn conservative_gc(this: *mut Self) {
        Heap::force_garbage_collection_slow(
            (*this).heap.arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::get_instance())),
            c"Testing".as_ptr(),
            EmbedderStackState::MayContainHeapPointers,
        );
    }

    /// GC that also discards unused memory and thus changes the resident size
    /// size of the heap and corresponding pages.
    #[inline]
    pub unsafe fn conservative_memory_discarding_gc(this: *mut Self) {
        heap::Heap::collect_garbage(
            heap::Heap::from_mut(Self::get_heap(this)),
            GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::Atomic,
                free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                is_forced_gc: IsForcedGC::NotForced,
            },
        );
    }

    #[inline]
    pub unsafe fn get_heap(this: *const Self) -> *mut Heap { (*this).heap.get() }

    #[inline]
    pub unsafe fn get_allocation_handle(this: *const Self) -> *mut AllocationHandle { (*this).allocation_handle }

    #[inline]
    pub unsafe fn get_heap_handle(this: *const Self) -> *mut HeapHandle { Heap::get_heap_handle(Self::get_heap(this)) }

    #[inline]
    pub unsafe fn get_marker_ref(this: *mut Self) -> *mut unique_ptr<MarkerBase, default_delete<MarkerBase>> {
        HeapBase::get_marker_ref_for_testing(heap::Heap::from_mut(Self::get_heap(this)) as *mut HeapBase)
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
    type_info: std::ptr::null(),
    slots: TestWithHeapVtable {
        destroy: TestWithHeap::destroy,
        delete: |p0| unsafe {
            TestWithHeap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl TestSupportingAllocationOnly {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(TEST_SUPPORTING_ALLOCATION_ONLY_VTABLE);
        NoGarbageCollectionScope::destroy(&raw mut (*this).no_gc_scope);
        TestWithHeap::destroy(this as *mut TestWithHeap);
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
        type_info: std::ptr::null(),
        slots: TestSupportingAllocationOnlyVtable {
            destroy: TestSupportingAllocationOnly::destroy,
            delete: |p0| unsafe {
                TestSupportingAllocationOnly::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static TEST_WITH_PLATFORM_PLATFORM: rt::Global<shared_ptr<TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_test_with_platform_platform() {
    rt::at_exit!(TEST_WITH_PLATFORM_PLATFORM.p());
}

impl TestWithPlatform {
    pub unsafe fn set_up_test_suite() {
        <shared_ptr<TestPlatform>>::assign_move(
            TEST_WITH_PLATFORM_PLATFORM.p(),
            &mut rt::scoped(make_shared::<
                *mut unique_ptr<DelegatingTracingController, default_delete<DelegatingTracingController>>,
                TestPlatform,
                unique_ptr<DelegatingTracingController, default_delete<DelegatingTracingController>>,
            >(
                &mut rt::scoped(make_unique::<
                    DelegatingTracingController,
                    unique_ptr<DelegatingTracingController, default_delete<DelegatingTracingController>>,
                >(DelegatingTracingController::new()))
                .0,
            ))
            .0,
        );
        // For non-standalone builds, we need to initialize V8's platform so that it
        // can be looked-up by trace-event.h.
        V8::initialize_platform_for_testing(DefaultPlatform::get_v8_platform(
            (*TEST_WITH_PLATFORM_PLATFORM.p()).arrow() as *const DefaultPlatform,
        ));
        v8_initialization::V8::initialize();
    }

    pub unsafe fn tear_down_test_suite() {
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        <shared_ptr<TestPlatform>>::reset(TEST_WITH_PLATFORM_PLATFORM.p());
    }
}

impl TestWithHeap {
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(TEST_WITH_HEAP_VTABLE);
        (*this).heap = {
            rt::temp!(t, HeapOptions);
            Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_copy_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                {
                    HeapOptions::default(t.p());
                    t.live()
                },
            )
        };
        (*this).allocation_handle = Heap::get_allocation_handle((*this).heap.arrow());
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(TEST_WITH_HEAP_VTABLE);
        unique_ptr::<Heap, default_delete<Heap>>::destroy::<(), (), ()>(&raw mut (*this).heap);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    pub unsafe fn reset_linear_allocation_buffers(this: *mut Self) {
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(heap::Heap::from_mut(
            Self::get_heap(this),
        ) as *mut HeapBase));
    }
}

impl TestSupportingAllocationOnly {
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(TEST_SUPPORTING_ALLOCATION_ONLY_VTABLE);
        NoGarbageCollectionScope::construct(
            &raw mut (*this).no_gc_scope,
            Heap::get_heap_handle(TestWithHeap::get_heap(this as *const TestWithHeap)),
        );
    }
}
