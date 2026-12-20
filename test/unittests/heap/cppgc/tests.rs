// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/tests.cc, test/unittests/heap/cppgc/tests.h

use crate::imports::strncmp;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::heap_consistency::NoGarbageCollectionScope;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{TracingController, TracingController_TraceStateObserver, TracingController_vtable};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Heap_f7447, __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712,
    unique_ptr_ConvertableToTraceFormat, unique_ptr_MarkerBase,
};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::init::v8::V8;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::make_shared_TestPlatform_8e3f;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest,
};

// static
pub static TestWithPlatform_platform_: rt::Global<shared_ptr<TestPlatform, *mut TestPlatform>> = rt::Global::zeroed();

pub unsafe fn start_TestWithPlatform_platform_() {
    rt::at_exit!(TestWithPlatform_platform_.p());
}

impl TestWithPlatform {
    // static
    pub unsafe fn SetUpTestSuite() {
        shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr_op_assign_T_9eac1(
            TestWithPlatform_platform_.p(),
            &mut rt::scoped(make_shared_TestPlatform_8e3f(
                &mut rt::scoped(make_unique_T_712::<DelegatingTracingController>(DelegatingTracingController::new())).0,
            ))
            .0,
        );
        // For non-standalone builds, we need to initialize V8's platform so that it
        // can be looked-up by trace-event.h.
        V8::InitializePlatformForTesting(DefaultPlatform::GetV8Platform(
            (*TestWithPlatform_platform_.p()).op_arrow() as *const DefaultPlatform
        ));
        crate::include::v8_initialization::V8::Initialize();
    }

    // static
    pub unsafe fn TearDownTestSuite() {
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        shared_ptr::<TestPlatform, *mut TestPlatform>::reset(TestWithPlatform_platform_.p());
    }
}

impl TestWithHeap {
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const TestWithHeap_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = {
            rt::temp!(t_1, Heap_HeapOptions);
            Heap::Create(shared_ptr::<Platform, *mut Platform>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        };
        (*this).allocation_handle_ = Heap::GetAllocationHandle((*this).heap_.op_arrow());
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestWithHeap_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(&raw mut (*this).heap_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    pub unsafe fn ResetLinearAllocationBuffers(this: *mut Self) {
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(Self::GetHeap(this))
                as *mut HeapBase,
        ));
    }
}

impl TestSupportingAllocationOnly {
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const TestSupportingAllocationOnly_VTABLE.0.0.slots as *const rt::Table;
        NoGarbageCollectionScope::ctor(
            &raw mut (*this).no_gc_scope_,
            Heap::GetHeapHandle(TestWithHeap::GetHeap(this as *const TestWithHeap)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelegatingTracingController {
    pub base: TracingController,
    pub tracing_controller_: __Cr_unique_ptr_TracingController_f7ec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelegatingTracingController_vtable {
    pub destroy: unsafe fn(*mut DelegatingTracingController),
    pub delete: unsafe fn(*mut DelegatingTracingController),
    pub GetCategoryGroupEnabled: unsafe fn(*mut DelegatingTracingController, *const i8) -> *const u8,
    pub AddTraceEvent: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
    ) -> usize,
    pub AddTraceEventWithTimestamp: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
        isize,
    ) -> usize,
    pub UpdateTraceEventDuration: unsafe fn(*mut DelegatingTracingController, *const u8, *const i8, usize),
    pub AddTraceStateObserver: unsafe fn(*mut DelegatingTracingController, *mut TracingController_TraceStateObserver),
    pub RemoveTraceStateObserver:
        unsafe fn(*mut DelegatingTracingController, *mut TracingController_TraceStateObserver),
}

pub static DelegatingTracingController_VTABLE: rt::Const<(rt::VTable<DelegatingTracingController_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelegatingTracingController_vtable {
            destroy: DelegatingTracingController::dtor,
            delete: |p0| unsafe {
                DelegatingTracingController::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCategoryGroupEnabled: DelegatingTracingController::GetCategoryGroupEnabled,
            AddTraceEvent: DelegatingTracingController::AddTraceEvent,
            AddTraceEventWithTimestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                TracingController::AddTraceEventWithTimestamp(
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
            UpdateTraceEventDuration: |p0, p1, p2, p3| unsafe {
                TracingController::UpdateTraceEventDuration(p0 as *mut TracingController, p1, p2, p3)
            },
            AddTraceStateObserver: |p0, p1| unsafe {
                TracingController::AddTraceStateObserver(p0 as *mut TracingController, p1)
            },
            RemoveTraceStateObserver: |p0, p1| unsafe {
                TracingController::RemoveTraceStateObserver(p0 as *mut TracingController, p1)
            },
        },
    },));

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TracingController::new(),
            tracing_controller_: make_unique_T_712::<TracingController>(TracingController::new()),
        };
        this.base.vptr = &raw const DelegatingTracingController_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DelegatingTracingController_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_dtor_d35c7(&raw mut (*this).tracing_controller_);
        TracingController::dtor(this as *mut TracingController);
    }

    #[inline]
    pub unsafe fn GetCategoryGroupEnabled(this: *mut Self, name: *const i8) -> *const u8 {
        if DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag_guard.begin() {
            string::ctor_0(
                DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag.start(),
                c"disabled-by-default-".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag_guard.end();
        }
        if strncmp(
            name,
            string::__Cr_c_str_const_e0295(
                DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag.p(),
            ),
            string::__Cr_length_const_f9999(
                DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag.p(),
            ),
        ) == 0
        {
            return DelegatingTracingController_GetCategoryGroupEnabled_no.p();
        }
        DelegatingTracingController_GetCategoryGroupEnabled_yes.p()
    }
}

pub static DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag: rt::Late<string> =
    rt::Late::zeroed();

pub static DelegatingTracingController_GetCategoryGroupEnabled_disabled_by_default_tag_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static DelegatingTracingController_GetCategoryGroupEnabled_yes: rt::Global<u8> = rt::Global::new(1);

pub static DelegatingTracingController_GetCategoryGroupEnabled_no: rt::Global<u8> = rt::Global::new(0);

impl DelegatingTracingController {
    #[inline]
    pub unsafe fn AddTraceEvent(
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
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
    ) -> usize {
        let this_1 = (*this).tracing_controller_.op_arrow();
        ((**(this_1 as *const *const TracingController_vtable)).AddTraceEvent)(
            this_1,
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
pub struct TestWithPlatform {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut TestWithPlatform),
    pub delete: unsafe fn(*mut TestWithPlatform),
    pub SetUp: unsafe fn(*mut TestWithPlatform),
    pub TearDown: unsafe fn(*mut TestWithPlatform),
    pub TestBody: unsafe fn(*mut TestWithPlatform),
    pub Setup: unsafe fn(*mut TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithPlatform_VTABLE: rt::Const<(rt::VTable<TestWithPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithPlatform_vtable {
        destroy: TestWithPlatform::dtor,
        delete: |p0| unsafe {
            TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn GetPlatform(this: *const Self) -> *mut TestPlatform { (*TestWithPlatform_platform_.p()).op_deref() }

    #[inline]
    pub unsafe fn GetPlatformHandle(this: *const Self) -> shared_ptr<TestPlatform, *mut TestPlatform> {
        shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr_new_T_d58d3(*TestWithPlatform_platform_.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeap {
    pub base: TestWithPlatform,
    pub heap_: __Cr_unique_ptr_Heap_f7447,
    pub allocation_handle_: *mut AllocationHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeap_vtable {
    pub destroy: unsafe fn(*mut TestWithHeap),
    pub delete: unsafe fn(*mut TestWithHeap),
    pub SetUp: unsafe fn(*mut TestWithHeap),
    pub TearDown: unsafe fn(*mut TestWithHeap),
    pub TestBody: unsafe fn(*mut TestWithHeap),
    pub Setup: unsafe fn(*mut TestWithHeap) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeap_VTABLE: rt::Const<(rt::VTable<TestWithHeap_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeap_vtable {
        destroy: TestWithHeap::dtor,
        delete: |p0| unsafe {
            TestWithHeap::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithHeap {
    #[inline]
    pub unsafe fn PreciseGC(this: *mut Self) {
        Heap::ForceGarbageCollectionSlow(
            (*this).heap_.op_arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::GetInstance())),
            c"Testing".as_ptr(),
            embedder_stack_state::kNoHeapPointers,
        );
    }

    #[inline]
    pub unsafe fn ConservativeGC(this: *mut Self) {
        Heap::ForceGarbageCollectionSlow(
            (*this).heap_.op_arrow(),
            TestInfo::name(UnitTest::current_test_info(UnitTest::GetInstance())),
            c"Testing".as_ptr(),
            embedder_stack_state::kMayContainHeapPointers,
        );
    }

    // GC that also discards unused memory and thus changes the resident size
    // size of the heap and corresponding pages.
    #[inline]
    pub unsafe fn ConservativeMemoryDiscardingGC(this: *mut Self) {
        crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
            crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(Self::GetHeap(this)),
            GCConfig {
                collection_type: collection_type::kMajor,
                stack_state: embedder_stack_state::kMayContainHeapPointers,
                marking_type: heap_marking_type::kAtomic,
                sweeping_type: heap_sweeping_type::kAtomic,
                free_memory_handling: free_memory_handling::kReleaseMemory,
                is_forced_gc: marking_config_is_forced_gc::kNotForced,
            },
        );
    }

    #[inline]
    pub unsafe fn GetHeap(this: *const Self) -> *mut Heap { (*this).heap_.get() }

    #[inline]
    pub unsafe fn GetAllocationHandle(this: *const Self) -> *mut AllocationHandle { (*this).allocation_handle_ }

    #[inline]
    pub unsafe fn GetHeapHandle(this: *const Self) -> *mut HeapHandle { Heap::GetHeapHandle(Self::GetHeap(this)) }

    #[inline]
    pub unsafe fn GetMarkerRef(this: *mut Self) -> *mut unique_ptr_MarkerBase {
        HeapBase::GetMarkerRefForTesting(crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(
            Self::GetHeap(this),
        ) as *mut HeapBase)
    }
}

// Restrictive test fixture that supports allocation but will make sure no
// garbage collection is triggered. This is useful for writing idiomatic
// tests where object are allocated on the managed heap while still avoiding
// far reaching test consequences of full garbage collection calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSupportingAllocationOnly {
    pub base: TestWithHeap,
    pub no_gc_scope_: NoGarbageCollectionScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSupportingAllocationOnly_vtable {
    pub destroy: unsafe fn(*mut TestSupportingAllocationOnly),
    pub delete: unsafe fn(*mut TestSupportingAllocationOnly),
    pub SetUp: unsafe fn(*mut TestSupportingAllocationOnly),
    pub TearDown: unsafe fn(*mut TestSupportingAllocationOnly),
    pub TestBody: unsafe fn(*mut TestSupportingAllocationOnly),
    pub Setup: unsafe fn(*mut TestSupportingAllocationOnly) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestSupportingAllocationOnly_VTABLE: rt::Const<(rt::VTable<TestSupportingAllocationOnly_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestSupportingAllocationOnly_vtable {
            destroy: TestSupportingAllocationOnly::dtor,
            delete: |p0| unsafe {
                TestSupportingAllocationOnly::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestSupportingAllocationOnly {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestSupportingAllocationOnly_VTABLE.0.0.slots as *const rt::Table;
        NoGarbageCollectionScope::dtor(&raw mut (*this).no_gc_scope_);
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }
}
