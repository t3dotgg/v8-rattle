// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/concurrent-marking-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::join;
use crate::include::cppgc::allocation::{New, make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, Trace, TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::{GetWeakTraceDescriptor, Visitor};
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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_131_VALUE, SOURCE_LOCATION_IMPL_294_VALUE, SOURCE_LOCATION_IMPL_308_VALUE,
    SOURCE_LOCATION_IMPL_336_VALUE, SOURCE_LOCATION_IMPL_52_VALUE, SOURCE_LOCATION_IMPL_552_VALUE,
    SOURCE_LOCATION_IMPL_70_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_concurrent_marking_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, assert_true_2, cmp_helper_ne_4,
    expect_eq, expect_ne_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTest {
    pub base: TestWithHeap,
}

rt::derives!(ConcurrentMarkingTest, base: TestWithHeap);

impl ConcurrentMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    pub const NUM_STEP: i32 = 10;

    #[inline]
    pub unsafe fn start_concurrent_gc(&self) {
        let heap = Heap::from_mut(self.get_heap());
        heap.disable_heap_growing_for_testing();
        heap.start_incremental_garbage_collection(GCConfig::precise_concurrent_config());
        heap.marker().set_main_thread_marking_disabled_for_testing(true);
    }

    #[inline]
    pub unsafe fn single_step(&self, stack_state: EmbedderStackState) -> bool {
        let marker = Heap::from_mut(self.get_heap()).marker();
        rt::dcheck!(!marker.is_null());
        marker.incremental_marking_step_for_testing(stack_state)
    }

    #[inline]
    pub unsafe fn finish_gc(&self) {
        let heap = Heap::from_mut(self.get_heap());
        heap.marker().set_main_thread_marking_disabled_for_testing(false);
        heap.finalize_incremental_garbage_collection_if_running(GCConfig::precise_concurrent_config());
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
        type_info: ptr::null(),
        slots: ConcurrentMarkingTestVtable {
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
pub struct GCedHolder<T> {
    pub object: BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> GCedHolder<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { object: BasicMember::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        visitor.trace(self.object.p());
    }
}

impl<T: Copy> New for GCedHolder<T> {
    #[inline(always)]
    unsafe fn new() -> Self { GCedHolder::<T>::new() }
}

impl GCedHolder<Mixin> {
    #[inline]
    pub unsafe fn trace_mixin(&self, visitor: Ptr<Visitor>) { visitor.trace_2(self.object.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { child: BasicMember::new() } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.child.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub child: BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct(&self, callback: ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure) {
        self.m().child = <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.child.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub child: BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new(), child: BasicMember::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_2(self.child.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

rt::derives!(GCedWithMixin, base: Mixin);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { Mixin::trace(self, visitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::forward!(GCedWithMixin as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

// The following tests below check for data races during concurrent marking.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingObjectsTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestMarkingObjectsTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestMarkingObjectsTest {
    pub unsafe fn test_body(&self) {
        self.start_concurrent_gc();
        rt::object!(
            root = BasicPersistent::<GCedHolder<GCed>, StrongPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCedHolder<GCed>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_294_VALUE.p() })
            )
        );
        let mut last_object = root.object.p();
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                last_object.assign_ptr(make_garbage_collected::<GCed>(self.get_allocation_handle()));
                last_object = last_object.child.p();
            }
            // Use single_step to re-post concurrent jobs.
            self.single_step(EmbedderStackState::NoHeapPointers);
        }
        self.finish_gc();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkingObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 100), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestMarkingObjectsTest>(TestFactoryImpl::<ConcurrentMarkingTestMarkingObjectsTest>::new_concurrent_marking_test_marking_objects_test())).0).release().cast())
    };
}

impl ConcurrentMarkingTestMarkingObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_MARKING_TEST_MARKING_OBJECTS_TEST_VTABLE));
        // The following tests below check for data races during concurrent marking.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestMarkingObjectsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestMarkingInConstructionObjectsTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    pub unsafe fn test_body(&self) {
        self.start_concurrent_gc();
        rt::object!(
            root =
                BasicPersistent::<GCedHolder<GCedWithCallback>, StrongPersistentPolicy>::construct_g_ced_with_callback(
                    make_garbage_collected::<GCedHolder<GCedWithCallback>>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_52_VALUE.p() })
                )
        );
        let mut last_object = root.object.p();
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                make_garbage_collected_4::<GCedWithCallback, _, _>(
                    self.get_allocation_handle(),
                    Ptr::to(&mut ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
                        last_object: last_object.p(),
                    }),
                );
            }
            // Use single_step to re-post concurrent jobs.
            self.single_step(EmbedderStackState::NoHeapPointers);
        }
        self.finish_gc();
    }
}

pub static CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_marking_in_construction_objects_test_test_info() {
    *CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkingInConstructionObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 116), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestMarkingInConstructionObjectsTest>(TestFactoryImpl::<ConcurrentMarkingTestMarkingInConstructionObjectsTest>::new_concurrent_marking_test_marking_in_construction_objects_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
    pub last_object: Ptr<Ptr<BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>>,
}

impl ConcurrentMarkingTestMarkingInConstructionObjectsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        (*self.last_object).assign_ptr(obj);
        *self.last_object.m() = (*self.last_object).child.p();
    }
}

impl ConcurrentMarkingTestMarkingInConstructionObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_MARKING_TEST_MARKING_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestMarkingInConstructionObjectsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestMarkingMixinObjectsTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestMarkingMixinObjectsTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestMarkingMixinObjectsTest {
    pub unsafe fn test_body(&self) {
        self.start_concurrent_gc();
        rt::object!(
            root = BasicPersistent::<GCedHolder<Mixin>, StrongPersistentPolicy>::construct_mixin(
                make_garbage_collected::<GCedHolder<Mixin>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_552_VALUE.p() })
            )
        );
        let mut last_object = root.object.p();
        for _ in 0..ConcurrentMarkingTest::NUM_STEP {
            for _ in 0..ConcurrentMarkingTest::NUM_STEP {
                last_object.assign_ptr(make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle()).cast());
                last_object = last_object.child.p();
            }
            // Use single_step to re-post concurrent jobs.
            self.single_step(EmbedderStackState::NoHeapPointers);
        }
        self.finish_gc();
    }
}

pub static CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_marking_mixin_objects_test_test_info() {
    *CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkingMixinObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 135), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestMarkingMixinObjectsTest>(TestFactoryImpl::<ConcurrentMarkingTestMarkingMixinObjectsTest>::new_concurrent_marking_test_marking_mixin_objects_test())).0).release().cast())
    };
}

impl ConcurrentMarkingTestMarkingMixinObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_MARKING_TEST_MARKING_MIXIN_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestMarkingMixinObjectsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentlyTraceable {
    pub _empty: u8,
}

impl ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn trace(self, p1: Ptr<Visitor>) { *TRACE_COUNTER.p().m() = (*TRACE_COUNTER.p()).wrapping_add(1); }
}

pub static TRACE_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotConcurrentlyTraceable {
    pub _empty: u8,
}

impl NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        if visitor.dyn_defer_trace_to_mutator_thread_if_concurrent(
            self.p().cast(),
            Some(|_: *mut Visitor, _: *const rt::c_void| {
                *NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p().m() =
                    (*NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p()).wrapping_add(1);
            }),
            size_of::<Self>(),
        ) {
            return;
        }
        *NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p().m() =
            (*NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p()).wrapping_add(1);
    }
}

pub static NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(root = BasicPersistent::<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy>::construct_concurrently_traceable(make_garbage_collected::<GCedHolder<ConcurrentlyTraceable>>(self.get_allocation_handle()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_308_VALUE.p() })));
        let a = make_garbage_collected::<ConcurrentlyTraceable>(self.get_allocation_handle());
        root.object.assign_ptr(a);
        expect_eq!(
            Ptr::to(&mut 0),
            TRACE_COUNTER.p(),
            u32,
            usize,
            c"0u",
            c"ConcurrentlyTraceable::trace_counter",
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            184
        );
        self.start_concurrent_gc();
        self.get_marker_ref().wait_for_concurrent_marking_for_testing();
        expect_ne_5!(
            Ptr::to(&mut 0),
            TRACE_COUNTER.p(),
            c"ConcurrentlyTraceable::trace_counter",
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            187
        );
        self.finish_gc();
    }
}

pub static CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_concurrently_traceable_object_is_traced_concurrently_test_test_info() {
    *CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentlyTraceableObjectIsTracedConcurrently".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 178), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest>(TestFactoryImpl::<ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest>::new_concurrent_marking_test_concurrently_traceable_object_is_traced_concurrently_test())).0).release().cast())
    };
}

impl ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_MARKING_TEST_CONCURRENTLY_TRACEABLE_OBJECT_IS_TRACED_CONCURRENTLY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestConcurrentlyTraceableObjectIsTracedConcurrentlyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(root = BasicPersistent::<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy>::construct_not_concurrently_traceable(make_garbage_collected::<GCedHolder<NotConcurrentlyTraceable>>(self.get_allocation_handle()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_336_VALUE.p() })));
        let a = make_garbage_collected::<NotConcurrentlyTraceable>(self.get_allocation_handle());
        root.object.assign_ptr(a);
        expect_eq!(
            Ptr::to(&mut 0),
            NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p(),
            u32,
            usize,
            c"0u",
            c"NotConcurrentlyTraceable::trace_counter",
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            198
        );
        self.start_concurrent_gc();
        self.get_marker_ref().wait_for_concurrent_marking_for_testing();
        expect_eq!(
            Ptr::to(&mut 0),
            NOT_CONCURRENTLY_TRACEABLE_TRACE_COUNTER.p(),
            u32,
            usize,
            c"0u",
            c"NotConcurrentlyTraceable::trace_counter",
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            201
        );
        self.finish_gc();
    }
}

pub static CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_not_concurrently_traceable_object_is_not_traced_concurrently_test_test_info()
 {
    *CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"NotConcurrentlyTraceableObjectIsNotTracedConcurrently".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 192), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest>(TestFactoryImpl::<ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest>::new_concurrent_marking_test_not_concurrently_traceable_object_is_not_traced_concurrently_test())).0).release().cast())
    };
}

impl ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_MARKING_TEST_NOT_CONCURRENTLY_TRACEABLE_OBJECT_IS_NOT_TRACED_CONCURRENTLY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestNotConcurrentlyTraceableObjectIsNotTracedConcurrentlyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableBacking {
    pub value: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl WeakTableBacking {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<GCed>) { self.value.construct(value); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_strongly(self.value.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTable {
    pub backing: BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

pub static SYNC_POINT: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"cppgc.ConcurrentMarkingTest.TraceWeakTable"));

pub static AFTER_TRACE_SYNC_POINT: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"cppgc.ConcurrentMarkingTest.AfterTraceWeakTable"));

impl WeakTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { backing: BasicMember::new() } }

    #[inline]
    pub unsafe fn construct(&self, handle: Ptr<AllocationHandle>) {
        self.backing.construct(make_garbage_collected_4::<WeakTableBacking, _, _>(
            handle,
            Ptr::to(&mut make_garbage_collected::<GCed>(handle)),
        ));
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        let backing = self.backing.get();
        synchronization_point!(*SYNC_POINT.p());
        visitor.trace_weak_container::<_, TraceTraitBase<WeakTableBacking>, TraceTraitWeakTableBacking>(
            backing,
            Some(Self::weak_callback_plain),
            self.p().cast(),
        );
        synchronization_point!(*AFTER_TRACE_SYNC_POINT.p());
    }

    #[inline]
    pub unsafe fn swap(&self, other: Ptr<Self>) {
        self.backing.swap(other.backing.p());
        Self::write_barrier(self.backing.p());
        Self::write_barrier(other.backing.p());
    }

    #[inline(never)]
    pub unsafe fn begin(&self) -> Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>> {
        self.backing.value.p()
    }

    #[inline]
    pub unsafe fn weak_callback(broker: Ptr<LivenessBroker>, data: Ptr<rt::c_void>) {
        let self_ = data.cast::<Self>();
        if self_.backing.to_bool() && !broker.is_heap_object_alive_basic_member(self_.backing.value.p()) {
            self_.backing.value.clear();
        }
    }

    pub unsafe fn weak_callback_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn write_barrier(slot: Ptr<BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>>) {
        let value = slot.get();
        if value.is_null() {
            return;
        }
        let mut params = WriteBarrierParams::new();
        let barrier_type = HeapConsistency::get_write_barrier_type(slot, params.p());
        rt::dcheck!(matches!(barrier_type, WriteBarrierType::Marking | WriteBarrierType::None));
        if matches!(barrier_type, WriteBarrierType::Marking) {
            HeapConsistency::dijkstra_write_barrier(params.p(), value.cast());
        }
        if matches!(HeapConsistency::get_write_barrier_type_void(value.cast(), params.p()), WriteBarrierType::Marking) {
            HeapConsistency::steele_write_barrier(params.p(), value.cast());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakTableHolder {
    pub table: WeakTable,
}

impl WeakTableHolder {
    #[inline(never)]
    pub unsafe fn construct(&self, handle: Ptr<AllocationHandle>) { self.table.construct(handle); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitBase<WeakTable>>(self.table.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitWeakTableBacking {
    pub _empty: u8,
}

impl TraceTraitWeakTableBacking {
    #[inline]
    pub unsafe fn get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: None }
    }
}

rt::forward!(TraceTraitWeakTableBacking as GetWeakTraceDescriptor: get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_weak_trace_descriptor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    pub unsafe fn test_body(&self) {
        // Regression test: https://crbug.com/575143870.
        let sync_points = SynchronizationPointSupport::get();
        sync_points.request_block_at(
            Ptr::to(&mut rt::scoped(string::with_string_view(*SYNC_POINT.p(), rt::zeroed!(allocator<i8>))).0),
            TEST_BODY_TIMEOUT,
        );
        rt::object!(
            holder = BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::construct_weak_table_holder(
                make_garbage_collected_4::<WeakTableHolder, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_131_VALUE.p() })
            )
        );
        let mut stack_table = WeakTable::new();
        rt::local!(testing_heap = StandaloneTestingHeap::construct(self.get_heap_handle()));
        testing_heap.start_garbage_collection();
        assert_true!(
            sync_points.wait_until_blocked(*SYNC_POINT.p(), TEST_BODY_TIMEOUT),
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)",
            314
        );
        holder.table.swap(stack_table.p());
        assert_true!(
            sync_points.resume(*SYNC_POINT.p()),
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            c"sync_points->Resume(WeakTable::kSyncPoint)",
            318
        );
        testing_heap.finalize_garbage_collection(EmbedderStackState::NoHeapPointers);
        self.conservative_gc();
    }
}

pub static CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_swap_weak_table_with_stack_during_concurrent_marking_test_test_info() {
    *CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwapWeakTableWithStackDuringConcurrentMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 299)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 299), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 299), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest>(TestFactoryImpl::<ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest>::new_concurrent_marking_test_swap_weak_table_with_stack_during_concurrent_marking_test())).0).release().cast())
    };
}

/// Regression test: https://crbug.com/575143870.
pub const TEST_BODY_TIMEOUT: TimeDelta = TimeDelta { delta: 5000000 };

impl ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_MARKING_TEST_SWAP_WEAK_TABLE_WITH_STACK_DURING_CONCURRENT_MARKING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestSwapWeakTableWithStackDuringConcurrentMarkingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    pub base: ConcurrentMarkingTest,
}

rt::derives!(ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest, base: ConcurrentMarkingTest);

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    pub unsafe fn test_body(&self) {
        // Regression test: https://crbug.com/578064662.
        let sync_points = SynchronizationPointSupport::get();
        sync_points.request_block_at(
            Ptr::to(&mut rt::scoped(string::with_string_view(*SYNC_POINT.p(), rt::zeroed!(allocator<i8>))).0),
            CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT,
        );
        {
            let mut t =
                rt::room!(ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure);
            rt::object!(
                t_2 = thread::construct_from_test_body_closure_5({
                    t = ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
                        sync_points,
                    };
                    t.p()
                })
            );
            join(t_2.raw());
        }
        rt::object!(
            holder = BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::construct_weak_table_holder(
                make_garbage_collected_4::<WeakTableHolder, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_70_VALUE.p() })
            )
        );
        let it = holder.table.begin();
        rt::local!(testing_heap = StandaloneTestingHeap::construct(self.get_heap_handle()));
        testing_heap.start_garbage_collection();
        assert_true!(sync_points.wait_until_blocked(*SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT), c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc", c"sync_points->WaitUntilBlocked(WeakTable::kSyncPoint, kTimeout)", 346);
        // This helper thread is only used for determining the order of execution
        // between the main thread and the concurrent marker, so that we can reliably
        // hit the race.
        rt::object!(
            helper = thread::construct_from_test_body_closure_6(Ptr::to(
                &mut ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
                    sync_points
                }
            ))
        );
        testing_heap.finalize_garbage_collection(EmbedderStackState::MayContainHeapPointers);
        join(helper.raw());
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_4::<GCed>(c"nullptr".p(), c"it->Get()".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut it.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(),
                    367,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_marking_test_weak_table_on_stack_during_concurrent_marking_is_strongified_test_test_info()
 {
    *CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakTableOnStackDuringConcurrentMarkingIsStrongified".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 326)).0), get_type_id_concurrent_marking_test(), SuiteApiResolver::<ConcurrentMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 326), SuiteApiResolver::<ConcurrentMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc".p(), 326), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest>(TestFactoryImpl::<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest>::new_concurrent_marking_test_weak_table_on_stack_during_concurrent_marking_is_strongified_test())).0).release().cast())
    };
}

/// Regression test: https://crbug.com/578064662.
pub const CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT: TimeDelta = TimeDelta { delta: 5000000 };

pub static CONSERVATIVE_SYNC_POINT: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    pub sync_points: Ptr<SynchronizationPointSupport>,
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.sync_points.request_block_at(
            Ptr::to(
                &mut rt::scoped(string::with_string_view(*CONSERVATIVE_SYNC_POINT.p(), rt::zeroed!(allocator<i8>))).0,
            ),
            CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    pub sync_points: Ptr<SynchronizationPointSupport>,
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        assert_true!(self.sync_points.wait_until_blocked(*CONSERVATIVE_SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT), c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc", c"sync_points->WaitUntilBlocked(kConservativeSyncPoint, kTimeout)", 353);
        self.sync_points.request_block_at(
            Ptr::to(
                &mut rt::scoped(string::with_string_view(*AFTER_TRACE_SYNC_POINT.p(), rt::zeroed!(allocator<i8>))).0,
            ),
            CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT,
        );
        assert_true!(
            self.sync_points.resume(*SYNC_POINT.p()),
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            c"sync_points->Resume(WeakTable::kSyncPoint)",
            356
        );
        assert_true!(self.sync_points.wait_until_blocked(*AFTER_TRACE_SYNC_POINT.p(), CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_TEST_BODY_TIMEOUT), c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc", c"sync_points->WaitUntilBlocked(WeakTable::kAfterTraceSyncPoint, kTimeout)", 358);
        assert_true!(
            self.sync_points.resume(*AFTER_TRACE_SYNC_POINT.p()),
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            c"sync_points->Resume(WeakTable::kAfterTraceSyncPoint)",
            359
        );
        assert_true_2!(
            self.sync_points.resume(*CONSERVATIVE_SYNC_POINT.p()),
            c"../../test/unittests/heap/cppgc/concurrent-marking-unittest.cc",
            c"sync_points->Resume(kConservativeSyncPoint)",
            360
        );
    }
}

impl ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ConcurrentMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_MARKING_TEST_WEAK_TABLE_ON_STACK_DURING_CONCURRENT_MARKING_IS_STRONGIFIED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
