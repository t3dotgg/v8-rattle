// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-marking-unittest.cc

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::imports::join;
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher,
    MakeGarbageCollectedTraitInternalAllocationDispatcherConcurrentlyTraceable,
    MakeGarbageCollectedTraitInternalAllocationDispatcherGCed,
    MakeGarbageCollectedTraitInternalAllocationDispatcherGCedWithCallback,
    MakeGarbageCollectedTraitInternalAllocationDispatcherMixin,
    MakeGarbageCollectedTraitInternalAllocationDispatcherNotConcurrentlyTraceable, make_garbage_collected,
    make_garbage_collected_2, make_garbage_collected_3, make_garbage_collected_4,
    make_garbage_collected_allocation_handle_3,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMemberConcurrentlyTraceable, BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4,
    BasicMemberGCedWeakMemberTag_6, BasicMemberGCedWithCallback_2, BasicMemberMixinStrongMemberTag_5,
    BasicMemberNotConcurrentlyTraceable, BasicMemberWeakTableBacking,
};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistentConcurrentlyTraceable, BasicPersistentGCed, BasicPersistentGCedWithCallback,
    BasicPersistentMixin, BasicPersistentNotConcurrentlyTraceable,
};
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::{Visitor, VisitorVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest,
    UniquePtrConcurrentMarkingTestMarkingInConstructionObjectsTest,
    UniquePtrConcurrentMarkingTestMarkingMixinObjectsTest, UniquePtrConcurrentMarkingTestMarkingObjectsTest,
    UniquePtrConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest,
    UniquePtrConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest,
    UniquePtrConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::thread::thread;
use crate::opaque::StrongMemberTag;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::d8::d8_console;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_322_VALUE, SOURCE_LOCATION_IMPL_344_VALUE, SOURCE_LOCATION_IMPL_369_VALUE,
    SOURCE_LOCATION_IMPL_397_VALUE, SOURCE_LOCATION_IMPL_562_VALUE, SOURCE_LOCATION_IMPL_65_VALUE,
    SOURCE_LOCATION_IMPL_8_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_marking_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GetWeakTraceDescriptor;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest {
    pub base: TestWithHeap,
}

impl ConcurrentMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CONCURRENT_MARKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    pub const NUM_STEP: i32 = 10;

    #[inline]
    pub unsafe fn start_concurrent_gc(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        Heap::disable_heap_growing_for_testing(heap);
        Heap::start_incremental_garbage_collection(heap, GCConfig::precise_concurrent_config());
        MarkerBase::set_main_thread_marking_disabled_for_testing(HeapBase::marker(heap as *const HeapBase), true);
    }

    #[inline]
    pub unsafe fn single_step(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        let marker =
            HeapBase::marker(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *const HeapBase);
        MarkerBase::incremental_marking_step_for_testing(marker, stack_state)
    }

    #[inline]
    pub unsafe fn finish_gc(this: *mut Self) {
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        MarkerBase::set_main_thread_marking_disabled_for_testing(HeapBase::marker(heap as *const HeapBase), false);
        Heap::finalize_incremental_garbage_collection_if_running(heap, GCConfig::precise_concurrent_config());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTest),
    pub setup: unsafe fn(*mut ConcurrentMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingTestVtable {
            destroy: ConcurrentMarkingTest::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkingTest::destroy(p0);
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
pub struct GCedHolder<T> {
    pub object: BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> GCedHolder<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object: <BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        Visitor::trace::<T>(visitor, &raw const (*this).object);
    }
}

impl<T: Copy> New for GCedHolder<T> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedHolder::<T>::new() }
}

impl GCedHolder<Mixin> {
    #[inline]
    pub unsafe fn trace_mixin(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_2::<Mixin>(visitor, &raw const (*this).object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { child: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4::new() } }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

impl GCed {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).child);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub child: BasicMemberGCedWithCallback_2,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        callback: ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure,
    ) {
        (*this).child = BasicMemberGCedWithCallback_2::new();
        ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).child);
    }
}

pub trait Construct<Callback>: Sized {
    unsafe fn construct(this: *mut Self, callback: Callback);
}

impl Construct<ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure> for GCedWithCallback {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        callback: ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure,
    ) {
        GCedWithCallback::construct(this, callback)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub child: BasicMemberMixinStrongMemberTag_5,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new(), child: BasicMemberMixinStrongMemberTag_5::new() };
        this.base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_2::<Self>(visitor, &raw const (*this).child);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable { trace: Mixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for GCedWithMixin {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMixin::new() }
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) { Mixin::trace(this as *const Mixin, visitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinVtable { trace: GCedWithMixin::trace },
},));

// The following tests below check for data races during concurrent marking.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingObjectsTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestMarkingObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        ConcurrentMarkingTest::start_concurrent_gc(this as *mut ConcurrentMarkingTest);
        rt::object!(
            root = BasicPersistentGCed::construct_g_ced(
                make_garbage_collected::<GCedHolder<GCed>, MakeGarbageCollectedTraitInternalAllocationDispatcherGCed, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() })
            )
        );
        let mut last_object = &raw mut (*BasicPersistentGCed::arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4::assign_ptr(
                    last_object,
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                );
                last_object =
                    &raw mut (*BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_4::arrow(last_object)).child;
            }
            // Use single_step to re-post concurrent jobs.
            ConcurrentMarkingTest::single_step(this as *mut ConcurrentMarkingTest, EmbedderStackState::NoHeapPointers);
        }
        ConcurrentMarkingTest::finish_gc(this as *mut ConcurrentMarkingTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestMarkingObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkingObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrConcurrentMarkingTestMarkingObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentMarkingTestMarkingObjectsTest>>(TestFactoryImplVtable::<ConcurrentMarkingTestMarkingObjectsTest>::new_concurrent_marking_test_marking_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTestMarkingObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_MARKING_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The following tests below check for data races during concurrent marking.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingObjectsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest),
    pub setup: unsafe fn(*mut ConcurrentMarkingTestMarkingObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_MARKING_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTestMarkingObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestMarkingObjectsTestVtable {
        destroy: ConcurrentMarkingTestMarkingObjectsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestMarkingObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestMarkingObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        ConcurrentMarkingTest::start_concurrent_gc(this as *mut ConcurrentMarkingTest);
        rt::object!(
            root = BasicPersistentGCedWithCallback::construct_g_ced_with_callback(
                make_garbage_collected::<
                    GCedHolder<GCedWithCallback>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcherGCedWithCallback,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_344_VALUE.p() })
            )
        );
        let mut last_object = &raw mut (*BasicPersistentGCedWithCallback::arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                make_garbage_collected_2::<
                    *mut ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure,
                    GCedWithCallback,
                    ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure,
                    { CanContainMixins::No as i32 },
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    &mut ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
                        last_object: &raw mut last_object,
                    },
                );
            }
            // Use single_step to re-post concurrent jobs.
            ConcurrentMarkingTest::single_step(this as *mut ConcurrentMarkingTest, EmbedderStackState::NoHeapPointers);
        }
        ConcurrentMarkingTest::finish_gc(this as *mut ConcurrentMarkingTest);
    }
}

pub static CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_marking_in_construction_objects_test_test_info() {
    *CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestMarkingInConstructionObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkingInConstructionObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrConcurrentMarkingTestMarkingInConstructionObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentMarkingTestMarkingInConstructionObjectsTest>>(TestFactoryImplVtable::<ConcurrentMarkingTestMarkingInConstructionObjectsTest>::new_concurrent_marking_test_marking_in_construction_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
    pub last_object: *mut *mut BasicMemberGCedWithCallback_2,
}

impl ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        BasicMemberGCedWithCallback_2::assign_ptr(*(*this).last_object, obj);
        *(*this).last_object = &raw mut (*BasicMemberGCedWithCallback_2::arrow(*(*this).last_object)).child;
    }
}

impl ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingInConstructionObjectsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest),
    pub setup:
        unsafe fn(*mut ConcurrentMarkingTestMarkingInConstructionObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTestMarkingInConstructionObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestMarkingInConstructionObjectsTestVtable {
        destroy: ConcurrentMarkingTestMarkingInConstructionObjectsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestMarkingInConstructionObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestMarkingInConstructionObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingMixinObjectsTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestMarkingMixinObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        ConcurrentMarkingTest::start_concurrent_gc(this as *mut ConcurrentMarkingTest);
        rt::object!(
            root = BasicPersistentMixin::construct_mixin(
                make_garbage_collected::<
                    GCedHolder<Mixin>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcherMixin,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_8_VALUE.p() })
            )
        );
        let mut last_object = &raw mut (*BasicPersistentMixin::arrow(root)).object;
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                BasicMemberMixinStrongMemberTag_5::assign_ptr(
                    last_object,
                    make_garbage_collected::<
                        GCedWithMixin,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<
                            GCedWithMixin,
                            { CanContainMixins::Yes as i32 },
                        >,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))
                        as *mut Mixin,
                );
                last_object = &raw mut (*BasicMemberMixinStrongMemberTag_5::arrow(last_object)).child;
            }
            // Use single_step to re-post concurrent jobs.
            ConcurrentMarkingTest::single_step(this as *mut ConcurrentMarkingTest, EmbedderStackState::NoHeapPointers);
        }
        ConcurrentMarkingTest::finish_gc(this as *mut ConcurrentMarkingTest);
    }
}

pub static CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_marking_mixin_objects_test_test_info() {
    *CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestMarkingMixinObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkingMixinObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrConcurrentMarkingTestMarkingMixinObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentMarkingTestMarkingMixinObjectsTest>>(TestFactoryImplVtable::<ConcurrentMarkingTestMarkingMixinObjectsTest>::new_concurrent_marking_test_marking_mixin_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTestMarkingMixinObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingMixinObjectsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest),
    pub setup: unsafe fn(*mut ConcurrentMarkingTestMarkingMixinObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTestMarkingMixinObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestMarkingMixinObjectsTestVtable {
        destroy: ConcurrentMarkingTestMarkingMixinObjectsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestMarkingMixinObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestMarkingMixinObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentlyTraceable {
    pub _empty: u8,
}

impl ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn trace(self, p1: *mut Visitor) { *TRACE_COUNTER.p() = (*TRACE_COUNTER.p()).wrapping_add(1); }
}

pub static TRACE_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotConcurrentlyTraceable {
    pub _empty: u8,
}

impl NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        if ((**(visitor as *const *const VisitorVtable)).defer_trace_to_mutator_thread_if_concurrent)(
            visitor,
            this as *const rt::c_void,
            TraceClosure::to_fn(&TraceClosure { _empty: 0 }),
            size_of::<Self>(),
        ) {
            return;
        }
        *NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p() = (*NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceClosure {
    pub _empty: u8,
}

impl TraceClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *mut Visitor, p2: *const rt::c_void) { Self::call(std::ptr::null::<Self>(), p1, p2); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Visitor, *const rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Visitor, p2: *const rt::c_void) {
        *NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p() = (*NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p()).wrapping_add(1);
    }
}

pub static NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistentConcurrentlyTraceable::construct_concurrently_traceable(
                make_garbage_collected::<
                    GCedHolder<ConcurrentlyTraceable>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcherConcurrentlyTraceable,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_322_VALUE.p() })
            )
        );
        let a = make_garbage_collected_allocation_handle_3::<
            ConcurrentlyTraceable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                ConcurrentlyTraceable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        BasicMemberConcurrentlyTraceable::assign_ptr(
            &raw mut (*BasicPersistentConcurrentlyTraceable::arrow(root)).object,
            a,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                TRACE_COUNTER.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        ConcurrentMarkingTest::start_concurrent_gc(this as *mut ConcurrentMarkingTest);
        MarkerBase::wait_for_concurrent_marking_for_testing(
            (*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                TRACE_COUNTER.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        ConcurrentMarkingTest::finish_gc(this as *mut ConcurrentMarkingTest);
    }
}

pub static CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_concurrently_traceable_object_is_traced_concurrently_test_test_info() {
    *CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentlyTraceableObjectIsTracedConcurrently".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest>>(TestFactoryImplVtable::<ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest>::new_concurrent_marking_test_concurrently_traceable_object_is_traced_concurrently_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest),
    pub setup: unsafe fn(
        *mut ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTestVtable {
        destroy: ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistentNotConcurrentlyTraceable::construct_not_concurrently_traceable(
                make_garbage_collected::<
                    GCedHolder<NotConcurrentlyTraceable>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcherNotConcurrentlyTraceable,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_369_VALUE.p() })
            )
        );
        let a = make_garbage_collected_allocation_handle_3::<
            NotConcurrentlyTraceable,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<
                NotConcurrentlyTraceable,
                { CanContainMixins::No as i32 },
            >,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        BasicMemberNotConcurrentlyTraceable::assign_ptr(
            &raw mut (*BasicPersistentNotConcurrentlyTraceable::arrow(root)).object,
            a,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"NotConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        ConcurrentMarkingTest::start_concurrent_gc(this as *mut ConcurrentMarkingTest);
        MarkerBase::wait_for_concurrent_marking_for_testing(
            (*TestWithHeap::get_marker_ref(&raw mut (*this).base.base)).arrow(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"NotConcurrentlyTraceable::trace_counter".as_ptr(),
                &0,
                NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        ConcurrentMarkingTest::finish_gc(this as *mut ConcurrentMarkingTest);
    }
}

pub static CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_not_concurrently_traceable_object_is_not_traced_concurrently_test_test_info()
 {
    *CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NotConcurrentlyTraceableObjectIsNotTracedConcurrently".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest,
                    >::new_concurrent_marking_test_not_concurrently_traceable_object_is_not_traced_concurrently_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest),
    pub setup: unsafe fn(
        *mut ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_VTABLE: rt::Const<
    (rt::VTable<ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTestVtable {
        destroy: ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableBacking {
    pub value: BasicMemberGCedWeakMemberTag_6,
}

impl WeakTableBacking {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut GCed) {
        BasicMemberGCedWeakMemberTag_6::construct(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_strongly::<GCed>(visitor, &raw const (*this).value);
    }
}

impl d8_console::Construct<*mut GCed> for WeakTableBacking {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut GCed) { WeakTableBacking::construct(this, value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTable {
    pub backing: BasicMemberWeakTableBacking,
}

pub static SYNC_POINT: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"cppgc.ConcurrentMarkingTest.TraceWeakTable".as_ptr(),
        __size: 42,
        _of: std::marker::PhantomData,
    });

pub static AFTER_TRACE_SYNC_POINT: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"cppgc.ConcurrentMarkingTest.AfterTraceWeakTable".as_ptr(),
        __size: 47,
        _of: std::marker::PhantomData,
    });

impl WeakTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { backing: BasicMemberWeakTableBacking::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle) {
        BasicMemberWeakTableBacking::construct(
            &raw mut (*this).backing,
            make_garbage_collected_4::<*mut GCed, WeakTableBacking, { CanContainMixins::No as i32 }>(
                handle,
                &mut make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(handle),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        let backing = BasicMemberWeakTableBacking::get(&raw const (*this).backing) as *const WeakTableBacking;
        synchronization_point!(*SYNC_POINT.p());
        Visitor::trace_weak_container::<WeakTableBacking, TraceTraitBase<WeakTableBacking>, TraceTraitWeakTableBacking>(
            visitor,
            backing,
            Some(Self::weak_callback),
            this as *const rt::c_void,
        );
        synchronization_point!(*AFTER_TRACE_SYNC_POINT.p());
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        BasicMemberWeakTableBacking::swap(&raw mut (*this).backing, &raw mut (*other).backing);
        Self::write_barrier(&raw mut (*this).backing);
        Self::write_barrier(&raw mut (*other).backing);
    }

    #[inline(never)]
    pub unsafe fn begin(this: *const Self) -> *const BasicMemberGCedWeakMemberTag_6 {
        &raw const (*BasicMemberWeakTableBacking::arrow(&raw const (*this).backing)).value
    }

    #[inline]
    pub unsafe fn weak_callback(broker: *const LivenessBroker, data: *const rt::c_void) {
        let self_ = data as *const Self;
        if BasicMemberWeakTableBacking::to_bool(&raw const (*self_).backing)
            && !LivenessBroker::is_heap_object_alive_basic_member::<GCed>(
                broker,
                &raw const (*BasicMemberWeakTableBacking::arrow(&raw const (*self_).backing)).value,
            )
        {
            BasicMemberGCedWeakMemberTag_6::clear(
                &raw mut (*BasicMemberWeakTableBacking::arrow(&raw const (*self_).backing)).value,
            );
        }
    }

    #[inline]
    pub unsafe fn write_barrier(slot: *mut BasicMemberWeakTableBacking) {
        let value = BasicMemberWeakTableBacking::get(slot);
        if value.is_null() {
            return;
        }
        let mut params = WriteBarrierParams::new();
        let barrier_type = HeapConsistency::get_write_barrier_type(slot, &raw mut params);
        if matches!(barrier_type, WriteBarrierType::Marking) {
            HeapConsistency::dijkstra_write_barrier(&raw const params, value as *const rt::c_void);
        }
        if matches!(
            HeapConsistency::get_write_barrier_type_void(value as *const rt::c_void, &raw mut params),
            WriteBarrierType::Marking
        ) {
            HeapConsistency::steele_write_barrier(&raw const params, value as *const rt::c_void);
        }
    }
}

pub trait Trace: Sized {
    unsafe fn trace(this: *const Self, v: *mut Visitor);
}

impl Trace for WeakTable {
    #[inline(always)]
    unsafe fn trace(this: *const Self, visitor: *mut Visitor) { WeakTable::trace(this, visitor) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableHolder {
    pub table: WeakTable,
}

impl WeakTableHolder {
    #[inline(never)]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle) {
        WeakTable::construct(&raw mut (*this).table, handle);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<WeakTable, TraceTraitBase<WeakTable>>(visitor, &raw const (*this).table);
    }
}

impl unified_heap_snapshot_unittest::Construct<AllocationHandle> for WeakTableHolder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle) { WeakTableHolder::construct(this, handle) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitWeakTableBacking {
    pub _empty: u8,
}

impl TraceTraitWeakTableBacking {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

impl GetWeakTraceDescriptor for TraceTraitWeakTableBacking {
    #[inline(always)]
    unsafe fn get_weak_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitWeakTableBacking::get_weak_trace_descriptor(self_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: https://crbug.com/575143870.
        let sync_points = SynchronizationPointSupport::get();
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), *SYNC_POINT.p(), rt::zeroed!(allocator<i8>));
            SynchronizationPointSupport::request_block_at(sync_points, t.live(), TEST_BODY_TIMEOUT);
        }
        rt::object!(
            holder = BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::construct_weak_table_holder(
                make_garbage_collected_3::<AllocationHandle, WeakTableHolder>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_397_VALUE.p() })
            )
        );
        let mut stack_table = WeakTable::new();
        rt::local!(
            testing_heap =
                StandaloneTestingHeap::construct(TestWithHeap::get_heap_handle(&raw const (*this).base.base))
        );
        StandaloneTestingHeap::start_garbage_collection(testing_heap);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::wait_until_blocked(
                        sync_points,
                        *SYNC_POINT.p(),
                        TEST_BODY_TIMEOUT
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        WeakTable::swap(
            &raw mut (*BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::arrow(holder)).table,
            &raw mut stack_table,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::resume(
                        sync_points,
                        *SYNC_POINT.p()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        StandaloneTestingHeap::finalize_garbage_collection(testing_heap, EmbedderStackState::NoHeapPointers);
        TestWithHeap::conservative_gc(&raw mut (*this).base.base);
    }
}

pub static CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_swap_weak_table_with_stack_during_concurrent_marking_test_test_info() {
    *CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SwapWeakTableWithStackDuringConcurrentMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    299,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                299,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                299,
            ),
            UniquePtrConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest>>(TestFactoryImplVtable::<ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest>::new_concurrent_marking_test_swap_weak_table_with_stack_during_concurrent_marking_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Regression test: https://crbug.com/575143870.
pub const TEST_BODY_TIMEOUT: TimeDelta = TimeDelta { delta: 5000000 };

impl ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest),
    pub setup: unsafe fn(
        *mut ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTestVtable {
        destroy: ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    pub base: ConcurrentMarkingTest,
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: https://crbug.com/578064662.
        let sync_points = SynchronizationPointSupport::get();
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t.p(), *SYNC_POINT.p(), rt::zeroed!(allocator<i8>));
            SynchronizationPointSupport::request_block_at(sync_points, t.live(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT);
        }
        {
            let mut t =
                rt::room!(ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure);
            rt::temp!(t_2, thread);
            thread::construct_from_test_body_closure_5(t_2.p(), {
                t = ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
                    sync_points,
                };
                &raw mut t
            });
            join(t_2.live());
        }
        rt::object!(
            holder = BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::construct_weak_table_holder(
                make_garbage_collected_3::<AllocationHandle, WeakTableHolder>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_562_VALUE.p() })
            )
        );
        let it = WeakTable::begin(
            &raw const (*BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::arrow(holder)).table,
        );
        rt::local!(
            testing_heap =
                StandaloneTestingHeap::construct(TestWithHeap::get_heap_handle(&raw const (*this).base.base))
        );
        StandaloneTestingHeap::start_garbage_collection(testing_heap);
        {
            rt::scoped!(AssertionResultExpectation, gtest_are_ = AssertionResultExpectation { assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::wait_until_blocked(sync_points, *SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT)), expected_result: true });
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        346,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // This helper thread is only used for determining the order of execution
        // between the main thread and the concurrent marker, so that we can reliably
        // hit the race.
        rt::object!(
            helper = thread::construct_from_test_body_closure_6(
                &mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
                    sync_points
                }
            )
        );
        StandaloneTestingHeap::finalize_garbage_collection(testing_heap, EmbedderStackState::MayContainHeapPointers);
        join(helper);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_3::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"it->Get()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &BasicMemberGCedWeakMemberTag_6::get(it),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_weak_table_on_stack_during_concurrent_marking_is_strongified_test_test_info()
 {
    *CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ConcurrentMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakTableOnStackDuringConcurrentMarkingIsStrongified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            get_type_id_concurrent_marking_test(),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                326,
            ),
            UniquePtrConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest,
                    >::new_concurrent_marking_test_weak_table_on_stack_during_concurrent_marking_is_strongified_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Regression test: https://crbug.com/578064662.
pub const CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT: TimeDelta = TimeDelta { delta: 5000000 };

pub static CONSERVATIVE_SYNC_POINT: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively".as_ptr(),
        __size: 63,
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    pub sync_points: *mut SynchronizationPointSupport,
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            SynchronizationPointSupport::request_block_at((*this).sync_points, {
                <basic_string<i8>>::construct_with_t(t.p(), *CONSERVATIVE_SYNC_POINT.p(), rt::zeroed!(allocator<i8>));
                t.live()
            }, CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    pub sync_points: *mut SynchronizationPointSupport,
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            rt::scoped!(AssertionResultExpectation, gtest_are_ = AssertionResultExpectation { assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::wait_until_blocked((*this).sync_points, *CONSERVATIVE_SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT)), expected_result: true });
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        353,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(kConservativeSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            SynchronizationPointSupport::request_block_at((*this).sync_points, {
                <basic_string<i8>>::construct_with_t(t.p(), *AFTER_TRACE_SYNC_POINT.p(), rt::zeroed!(allocator<i8>));
                t.live()
            }, CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::resume(
                        (*this).sync_points,
                        *SYNC_POINT.p()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        356,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(AssertionResultExpectation, gtest_are_ = AssertionResultExpectation { assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::wait_until_blocked((*this).sync_points, *AFTER_TRACE_SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT)), expected_result: true });
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->WaitUntilBlocked(WeakTable::kAfterTraceSyncPoint, kTimeout)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::resume(
                        (*this).sync_points,
                        *AFTER_TRACE_SYNC_POINT.p()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        359,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(WeakTable::kAfterTraceSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SynchronizationPointSupport::resume(
                        (*this).sync_points,
                        *CONSERVATIVE_SYNC_POINT.p()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".as_ptr(),
                            __size: 62,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sync_points->Resume(kConservativeSyncPoint)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConcurrentMarkingTest::construct(this as *mut ConcurrentMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkingTest::destroy(this as *mut ConcurrentMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest),
    pub delete: unsafe fn(*mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest),
    pub set_up: unsafe fn(*mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest),
    pub tear_down: unsafe fn(*mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest),
    pub test_body: unsafe fn(*mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest),
    pub setup: unsafe fn(
        *mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_VTABLE: rt::Const<
    (rt::VTable<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestVtable {
        destroy: ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest::destroy,
        delete: |p0| unsafe {
            ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure::call(this)
    }
}

impl Call for ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2::call(this)
    }
}
