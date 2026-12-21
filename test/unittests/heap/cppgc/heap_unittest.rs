// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-unittest.cc

use std::ptr;
use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AdditionalBytes, New_2, make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::heap::HeapOptions;
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_state::HeapState;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::begin;
use crate::lib::memory::{
    UniquePtrGCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest,
    UniquePtrGCHeapDeathTestLargeChainOfNewStatesPersistentTest,
    UniquePtrGCHeapDeathTestTerminateProhibitsAllocationTest, UniquePtrGCHeapTestAllocateWithAdditionalBytesTest,
    UniquePtrGCHeapTestAllocatedSizeDependOnAdditionalBytesTest,
    UniquePtrGCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest,
    UniquePtrGCHeapTestConservativeGCRetainsObjectOnStackTest, UniquePtrGCHeapTestEpochTest,
    UniquePtrGCHeapTestIsGarbageCollectionAllowedTest, UniquePtrGCHeapTestIsInAtomicPauseTest,
    UniquePtrGCHeapTestIsMarkingTest, UniquePtrGCHeapTestIsSweepingOnOwningThreadTest,
    UniquePtrGCHeapTestIsSweepingTest, UniquePtrGCHeapTestNoGarbageCollectionScopeTest,
    UniquePtrGCHeapTestObjectPayloadSizeTest, UniquePtrGCHeapTestPreciseGCReclaimsObjectOnStackTest,
    UniquePtrGCHeapTestTerminateClearsPersistentTest, UniquePtrGCHeapTestTerminateEmptyHeapTest,
    UniquePtrGCHeapTestTerminateInvokesDestructorTest, UniquePtrGCHeapTestTerminateReclaimsNewStateTest, allocator,
    default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::StrongMemberTag;
use crate::src::base::macros::round_up_usize;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::include::cppgc::allocation;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    make_garbage_collected_allocation_handle_i32, make_garbage_collected_allocation_handle_i32_2,
    make_garbage_collected_allocation_handle_i32_3, make_garbage_collected_allocation_handle_usize,
    make_garbage_collected_allocation_handle_usize_2, make_garbage_collected_allocation_handle_usize_3,
};
use crate::test_::unittests::copies::lib::algorithm::transform;
use crate::test_::unittests::copies::lib::iterator::{cbegin, cend};
use crate::test_::unittests::copies::lib::numeric::accumulate_usize;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_140_VALUE, SOURCE_LOCATION_IMPL_163_VALUE, SOURCE_LOCATION_IMPL_165_VALUE,
    SOURCE_LOCATION_IMPL_228_VALUE, SOURCE_LOCATION_IMPL_286_VALUE, SOURCE_LOCATION_IMPL_314_VALUE,
    SOURCE_LOCATION_IMPL_414_VALUE, SOURCE_LOCATION_IMPL_434_VALUE, SOURCE_LOCATION_IMPL_46_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_gc_heap_death_test, get_type_id_gc_heap_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_false_4, expect_false_5, expect_le_2, expect_lt, expect_true, expect_true_2, expect_true_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest {
    pub base: TestWithHeap,
}

rt::derives!(GCHeapTest, base: TestWithHeap);

impl GCHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn precise_gc(&self) {
        Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::precise_atomic_config());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTest),
    pub delete: unsafe fn(*mut GCHeapTest),
    pub set_up: unsafe fn(*mut GCHeapTest),
    pub tear_down: unsafe fn(*mut GCHeapTest),
    pub test_body: unsafe fn(*mut GCHeapTest),
    pub setup: unsafe fn(*mut GCHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestVtable {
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
pub struct GCHeapDeathTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapDeathTest, base: GCHeapTest);

impl GCHeapDeathTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_DEATH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestVtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTest),
    pub delete: unsafe fn(*mut GCHeapDeathTest),
    pub set_up: unsafe fn(*mut GCHeapDeathTest),
    pub tear_down: unsafe fn(*mut GCHeapDeathTest),
    pub test_body: unsafe fn(*mut GCHeapDeathTest),
    pub setup: unsafe fn(*mut GCHeapDeathTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapDeathTestVtable {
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
pub struct Foo {
    pub _empty: u8,
}

impl Foo {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALLCOUNT.p().m() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

rt::forward!(Foo as New_2: new() -> Self = Self::new);

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed<const SIZE: usize> {
    pub buf: [i8; SIZE],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestPreciseGCReclaimsObjectOnStackTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestPreciseGCReclaimsObjectOnStackTest, base: GCHeapTest);

impl GCHeapTestPreciseGCReclaimsObjectOnStackTest {
    pub unsafe fn test_body(&self) {
        let mut do_not_access: Ptr<Foo> = Ptr::null();
        rt::store_volatile(do_not_access.p(), make_garbage_collected::<Foo>(self.get_allocation_handle()));
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            65
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            67
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            69
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"PreciseGCReclaimsObjectOnStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 61)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 61), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 61), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestPreciseGCReclaimsObjectOnStackTest>(TestFactoryImpl::<GCHeapTestPreciseGCReclaimsObjectOnStackTest>::new_gc_heap_test_precise_gc_reclaims_object_on_stack_test())).0).release().cast())
    };
}

impl GCHeapTestPreciseGCReclaimsObjectOnStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_PRECISE_GC_RECLAIMS_OBJECT_ON_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestPreciseGCReclaimsObjectOnStackTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest),
    pub delete: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest),
    pub set_up: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest),
    pub tear_down: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest),
    pub test_body: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest),
    pub setup: unsafe fn(*mut GCHeapTestPreciseGCReclaimsObjectOnStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_PRECISE_GC_RECLAIMS_OBJECT_ON_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestPreciseGCReclaimsObjectOnStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestPreciseGCReclaimsObjectOnStackTestVtable {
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

pub unsafe fn conservative_gc_returning_object(heap: Ptr<heap::Heap>, object: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
    Heap::from_mut(heap).collect_garbage(GCConfig::conservative_atomic_config());
    object
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCRetainsObjectOnStackTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestConservativeGCRetainsObjectOnStackTest, base: GCHeapTest);

impl GCHeapTestConservativeGCRetainsObjectOnStackTest {
    pub unsafe fn test_body(&self) {
        let mut object: Ptr<Foo> = Ptr::null();
        rt::store_volatile(object.p(), make_garbage_collected::<Foo>(self.get_allocation_handle()));
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            85
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_foo(c"object".p(), c"ConservativeGCReturningObject(GetHeap(), object)".p(), object.p(), Ptr::to(&mut conservative_gc_returning_object(self.get_heap(), rt::load_volatile::<Ptr<Foo>>(object.p()).cast()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                        86,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            87
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            89
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            91
        );
    }
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_conservative_gc_retains_object_on_stack_test_test_info() {
    *GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCRetainsObjectOnStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 83), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestConservativeGCRetainsObjectOnStackTest>(TestFactoryImpl::<GCHeapTestConservativeGCRetainsObjectOnStackTest>::new_gc_heap_test_conservative_gc_retains_object_on_stack_test())).0).release().cast())
    };
}

impl GCHeapTestConservativeGCRetainsObjectOnStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCRetainsObjectOnStackTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest),
    pub delete: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest),
    pub set_up: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest),
    pub tear_down: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest),
    pub test_body: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest),
    pub setup: unsafe fn(*mut GCHeapTestConservativeGCRetainsObjectOnStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestConservativeGCRetainsObjectOnStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestConservativeGCRetainsObjectOnStackTestVtable {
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
pub struct GCedWithFinalizer {
    pub _empty: u8,
}

impl GCedWithFinalizer {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *DESTRUCTOR_COUNTER.p().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_COUNTER.p().m() = (*DESTRUCTOR_COUNTER.p()).wrapping_add(1); }
}

rt::forward!(GCedWithFinalizer as New_2: new() -> Self = Self::new);

pub static DESTRUCTOR_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectGCDuringCtor {
    pub data: [i8; LargeObjectGCDuringCtor::DATA_SIZE],
    pub child: BasicMember<GCedWithFinalizer, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl LargeObjectGCDuringCtor {
    pub const DATA_SIZE: usize = LARGE_OBJECT_SIZE_THRESHOLD + 1;

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<heap::Heap>) {
        self.child.construct(make_garbage_collected::<GCedWithFinalizer>(heap.get_allocation_handle()));
        Heap::from_mut(heap).collect_garbage(GCConfig::conservative_atomic_config());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.child.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest, base: GCHeapTest);

impl GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    pub unsafe fn test_body(&self) {
        *DESTRUCTOR_COUNTER.p().m() = 0;
        make_garbage_collected_4::<LargeObjectGCDuringCtor, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut self.get_heap()),
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            DESTRUCTOR_COUNTER.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithFinalizer::destructor_counter",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            131
        );
    }
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_conservative_gc_from_large_object_ctor_finds_object_test_test_info() {
    *GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCFromLargeObjectCtorFindsObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 127), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest>(TestFactoryImpl::<GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest>::new_gc_heap_test_conservative_gc_from_large_object_ctor_finds_object_test())).0).release().cast())
    };
}

impl GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest),
    pub delete: unsafe fn(*mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest),
    pub set_up: unsafe fn(*mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest),
    pub tear_down: unsafe fn(*mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest),
    pub test_body: unsafe fn(*mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest),
    pub setup: unsafe fn(
        *mut GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTestVtable {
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
pub struct GCHeapTestObjectPayloadSizeTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestObjectPayloadSizeTest, base: GCHeapTest);

impl GCHeapTestObjectPayloadSizeTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Heap::from_mut(self.get_heap()).object_payload_size()),
            u32,
            usize,
            c"0u",
            c"Heap::From(GetHeap())->ObjectPayloadSize()",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            139
        );
        {
            rt::object!(
                no_gc = NoGarbageCollectionScope::construct(Heap::from_mut(self.get_heap()).base_heap_handle.p())
            );
            for _ in 0..NUMBER_OF_OBJECTS_PER_ARENA {
                make_garbage_collected::<GCed<1>>(self.get_allocation_handle());
                make_garbage_collected::<GCed<32>>(self.get_allocation_handle());
                make_garbage_collected::<GCed<64>>(self.get_allocation_handle());
                make_garbage_collected::<GCed<128>>(self.get_allocation_handle());
                make_garbage_collected::<GCed<131072>>(self.get_allocation_handle());
            }
            rt::local!(aligned_object_sizes, [usize; rt::len(OBJECT_SIZES.p())]);
            transform(cbegin(OBJECT_SIZES.p()), cend(OBJECT_SIZES.p()), begin(aligned_object_sizes), |size: usize| {
                round_up_usize(size, ALLOCATION_GRANULARITY as isize)
            });
            let expected_size = accumulate_usize(
                cbegin(aligned_object_sizes),
                cend(aligned_object_sizes),
                0,
                move |acc: usize, size: usize| acc.wrapping_add(NUMBER_OF_OBJECTS_PER_ARENA.wrapping_mul(size)),
            ) as usize;
            // TODO(chromium:1056170): Change to EXPECT_EQ when proper sweeping is
            // implemented.
            expect_le_2!(
                expected_size.p(),
                Ptr::to(&mut Heap::from_mut(self.get_heap()).object_payload_size()),
                c"expected_size",
                c"Heap::From(GetHeap())->ObjectPayloadSize()",
                c"../../test/unittests/heap/cppgc/heap-unittest.cc",
                164
            );
        }
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut Heap::from_mut(self.get_heap()).object_payload_size()),
            u32,
            usize,
            c"0u",
            c"Heap::From(GetHeap())->ObjectPayloadSize()",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            168
        );
    }
}

pub static GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_object_payload_size_test_test_info() {
    *GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ObjectPayloadSize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    134,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                134,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                134,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestObjectPayloadSizeTest>(
                    TestFactoryImpl::<GCHeapTestObjectPayloadSizeTest>::new_gc_heap_test_object_payload_size_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const NUMBER_OF_OBJECTS_PER_ARENA: usize = 16;

pub static OBJECT_SIZES: rt::Const<[usize; 5]> = rt::Const::new([1, 32, 64, 128, 2 * LARGE_OBJECT_SIZE_THRESHOLD]);

impl GCHeapTestObjectPayloadSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestObjectPayloadSizeTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest),
    pub delete: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest),
    pub set_up: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest),
    pub tear_down: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest),
    pub test_body: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest),
    pub setup: unsafe fn(*mut GCHeapTestObjectPayloadSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestObjectPayloadSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestObjectPayloadSizeTestVtable {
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
pub struct GCHeapTestAllocateWithAdditionalBytesTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestAllocateWithAdditionalBytesTest, base: GCHeapTest);

impl GCHeapTestAllocateWithAdditionalBytesTest {
    pub unsafe fn test_body(&self) {
        {
            let object = make_garbage_collected::<Foo>(self.get_allocation_handle());
            expect_le_2!(
                BASE_SIZE_STATIC.p(),
                Ptr::to(
                    &mut HeapObjectHeader::from_object_mut(object.cast())
                        .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
                ),
                c"kBaseSize",
                c"HeapObjectHeader::FromObject(object).AllocatedSize()",
                c"../../test/unittests/heap/cppgc/heap-unittest.cc",
                176
            );
        }
        {
            let object = allocation::make_garbage_collected(
                self.get_allocation_handle(),
                AdditionalBytes::new(ADDITIONAL_BYTES as u32),
            );
            expect_le_2!(
                Ptr::to(&mut (size_of::<HeapObjectHeader>() + size_of::<Foo>() + 10 * ALLOCATION_GRANULARITY)),
                Ptr::to(
                    &mut HeapObjectHeader::from_object_mut(object.cast())
                        .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
                ),
                c"kBaseSize + kAdditionalBytes",
                c"HeapObjectHeader::FromObject(object).AllocatedSize()",
                c"../../test/unittests/heap/cppgc/heap-unittest.cc",
                182
            );
        }
        let object = allocation::make_garbage_collected(
            self.get_allocation_handle(),
            AdditionalBytes::new((10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY)) as u32),
        );
        expect_le_2!(
            Ptr::to(
                &mut (size_of::<HeapObjectHeader>()
                    + size_of::<Foo>()
                    + 10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY))
            ),
            Ptr::to(
                &mut HeapObjectHeader::from_object_mut(object.cast())
                    .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
            ),
            c"kBaseSize + kAdditionalBytes * kAdditionalBytes",
            c"HeapObjectHeader::FromObject(object).AllocatedSize()",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            189
        );
    }
}

pub static GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_allocate_with_additional_bytes_test_test_info() {
    *GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateWithAdditionalBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 171)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 171), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 171), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestAllocateWithAdditionalBytesTest>(TestFactoryImpl::<GCHeapTestAllocateWithAdditionalBytesTest>::new_gc_heap_test_allocate_with_additional_bytes_test())).0).release().cast())
    };
}

pub const BASE_SIZE: usize = size_of::<HeapObjectHeader>() + size_of::<Foo>();

pub static BASE_SIZE_STATIC: rt::Const<usize> = rt::Const::new(BASE_SIZE);

pub const ADDITIONAL_BYTES: usize = 10 * ALLOCATION_GRANULARITY;

impl GCHeapTestAllocateWithAdditionalBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestAllocateWithAdditionalBytesTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest),
    pub delete: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest),
    pub set_up: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest),
    pub tear_down: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest),
    pub test_body: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest),
    pub setup: unsafe fn(*mut GCHeapTestAllocateWithAdditionalBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestAllocateWithAdditionalBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestAllocateWithAdditionalBytesTestVtable {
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
pub struct GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestAllocatedSizeDependOnAdditionalBytesTest, base: GCHeapTest);

impl GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<Foo>(self.get_allocation_handle());
        let object_with_bytes = allocation::make_garbage_collected(
            self.get_allocation_handle(),
            AdditionalBytes::new(TEST_BODY_ADDITIONAL_BYTES as u32),
        );
        let object_with_more_bytes = allocation::make_garbage_collected(
            self.get_allocation_handle(),
            AdditionalBytes::new((10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY)) as u32),
        );
        expect_lt!(
            Ptr::to(
                &mut HeapObjectHeader::from_object_mut(object.cast())
                    .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
            ),
            Ptr::to(
                &mut HeapObjectHeader::from_object_mut(object_with_bytes.cast())
                    .allocated_size::<{ AccessMode::NonAtomic as u8 }>()
            ),
            c"HeapObjectHeader::FromObject(object).AllocatedSize()",
            c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            202
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_usize(c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()".p(), c"HeapObjectHeader::FromObject(object_with_more_bytes).AllocatedSize()".p(), Ptr::to(&mut HeapObjectHeader::from_object_mut(object_with_bytes.cast()).allocated_size::<{ AccessMode::NonAtomic as u8 }>()), Ptr::to(&mut HeapObjectHeader::from_object_mut(object_with_more_bytes.cast()).allocated_size::<{ AccessMode::NonAtomic as u8 }>())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                    205,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_allocated_size_depend_on_additional_bytes_test_test_info() {
    *GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedSizeDependOnAdditionalBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 193), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestAllocatedSizeDependOnAdditionalBytesTest>(TestFactoryImpl::<GCHeapTestAllocatedSizeDependOnAdditionalBytesTest>::new_gc_heap_test_allocated_size_depend_on_additional_bytes_test())).0).release().cast())
    };
}

pub const TEST_BODY_ADDITIONAL_BYTES: usize = 10 * ALLOCATION_GRANULARITY;

impl GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestAllocatedSizeDependOnAdditionalBytesTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest),
    pub delete: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest),
    pub set_up: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest),
    pub tear_down: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest),
    pub test_body: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest),
    pub setup: unsafe fn(*mut GCHeapTestAllocatedSizeDependOnAdditionalBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestAllocatedSizeDependOnAdditionalBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestAllocatedSizeDependOnAdditionalBytesTestVtable {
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
pub struct GCHeapTestEpochTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestEpochTest, base: GCHeapTest);

impl GCHeapTestEpochTest {
    pub unsafe fn test_body(&self) {
        let epoch_before = Heap::from_mut(self.get_heap()).epoch();
        self.precise_gc();
        let epoch_after_gc = Heap::from_mut(self.get_heap()).epoch();
        expect_eq_2!(
            epoch_after_gc.p(),
            Ptr::to(&mut epoch_before.wrapping_add(1)),
            usize,
            usize,
            c"epoch_after_gc",
            c"epoch_before + 1",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            212
        );
    }
}

pub static GC_HEAP_TEST_EPOCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_epoch_test_test_info() {
    *GC_HEAP_TEST_EPOCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Epoch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    208,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                208,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                208,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestEpochTest>(
                    TestFactoryImpl::<GCHeapTestEpochTest>::new_gc_heap_test_epoch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCHeapTestEpochTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_EPOCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestEpochTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestEpochTest),
    pub delete: unsafe fn(*mut GCHeapTestEpochTest),
    pub set_up: unsafe fn(*mut GCHeapTestEpochTest),
    pub tear_down: unsafe fn(*mut GCHeapTestEpochTest),
    pub test_body: unsafe fn(*mut GCHeapTestEpochTest),
    pub setup: unsafe fn(*mut GCHeapTestEpochTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_EPOCH_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapTestEpochTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCHeapTestEpochTestVtable {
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
pub struct GCHeapTestNoGarbageCollectionScopeTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestNoGarbageCollectionScopeTest, base: GCHeapTest);

impl GCHeapTestNoGarbageCollectionScopeTest {
    pub unsafe fn test_body(&self) {
        let epoch_before = Heap::from_mut(self.get_heap()).epoch();
        {
            rt::object!(scope = NoGarbageCollectionScope::construct(self.get_heap().get_heap_handle()));
            self.precise_gc();
        }
        let epoch_after_gc = Heap::from_mut(self.get_heap()).epoch();
        expect_eq_2!(
            epoch_after_gc.p(),
            epoch_before.p(),
            usize,
            usize,
            c"epoch_after_gc",
            c"epoch_before",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            222
        );
    }
}

pub static GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_no_garbage_collection_scope_test_test_info() {
    *GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoGarbageCollectionScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 215)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 215), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 215), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestNoGarbageCollectionScopeTest>(TestFactoryImpl::<GCHeapTestNoGarbageCollectionScopeTest>::new_gc_heap_test_no_garbage_collection_scope_test())).0).release().cast())
    };
}

impl GCHeapTestNoGarbageCollectionScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestNoGarbageCollectionScopeTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest),
    pub delete: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest),
    pub set_up: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest),
    pub tear_down: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest),
    pub test_body: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest),
    pub setup: unsafe fn(*mut GCHeapTestNoGarbageCollectionScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestNoGarbageCollectionScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestNoGarbageCollectionScopeTestVtable {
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
pub struct GCHeapTestIsGarbageCollectionAllowedTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestIsGarbageCollectionAllowedTest, base: GCHeapTest);

impl GCHeapTestIsGarbageCollectionAllowedTest {
    pub unsafe fn test_body(&self) {
        expect_true!(
            DisallowGarbageCollectionScope::is_garbage_collection_allowed(self.get_heap().get_heap_handle()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())",
            228
        );
        rt::object!(
            disallow_gc =
                DisallowGarbageCollectionScope::construct(Heap::from_mut(self.get_heap()).base_heap_handle.p())
        );
        expect_false_2!(
            DisallowGarbageCollectionScope::is_garbage_collection_allowed(self.get_heap().get_heap_handle()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())",
            233
        );
    }
}

pub static GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_garbage_collection_allowed_test_test_info() {
    *GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsGarbageCollectionAllowed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 225), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestIsGarbageCollectionAllowedTest>(TestFactoryImpl::<GCHeapTestIsGarbageCollectionAllowedTest>::new_gc_heap_test_is_garbage_collection_allowed_test())).0).release().cast())
    };
}

impl GCHeapTestIsGarbageCollectionAllowedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsGarbageCollectionAllowedTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest),
    pub delete: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest),
    pub set_up: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest),
    pub tear_down: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest),
    pub test_body: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest),
    pub setup: unsafe fn(*mut GCHeapTestIsGarbageCollectionAllowedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestIsGarbageCollectionAllowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestIsGarbageCollectionAllowedTestVtable {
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
pub struct GCHeapTestIsMarkingTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestIsMarkingTest, base: GCHeapTest);

impl GCHeapTestIsMarkingTest {
    pub unsafe fn test_body(&self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from_mut(self.get_heap());
        expect_false!(
            HeapState::is_marking(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsMarking(*heap)",
            241
        );
        heap.start_incremental_garbage_collection(config);
        expect_true!(
            HeapState::is_marking(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsMarking(*heap)",
            243
        );
        heap.finalize_incremental_garbage_collection_if_running(config);
        expect_false!(
            HeapState::is_marking(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsMarking(*heap)",
            245
        );
        heap.as_base_mut().sweeper_mut().finish_if_running();
        expect_false_2!(
            HeapState::is_marking(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsMarking(*heap)",
            247
        );
    }
}

pub static GC_HEAP_TEST_IS_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_marking_test_test_info() {
    *GC_HEAP_TEST_IS_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsMarking".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    237,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                237,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                237,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestIsMarkingTest>(TestFactoryImpl::<
                    GCHeapTestIsMarkingTest,
                >::new_gc_heap_test_is_marking_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCHeapTestIsMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_IS_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsMarkingTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestIsMarkingTest),
    pub delete: unsafe fn(*mut GCHeapTestIsMarkingTest),
    pub set_up: unsafe fn(*mut GCHeapTestIsMarkingTest),
    pub tear_down: unsafe fn(*mut GCHeapTestIsMarkingTest),
    pub test_body: unsafe fn(*mut GCHeapTestIsMarkingTest),
    pub setup: unsafe fn(*mut GCHeapTestIsMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_IS_MARKING_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapTestIsMarkingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCHeapTestIsMarkingTestVtable {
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
pub struct GCHeapTestIsSweepingTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestIsSweepingTest, base: GCHeapTest);

impl GCHeapTestIsSweepingTest {
    pub unsafe fn test_body(&self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from_mut(self.get_heap());
        expect_false!(
            HeapState::is_sweeping(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweeping(*heap)",
            254
        );
        heap.start_incremental_garbage_collection(config);
        expect_false!(
            HeapState::is_sweeping(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweeping(*heap)",
            256
        );
        heap.finalize_incremental_garbage_collection_if_running(config);
        expect_true!(
            HeapState::is_sweeping(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweeping(*heap)",
            258
        );
        heap.as_base_mut().sweeper_mut().finish_if_running();
        expect_false_2!(
            HeapState::is_sweeping(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweeping(*heap)",
            260
        );
    }
}

pub static GC_HEAP_TEST_IS_SWEEPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_sweeping_test_test_info() {
    *GC_HEAP_TEST_IS_SWEEPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsSweeping".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    250,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                250,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                250,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestIsSweepingTest>(TestFactoryImpl::<
                    GCHeapTestIsSweepingTest,
                >::new_gc_heap_test_is_sweeping_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCHeapTestIsSweepingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_IS_SWEEPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsSweepingTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestIsSweepingTest),
    pub delete: unsafe fn(*mut GCHeapTestIsSweepingTest),
    pub set_up: unsafe fn(*mut GCHeapTestIsSweepingTest),
    pub tear_down: unsafe fn(*mut GCHeapTestIsSweepingTest),
    pub test_body: unsafe fn(*mut GCHeapTestIsSweepingTest),
    pub setup: unsafe fn(*mut GCHeapTestIsSweepingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_IS_SWEEPING_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapTestIsSweepingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCHeapTestIsSweepingTestVtable {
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
pub struct GCedExpectSweepingOnOwningThread {
    pub heap_handle: Ptr<HeapHandle>,
}

impl GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn new(heap_handle: Ptr<HeapHandle>) -> Self { Self { heap_handle } }

    #[inline]
    pub unsafe fn destroy(&self) {
        expect_true_2!(
            HeapState::is_sweeping_on_owning_thread(self.heap_handle),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweepingOnOwningThread(heap_handle_)",
            271
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsSweepingOnOwningThreadTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestIsSweepingOnOwningThreadTest, base: GCHeapTest);

impl GCHeapTestIsSweepingOnOwningThreadTest {
    pub unsafe fn test_body(&self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from_mut(self.get_heap());
        make_garbage_collected_4::<GCedExpectSweepingOnOwningThread, _, _>(
            rt::base_after!(heap, HeapBase, heap::Heap).get_allocation_handle(),
            heap,
        );
        expect_false!(
            HeapState::is_sweeping_on_owning_thread(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweepingOnOwningThread(*heap)",
            288
        );
        heap.start_incremental_garbage_collection(config);
        expect_false!(
            HeapState::is_sweeping_on_owning_thread(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweepingOnOwningThread(*heap)",
            290
        );
        heap.finalize_incremental_garbage_collection_if_running(config);
        expect_false!(
            HeapState::is_sweeping_on_owning_thread(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweepingOnOwningThread(*heap)",
            292
        );
        heap.as_base_mut().sweeper_mut().finish_if_running();
        expect_false_2!(
            HeapState::is_sweeping_on_owning_thread(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsSweepingOnOwningThread(*heap)",
            294
        );
    }
}

pub static GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_sweeping_on_owning_thread_test_test_info() {
    *GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsSweepingOnOwningThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 282)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 282), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 282), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestIsSweepingOnOwningThreadTest>(TestFactoryImpl::<GCHeapTestIsSweepingOnOwningThreadTest>::new_gc_heap_test_is_sweeping_on_owning_thread_test())).0).release().cast())
    };
}

impl GCHeapTestIsSweepingOnOwningThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsSweepingOnOwningThreadTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest),
    pub delete: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest),
    pub set_up: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest),
    pub tear_down: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest),
    pub test_body: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest),
    pub setup: unsafe fn(*mut GCHeapTestIsSweepingOnOwningThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestIsSweepingOnOwningThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestIsSweepingOnOwningThreadTestVtable {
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
pub struct ExpectAtomicPause {
    pub handle: Ptr<HeapHandle>,
}

impl ExpectAtomicPause {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct(&self, handle: Ptr<HeapHandle>) {
        self.handle
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
        self.m().handle = handle;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        expect_true_2!(
            HeapState::is_in_atomic_pause(self.handle),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(handle_)",
            305
        );
    }

    #[inline]
    pub unsafe fn pre_finalizer(&self) {
        expect_true_2!(
            HeapState::is_in_atomic_pause(self.handle),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(handle_)",
            308
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsInAtomicPauseTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestIsInAtomicPauseTest, base: GCHeapTest);

impl GCHeapTestIsInAtomicPauseTest {
    pub unsafe fn test_body(&self) {
        let config = GCConfig::precise_incremental_config();
        let heap = Heap::from_mut(self.get_heap());
        make_garbage_collected_4::<ExpectAtomicPause, _, _>(heap.object_allocator().cast(), heap);
        expect_false!(
            HeapState::is_in_atomic_pause(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(*heap)",
            322
        );
        heap.start_incremental_garbage_collection(config);
        expect_false!(
            HeapState::is_in_atomic_pause(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(*heap)",
            324
        );
        heap.finalize_incremental_garbage_collection_if_running(config);
        expect_false!(
            HeapState::is_in_atomic_pause(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(*heap)",
            326
        );
        heap.as_base_mut().sweeper_mut().finish_if_running();
        expect_false_2!(
            HeapState::is_in_atomic_pause(heap.base_heap_handle.p()),
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            c"subtle::HeapState::IsInAtomicPause(*heap)",
            328
        );
    }
}

pub static GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_in_atomic_pause_test_test_info() {
    *GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsInAtomicPause".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    318,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                318,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                318,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestIsInAtomicPauseTest>(
                    TestFactoryImpl::<GCHeapTestIsInAtomicPauseTest>::new_gc_heap_test_is_in_atomic_pause_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCHeapTestIsInAtomicPauseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsInAtomicPauseTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest),
    pub delete: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest),
    pub set_up: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest),
    pub tear_down: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest),
    pub test_body: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest),
    pub setup: unsafe fn(*mut GCHeapTestIsInAtomicPauseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_VTABLE: rt::Const<(rt::VTable<GCHeapTestIsInAtomicPauseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GCHeapTestIsInAtomicPauseTestVtable {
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
pub struct GCHeapTestTerminateEmptyHeapTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestTerminateEmptyHeapTest, base: GCHeapTest);

impl GCHeapTestTerminateEmptyHeapTest {
    pub unsafe fn test_body(&self) { Heap::from_mut(self.get_heap()).terminate(); }
}

pub static GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_empty_heap_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TerminateEmptyHeap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    331,
                ))
                .0,
            ),
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                331,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(),
                331,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestTerminateEmptyHeapTest>(
                    TestFactoryImpl::<GCHeapTestTerminateEmptyHeapTest>::new_gc_heap_test_terminate_empty_heap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCHeapTestTerminateEmptyHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateEmptyHeapTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest),
    pub delete: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest),
    pub set_up: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest),
    pub tear_down: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest),
    pub test_body: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest),
    pub setup: unsafe fn(*mut GCHeapTestTerminateEmptyHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestTerminateEmptyHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestTerminateEmptyHeapTestVtable {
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
pub struct GCHeapTestTerminateClearsPersistentTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestTerminateClearsPersistentTest, base: GCHeapTest);

impl GCHeapTestTerminateClearsPersistentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            foo = BasicPersistent::<Foo, StrongPersistentPolicy>::construct_foo(
                make_garbage_collected::<Foo>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_46_VALUE.p() })
            )
        );
        expect_true_3!(foo.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"foo.Get()", 335);
        Heap::from_mut(self.get_heap()).terminate();
        expect_false_5!(foo.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"foo.Get()", 337);
    }
}

pub static GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_clears_persistent_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateClearsPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 333), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestTerminateClearsPersistentTest>(TestFactoryImpl::<GCHeapTestTerminateClearsPersistentTest>::new_gc_heap_test_terminate_clears_persistent_test())).0).release().cast())
    };
}

impl GCHeapTestTerminateClearsPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateClearsPersistentTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest),
    pub delete: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest),
    pub set_up: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest),
    pub tear_down: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest),
    pub test_body: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest),
    pub setup: unsafe fn(*mut GCHeapTestTerminateClearsPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestTerminateClearsPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestTerminateClearsPersistentTestVtable {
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
pub struct GCHeapTestTerminateInvokesDestructorTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestTerminateInvokesDestructorTest, base: GCHeapTest);

impl GCHeapTestTerminateInvokesDestructorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            foo = BasicPersistent::<Foo, StrongPersistentPolicy>::construct_foo(
                make_garbage_collected::<Foo>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_286_VALUE.p() })
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            342
        );
        Heap::from_mut(self.get_heap()).terminate();
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Foo::destructor_callcount",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            344
        );
    }
}

pub static GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_invokes_destructor_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateInvokesDestructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 340)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 340), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 340), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestTerminateInvokesDestructorTest>(TestFactoryImpl::<GCHeapTestTerminateInvokesDestructorTest>::new_gc_heap_test_terminate_invokes_destructor_test())).0).release().cast())
    };
}

impl GCHeapTestTerminateInvokesDestructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateInvokesDestructorTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest),
    pub delete: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest),
    pub set_up: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest),
    pub tear_down: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest),
    pub test_body: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest),
    pub setup: unsafe fn(*mut GCHeapTestTerminateInvokesDestructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestTerminateInvokesDestructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestTerminateInvokesDestructorTestVtable {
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
pub struct Cloner {
    pub handle: Ptr<AllocationHandle>,
    pub count: usize,
}

impl Cloner {
    #[inline]
    pub unsafe fn new(handle: Ptr<AllocationHandle>, count: usize) -> Self { Self { handle, count } }

    #[inline]
    pub unsafe fn destroy_persistent(&self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<Cloner, StrongPersistentPolicy>(
                        NEW_INSTANCE_PERSISTENT.p()
                    ),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/heap-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"new_instance_".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        358,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        *DESTRUCTOR_COUNT_PERSISTENT.p().m() = (*DESTRUCTOR_COUNT_PERSISTENT.p()).wrapping_add(1);
        if self.count != 0 {
            NEW_INSTANCE_PERSISTENT.p().assign_2(make_garbage_collected_allocation_handle::<Cloner, _, _, _, _>(
                self.handle,
                self.handle,
                Ptr::to(&mut self.count.wrapping_sub(1)),
            ));
        }
    }

    #[inline]
    pub unsafe fn destroy_weak_persistent(&self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<Cloner, WeakPersistentPolicy>(
                        NEW_INSTANCE_WEAK_PERSISTENT.p()
                    ),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/heap-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"new_instance_".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        358,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        *DESTRUCTOR_COUNT_WEAK_PERSISTENT.p().m() = (*DESTRUCTOR_COUNT_WEAK_PERSISTENT.p()).wrapping_add(1);
        if self.count != 0 {
            NEW_INSTANCE_WEAK_PERSISTENT.p().assign_2(make_garbage_collected_allocation_handle_usize(
                self.handle,
                self.handle,
                Ptr::to(&mut self.count.wrapping_sub(1)),
            ));
        }
    }

    #[inline]
    pub unsafe fn destroy_cross_thread_persistent(&self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_basic_cross_thread_persistent::<
                        Cloner,
                        StrongCrossThreadPersistentPolicy,
                    >(NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p()),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/heap-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"new_instance_".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        358,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p().m() =
            (*DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p()).wrapping_add(1);
        if self.count != 0 {
            NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p().assign_ptr(make_garbage_collected_allocation_handle_usize_2(
                self.handle,
                self.handle,
                Ptr::to(&mut self.count.wrapping_sub(1)),
            ));
        }
    }

    #[inline]
    pub unsafe fn destroy_weak_cross_thread_persistent(&self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_basic_cross_thread_persistent::<
                        Cloner,
                        WeakCrossThreadPersistentPolicy,
                    >(NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p()),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/heap-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"new_instance_".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        358,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        *DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p().m() =
            (*DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p()).wrapping_add(1);
        if self.count != 0 {
            NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p().assign_ptr(make_garbage_collected_allocation_handle_usize_3(
                self.handle,
                self.handle,
                Ptr::to(&mut self.count.wrapping_sub(1)),
            ));
        }
    }
}

pub static NEW_INSTANCE_PERSISTENT: rt::Global<BasicPersistent<Cloner, StrongPersistentPolicy>> = rt::Global::zeroed();

pub unsafe fn start_new_instance_persistent() {
    *NEW_INSTANCE_PERSISTENT.p().m() =
        BasicPersistent::<Cloner, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
            __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p(),
        }));
    rt::at_exit!(NEW_INSTANCE_PERSISTENT.p());
}

pub static NEW_INSTANCE_WEAK_PERSISTENT: rt::Global<BasicPersistent<Cloner, WeakPersistentPolicy>> =
    rt::Global::zeroed();

pub unsafe fn start_new_instance_weak_persistent() {
    *NEW_INSTANCE_WEAK_PERSISTENT.p().m() =
        BasicPersistent::<Cloner, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
            __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p(),
        }));
    rt::at_exit!(NEW_INSTANCE_WEAK_PERSISTENT.p());
}

pub static NEW_INSTANCE_CROSS_THREAD_PERSISTENT: rt::Global<
    BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
> = rt::Global::zeroed();

pub unsafe fn start_new_instance_cross_thread_persistent() {
    *NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p().m() =
        BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() },
        ));
    rt::at_exit!(NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p());
}

pub static NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT: rt::Global<
    BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
> = rt::Global::zeroed();

pub unsafe fn start_new_instance_weak_cross_thread_persistent() {
    *NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p().m() =
        BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() },
        ));
    rt::at_exit!(NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p());
}

pub static DESTRUCTOR_COUNT_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_WEAK_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub unsafe fn terminate_reclaims_new_state_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(platform.p());
    rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = {
        let a = shared_ptr::new_copy(platform);
        rt::object!(t = HeapOptions::default());
        heap::Heap::create(a, t)
    });
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_persistent(
            make_garbage_collected_allocation_handle::<Cloner, Ptr<AllocationHandle>, i32, _, _>(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_434_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 391);
    Heap::from_mut(heap.get()).terminate();
    expect_false_4!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 393);
    expect_eq_2!(
        Ptr::to(&mut 2),
        DESTRUCTOR_COUNT_PERSISTENT.p(),
        u32,
        usize,
        c"2u",
        c"ClonerImpl::destructor_count",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        394
    );
}

pub unsafe fn terminate_reclaims_new_state_weak_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(platform.p());
    rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = {
        let a = shared_ptr::new_copy(platform);
        rt::object!(t = HeapOptions::default());
        heap::Heap::create(a, t)
    });
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_weak_persistent(
            make_garbage_collected_allocation_handle_i32(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_228_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_WEAK_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 391);
    Heap::from_mut(heap.get()).terminate();
    expect_false_4!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 393);
    expect_eq_2!(
        Ptr::to(&mut 2),
        DESTRUCTOR_COUNT_WEAK_PERSISTENT.p(),
        u32,
        usize,
        c"2u",
        c"ClonerImpl::destructor_count",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        394
    );
}

pub unsafe fn terminate_reclaims_new_state_cross_thread_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(platform.p());
    rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = {
        let a = shared_ptr::new_copy(platform);
        rt::object!(t = HeapOptions::default());
        heap::Heap::create(a, t)
    });
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_cross_thread_persistent(
            make_garbage_collected_allocation_handle_i32_2(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_414_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 391);
    Heap::from_mut(heap.get()).terminate();
    expect_false_4!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 393);
    expect_eq_2!(
        Ptr::to(&mut 2),
        DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p(),
        u32,
        usize,
        c"2u",
        c"ClonerImpl::destructor_count",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        394
    );
}

pub unsafe fn terminate_reclaims_new_state_weak_cross_thread_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(platform.p());
    rt::scoped!(unique_ptr<heap::Heap, default_delete<heap::Heap>>, heap = {
        let a = shared_ptr::new_copy(platform);
        rt::object!(t = HeapOptions::default());
        heap::Heap::create(a, t)
    });
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_weak_cross_thread_persistent(
            make_garbage_collected_allocation_handle_i32_3(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_314_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 391);
    Heap::from_mut(heap.get()).terminate();
    expect_false_4!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 393);
    expect_eq_2!(
        Ptr::to(&mut 2),
        DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p(),
        u32,
        usize,
        c"2u",
        c"ClonerImpl::destructor_count",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        394
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateReclaimsNewStateTest {
    pub base: GCHeapTest,
}

rt::derives!(GCHeapTestTerminateReclaimsNewStateTest, base: GCHeapTest);

impl GCHeapTestTerminateReclaimsNewStateTest {
    pub unsafe fn test_body(&self) {
        terminate_reclaims_new_state_persistent(shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(self.get_platform_handle()).0,
        )));
        terminate_reclaims_new_state_weak_persistent(shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(self.get_platform_handle()).0,
        )));
        terminate_reclaims_new_state_cross_thread_persistent(shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(self.get_platform_handle()).0,
        )));
        terminate_reclaims_new_state_weak_cross_thread_persistent(shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(self.get_platform_handle()).0,
        )));
    }
}

pub static GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_reclaims_new_state_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateReclaimsNewState".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 397)).0), get_type_id_gc_heap_test(), SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 397), SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 397), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapTestTerminateReclaimsNewStateTest>(TestFactoryImpl::<GCHeapTestTerminateReclaimsNewStateTest>::new_gc_heap_test_terminate_reclaims_new_state_test())).0).release().cast())
    };
}

impl GCHeapTestTerminateReclaimsNewStateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateReclaimsNewStateTestVtable {
    pub destroy: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest),
    pub delete: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest),
    pub set_up: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest),
    pub tear_down: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest),
    pub test_body: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest),
    pub setup: unsafe fn(*mut GCHeapTestTerminateReclaimsNewStateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapTestTerminateReclaimsNewStateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapTestTerminateReclaimsNewStateTestVtable {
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
pub struct GCHeapDeathTestTerminateProhibitsAllocationTest {
    pub base: GCHeapDeathTest,
}

rt::derives!(GCHeapDeathTestTerminateProhibitsAllocationTest, base: GCHeapDeathTest);

impl GCHeapDeathTestTerminateProhibitsAllocationTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        Heap::from_mut(self.get_heap()).terminate();
        expect_death_if_supported!(
            make_garbage_collected::<Foo>(self.get_allocation_handle()),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"MakeGarbageCollected<Foo>(GetAllocationHandle())",
            c"../../test/unittests/heap/cppgc/heap-unittest.cc",
            409
        );
    }
}

pub static GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_terminate_prohibits_allocation_test_test_info() {
    *GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateProhibitsAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 406)).0), get_type_id_gc_heap_death_test(), SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 406), SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 406), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapDeathTestTerminateProhibitsAllocationTest>(TestFactoryImpl::<GCHeapDeathTestTerminateProhibitsAllocationTest>::new_gc_heap_death_test_terminate_prohibits_allocation_test())).0).release().cast())
    };
}

impl GCHeapDeathTestTerminateProhibitsAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapDeathTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestTerminateProhibitsAllocationTestVtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest),
    pub delete: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest),
    pub set_up: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest),
    pub tear_down: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest),
    pub test_body: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest),
    pub setup: unsafe fn(*mut GCHeapDeathTestTerminateProhibitsAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTestTerminateProhibitsAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapDeathTestTerminateProhibitsAllocationTestVtable {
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

pub unsafe fn large_chain_of_new_states_persistent(heap: Ptr<heap::Heap>) {
    let mut jump: i32 = 0;
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_persistent(
            make_garbage_collected_allocation_handle::<Cloner, Ptr<AllocationHandle>, i32, _, _>(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1000)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_163_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 418);
    // terminate() requires destructors to stop creating new state within a few
    // garbage collections.
    expect_death_if_supported!(
        Heap::from_mut(heap).terminate(),
        Ptr::new(rt::EMPTY.as_ptr()),
        jump,
        c"Heap::From(&heap)->Terminate()",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        421
    );
}

pub unsafe fn large_chain_of_new_states_cross_thread_persistent(heap: Ptr<heap::Heap>) {
    let mut jump: i32 = 0;
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_cross_thread_persistent(
            make_garbage_collected_allocation_handle_i32_2(
                heap.get_allocation_handle(),
                heap.get_allocation_handle(),
                Ptr::to(&mut 1000)
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_140_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p().m() = 0;
    expect_true_3!(cloner.get(), c"../../test/unittests/heap/cppgc/heap-unittest.cc", c"cloner.Get()", 418);
    // terminate() requires destructors to stop creating new state within a few
    // garbage collections.
    expect_death_if_supported!(
        Heap::from_mut(heap).terminate(),
        Ptr::new(rt::EMPTY.as_ptr()),
        jump,
        c"Heap::From(&heap)->Terminate()",
        c"../../test/unittests/heap/cppgc/heap-unittest.cc",
        421
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    pub base: GCHeapDeathTest,
}

rt::derives!(GCHeapDeathTestLargeChainOfNewStatesPersistentTest, base: GCHeapDeathTest);

impl GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    pub unsafe fn test_body(&self) { large_chain_of_new_states_persistent(self.get_heap()); }
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_large_chain_of_new_states_persistent_test_test_info() {
    *GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeChainOfNewStatesPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 424)).0), get_type_id_gc_heap_death_test(), SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 424), SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 424), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapDeathTestLargeChainOfNewStatesPersistentTest>(TestFactoryImpl::<GCHeapDeathTestLargeChainOfNewStatesPersistentTest>::new_gc_heap_death_test_large_chain_of_new_states_persistent_test())).0).release().cast())
    };
}

impl GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapDeathTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestLargeChainOfNewStatesPersistentTestVtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest),
    pub delete: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest),
    pub set_up: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest),
    pub tear_down: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest),
    pub test_body: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest),
    pub setup: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTestLargeChainOfNewStatesPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapDeathTestLargeChainOfNewStatesPersistentTestVtable {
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
pub struct GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    pub base: GCHeapDeathTest,
}

rt::derives!(GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest, base: GCHeapDeathTest);

impl GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    pub unsafe fn test_body(&self) { large_chain_of_new_states_cross_thread_persistent(self.get_heap()); }
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_large_chain_of_new_states_cross_thread_persistent_test_test_info() {
    *GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCHeapDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeChainOfNewStatesCrossThreadPersistent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_gc_heap_death_test(), SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 428), SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest>(TestFactoryImpl::<GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest>::new_gc_heap_death_test_large_chain_of_new_states_cross_thread_persistent_test())).0).release().cast())
    };
}

impl GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GCHeapDeathTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GCHeapDeathTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTestVtable {
    pub destroy: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest),
    pub delete: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest),
    pub set_up: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest),
    pub tear_down: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest),
    pub test_body: unsafe fn(*mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest),
    pub setup: unsafe fn(
        *mut GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTestVtable {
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
