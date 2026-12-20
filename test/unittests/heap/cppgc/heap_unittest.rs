// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-unittest.cc

use crate::include::cppgc::heap;
use crate::include::cppgc::allocation::{
    AdditionalBytes, CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher128_3,
    MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed,
    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_2,
    MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed,
    MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed, make_garbage_collected_4, make_garbage_collected_5,
    make_garbage_collected_allocation_handle, make_garbage_collected_allocation_handle_4,
};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::heap::HeapOptions;
use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_state::HeapState;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMemberGCedWithFinalizer;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::transform;
use crate::lib::iterator::begin;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrGCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest,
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
    UniquePtrGCHeapTestTerminateInvokesDestructorTest, UniquePtrGCHeapTestTerminateReclaimsNewStateTest, UniquePtrHeap,
    allocator, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::base::macros::round_up_usize;
use crate::src::compiler::raw_machine_assembler::Call;
use crate::src::d8::d8_console::Construct;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    make_garbage_collected_cloner_i32, make_garbage_collected_cloner_i32_2, make_garbage_collected_cloner_i32_3,
    make_garbage_collected_cloner_usize, make_garbage_collected_cloner_usize_2, make_garbage_collected_cloner_usize_3,
    make_garbage_collected_expect_atomic_pause, make_garbage_collected_g_ced_expect_sweeping_on_owning_thread,
    make_garbage_collected_with_additional_bytes,
};
use crate::test_::unittests::copies::lib::iterator::{cbegin, cend};
use crate::test_::unittests::copies::lib::numeric::accumulate_usize;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_18_VALUE, SOURCE_LOCATION_IMPL_229_VALUE,
    SOURCE_LOCATION_IMPL_464_VALUE, SOURCE_LOCATION_IMPL_528_VALUE, SOURCE_LOCATION_IMPL_576_VALUE,
    SOURCE_LOCATION_IMPL_591_VALUE, SOURCE_LOCATION_IMPL_610_VALUE, SOURCE_LOCATION_IMPL_96_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_usize, cmp_helper_lt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_gc_heap_death_test, get_type_id_gc_heap_test,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTest {
    pub base: TestWithHeap,
}

impl GCHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const GC_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn precise_gc(this: *mut Self) {
        Heap::collect_garbage(
            Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)),
            GCConfig::precise_atomic_config(),
        );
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
    type_info: std::ptr::null(),
    slots: GCHeapTestVtable {
        destroy: GCHeapTest::destroy,
        delete: |p0| unsafe {
            GCHeapTest::destroy(p0);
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
pub struct GCHeapDeathTest {
    pub base: GCHeapTest,
}

impl GCHeapDeathTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GC_HEAP_DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapDeathTestVtable {
        destroy: GCHeapDeathTest::destroy,
        delete: |p0| unsafe {
            GCHeapDeathTest::destroy(p0);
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
pub struct Foo {
    pub _empty: u8,
}

impl Foo {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *DESTRUCTOR_CALLCOUNT.p() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for Foo {
    #[inline(always)]
    unsafe fn new() -> Self { Foo::new() }
}

impl Destroy for Foo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Foo::destroy(this) }
}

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

impl GCHeapTestPreciseGCReclaimsObjectOnStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut do_not_access: *mut Foo = std::ptr::null_mut::<Foo>();
        rt::store_volatile(
            &raw mut do_not_access,
            make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
                &raw const (*this).base.base,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestPreciseGCReclaimsObjectOnStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PreciseGCReclaimsObjectOnStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                61,
            ),
            UniquePtrGCHeapTestPreciseGCReclaimsObjectOnStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestPreciseGCReclaimsObjectOnStackTest>>(TestFactoryImplVtable::<GCHeapTestPreciseGCReclaimsObjectOnStackTest>::new_gc_heap_test_precise_gc_reclaims_object_on_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestPreciseGCReclaimsObjectOnStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_PRECISE_GC_RECLAIMS_OBJECT_ON_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestPreciseGCReclaimsObjectOnStackTestVtable {
        destroy: GCHeapTestPreciseGCReclaimsObjectOnStackTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestPreciseGCReclaimsObjectOnStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestPreciseGCReclaimsObjectOnStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn conservative_gc_returning_object(heap: *mut heap::Heap, object: *const rt::c_void) -> *const rt::c_void {
    Heap::collect_garbage(Heap::from(heap), GCConfig::conservative_atomic_config());
    object
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCRetainsObjectOnStackTest {
    pub base: GCHeapTest,
}

impl GCHeapTestConservativeGCRetainsObjectOnStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut object: *mut Foo = std::ptr::null_mut::<Foo>();
        rt::store_volatile(
            &raw mut object,
            make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
                &raw const (*this).base.base,
            )),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_foo(
                &raw mut gtest_ar,
                c"object".as_ptr(),
                c"ConservativeGCReturningObject(GetHeap(), object)".as_ptr(),
                &raw const object,
                &conservative_gc_returning_object(
                    TestWithHeap::get_heap(&raw const (*this).base.base),
                    rt::load_volatile::<*mut Foo>(&raw mut object) as *const rt::c_void,
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_conservative_gc_retains_object_on_stack_test_test_info() {
    *GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestConservativeGCRetainsObjectOnStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCRetainsObjectOnStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrGCHeapTestConservativeGCRetainsObjectOnStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestConservativeGCRetainsObjectOnStackTest>>(TestFactoryImplVtable::<GCHeapTestConservativeGCRetainsObjectOnStackTest>::new_gc_heap_test_conservative_gc_retains_object_on_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestConservativeGCRetainsObjectOnStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_CONSERVATIVE_GC_RETAINS_OBJECT_ON_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestConservativeGCRetainsObjectOnStackTestVtable {
        destroy: GCHeapTestConservativeGCRetainsObjectOnStackTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestConservativeGCRetainsObjectOnStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestConservativeGCRetainsObjectOnStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        *DESTRUCTOR_COUNTER.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *DESTRUCTOR_COUNTER.p() = (*DESTRUCTOR_COUNTER.p()).wrapping_add(1); }
}

impl New for GCedWithFinalizer {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithFinalizer::new() }
}

impl Destroy for GCedWithFinalizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCedWithFinalizer::destroy(this) }
}

pub static DESTRUCTOR_COUNTER: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectGCDuringCtor {
    pub data: [i8; LargeObjectGCDuringCtor::DATA_SIZE],
    pub child: BasicMemberGCedWithFinalizer,
}

impl LargeObjectGCDuringCtor {
    pub const DATA_SIZE: usize = LARGE_OBJECT_SIZE_THRESHOLD + 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut heap::Heap) {
        BasicMemberGCedWithFinalizer::construct(
            &raw mut (*this).child,
            make_garbage_collected_allocation_handle_4::<GCedWithFinalizer>(heap::Heap::get_allocation_handle(heap)),
        );
        Heap::collect_garbage(Heap::from(heap), GCConfig::conservative_atomic_config());
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCedWithFinalizer>(visitor, &raw const (*this).child);
    }
}

impl Construct<*mut heap::Heap> for LargeObjectGCDuringCtor {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut heap::Heap) { LargeObjectGCDuringCtor::construct(this, heap) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    pub base: GCHeapTest,
}

impl GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *DESTRUCTOR_COUNTER.p() = 0;
        make_garbage_collected_4::<*mut heap::Heap, LargeObjectGCDuringCtor, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut TestWithHeap::get_heap(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithFinalizer::destructor_counter".as_ptr(),
                &0,
                DESTRUCTOR_COUNTER.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_conservative_gc_from_large_object_ctor_finds_object_test_test_info() {
    *GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCFromLargeObjectCtorFindsObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrGCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest>,
                >(TestFactoryImplVtable::<
                    GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest,
                >::new_gc_heap_test_conservative_gc_from_large_object_ctor_finds_object_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_CONSERVATIVE_GC_FROM_LARGE_OBJECT_CTOR_FINDS_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTestVtable {
        destroy: GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestConservativeGCFromLargeObjectCtorFindsObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestObjectPayloadSizeTest {
    pub base: GCHeapTest,
}

impl GCHeapTestObjectPayloadSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                &0,
                &HeapBase::object_payload_size(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::object!(
                no_gc = NoGarbageCollectionScope::construct(
                    &raw mut (*Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)))
                        .base_heap_base
                        .base_heap_handle
                )
            );
            for _ in 0..NUMBER_OF_OBJECTS_PER_ARENA {
                make_garbage_collected_allocation_handle::<
                    GCed<1>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher1GCed_2,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
                make_garbage_collected_allocation_handle::<
                    GCed<32>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher32GCed,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
                make_garbage_collected_allocation_handle::<
                    GCed<64>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher64GCed,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
                make_garbage_collected_allocation_handle::<
                    GCed<128>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher128_3,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
                make_garbage_collected_allocation_handle::<
                    GCed<131072>,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher131072GCed,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            }
            rt::local!(aligned_object_sizes, [usize; rt::len(OBJECT_SIZES.p())]);
            transform::<usize, usize, GCHeapTestObjectPayloadSizeTestTestBodyClosure>(
                cbegin(OBJECT_SIZES.p()),
                cend(OBJECT_SIZES.p()),
                begin::<usize, 5>(aligned_object_sizes),
                GCHeapTestObjectPayloadSizeTestTestBodyClosure { _empty: 0 },
            );
            let expected_size = accumulate_usize(
                cbegin(aligned_object_sizes),
                cend(aligned_object_sizes),
                0,
                GCHeapTestObjectPayloadSizeTestTestBodyClosure_2 { _empty: 0 },
            ) as usize;
            // TODO(chromium:1056170): Change to EXPECT_EQ when proper sweeping is
            // implemented.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_usize(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                    &raw const expected_size,
                    &HeapBase::object_payload_size(
                        Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
                    ),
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
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            164,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Heap::From(GetHeap())->ObjectPayloadSize()".as_ptr(),
                &0,
                &HeapBase::object_payload_size(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *const HeapBase
                ),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_object_payload_size_test_test_info() {
    *GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestObjectPayloadSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectPayloadSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrGCHeapTestObjectPayloadSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestObjectPayloadSizeTest>>(
                    TestFactoryImplVtable::<GCHeapTestObjectPayloadSizeTest>::new_gc_heap_test_object_payload_size_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUMBER_OF_OBJECTS_PER_ARENA: usize = 16;

pub static OBJECT_SIZES: rt::Const<[usize; 5]> = rt::Const::new([1, 32, 64, 128, 2 * LARGE_OBJECT_SIZE_THRESHOLD]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestObjectPayloadSizeTestTestBodyClosure {
    pub _empty: u8,
}

impl GCHeapTestObjectPayloadSizeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, size: usize) -> usize {
        round_up_usize(size, ALLOCATION_GRANULARITY as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestObjectPayloadSizeTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl GCHeapTestObjectPayloadSizeTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, size: usize) -> usize {
        acc.wrapping_add(NUMBER_OF_OBJECTS_PER_ARENA.wrapping_mul(size))
    }
}

impl GCHeapTestObjectPayloadSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_OBJECT_PAYLOAD_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestObjectPayloadSizeTestVtable {
        destroy: GCHeapTestObjectPayloadSizeTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestObjectPayloadSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestObjectPayloadSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<usize, usize> for GCHeapTestObjectPayloadSizeTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, size: usize) -> usize {
        GCHeapTestObjectPayloadSizeTestTestBodyClosure::call(this, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestAllocateWithAdditionalBytesTest {
    pub base: GCHeapTest,
}

impl GCHeapTestAllocateWithAdditionalBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"kBaseSize".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                BASE_SIZE_STATIC.p(),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let object = make_garbage_collected_with_additional_bytes(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            AdditionalBytes::new(ADDITIONAL_BYTES as u32),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"kBaseSize + kAdditionalBytes".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                &(size_of::<HeapObjectHeader>() + size_of::<Foo>() + 10 * ALLOCATION_GRANULARITY),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let object = make_garbage_collected_with_additional_bytes(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            AdditionalBytes::new((10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY)) as u32),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"kBaseSize + kAdditionalBytes * kAdditionalBytes".as_ptr(),
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                &(size_of::<HeapObjectHeader>()
                    + size_of::<Foo>()
                    + 10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY)),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_allocate_with_additional_bytes_test_test_info() {
    *GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestAllocateWithAdditionalBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateWithAdditionalBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrGCHeapTestAllocateWithAdditionalBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestAllocateWithAdditionalBytesTest>>(TestFactoryImplVtable::<GCHeapTestAllocateWithAdditionalBytesTest>::new_gc_heap_test_allocate_with_additional_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const BASE_SIZE: usize = size_of::<HeapObjectHeader>() + size_of::<Foo>();

pub static BASE_SIZE_STATIC: rt::Const<usize> = rt::Const::new(BASE_SIZE);

pub const ADDITIONAL_BYTES: usize = 10 * ALLOCATION_GRANULARITY;

impl GCHeapTestAllocateWithAdditionalBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_ALLOCATE_WITH_ADDITIONAL_BYTES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestAllocateWithAdditionalBytesTestVtable {
        destroy: GCHeapTestAllocateWithAdditionalBytesTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestAllocateWithAdditionalBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestAllocateWithAdditionalBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    pub base: GCHeapTest,
}

impl GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
            &raw const (*this).base.base,
        ));
        let object_with_bytes = make_garbage_collected_with_additional_bytes(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            AdditionalBytes::new(TEST_BODY_ADDITIONAL_BYTES as u32),
        );
        let object_with_more_bytes = make_garbage_collected_with_additional_bytes(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            AdditionalBytes::new((10 * ALLOCATION_GRANULARITY * (10 * ALLOCATION_GRANULARITY)) as u32),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(object).AllocatedSize()".as_ptr(),
                c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()".as_ptr(),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object as *mut rt::c_void,
                )),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object_with_bytes as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"HeapObjectHeader::FromObject(object_with_bytes).AllocatedSize()".as_ptr(),
                c"HeapObjectHeader::FromObject(object_with_more_bytes).AllocatedSize()".as_ptr(),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object_with_bytes as *mut rt::c_void,
                )),
                &HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                    object_with_more_bytes as *mut rt::c_void,
                )),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_allocated_size_depend_on_additional_bytes_test_test_info() {
    *GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestAllocatedSizeDependOnAdditionalBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedSizeDependOnAdditionalBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrGCHeapTestAllocatedSizeDependOnAdditionalBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestAllocatedSizeDependOnAdditionalBytesTest>>(TestFactoryImplVtable::<GCHeapTestAllocatedSizeDependOnAdditionalBytesTest>::new_gc_heap_test_allocated_size_depend_on_additional_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_ADDITIONAL_BYTES: usize = 10 * ALLOCATION_GRANULARITY;

impl GCHeapTestAllocatedSizeDependOnAdditionalBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_ALLOCATED_SIZE_DEPEND_ON_ADDITIONAL_BYTES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestAllocatedSizeDependOnAdditionalBytesTestVtable {
        destroy: GCHeapTestAllocatedSizeDependOnAdditionalBytesTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestAllocatedSizeDependOnAdditionalBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestAllocatedSizeDependOnAdditionalBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestEpochTest {
    pub base: GCHeapTest,
}

impl GCHeapTestEpochTest {
    pub unsafe fn test_body(this: *mut Self) {
        let epoch_before = Heap::epoch(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)));
        GCHeapTest::precise_gc(this as *mut GCHeapTest);
        let epoch_after_gc = Heap::epoch(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"epoch_after_gc".as_ptr(),
                c"epoch_before + 1".as_ptr(),
                &raw const epoch_after_gc,
                &epoch_before.wrapping_add(1),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_EPOCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_epoch_test_test_info() {
    *GC_HEAP_TEST_EPOCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestEpochTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Epoch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrGCHeapTestEpochTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestEpochTest>>(TestFactoryImplVtable::<
                    GCHeapTestEpochTest,
                >::new_gc_heap_test_epoch_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestEpochTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GC_HEAP_TEST_EPOCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
        type_info: std::ptr::null(),
        slots: GCHeapTestEpochTestVtable {
            destroy: GCHeapTestEpochTest::destroy,
            delete: |p0| unsafe {
                GCHeapTestEpochTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCHeapTestEpochTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestNoGarbageCollectionScopeTest {
    pub base: GCHeapTest,
}

impl GCHeapTestNoGarbageCollectionScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let epoch_before = Heap::epoch(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)));
        {
            rt::object!(
                scope = NoGarbageCollectionScope::construct(heap::Heap::get_heap_handle(TestWithHeap::get_heap(
                    &raw const (*this).base.base
                )))
            );
            GCHeapTest::precise_gc(this as *mut GCHeapTest);
        }
        let epoch_after_gc = Heap::epoch(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"epoch_after_gc".as_ptr(),
                c"epoch_before".as_ptr(),
                &raw const epoch_after_gc,
                &raw const epoch_before,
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_no_garbage_collection_scope_test_test_info() {
    *GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestNoGarbageCollectionScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoGarbageCollectionScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                215,
            ),
            UniquePtrGCHeapTestNoGarbageCollectionScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestNoGarbageCollectionScopeTest>>(TestFactoryImplVtable::<GCHeapTestNoGarbageCollectionScopeTest>::new_gc_heap_test_no_garbage_collection_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestNoGarbageCollectionScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_NO_GARBAGE_COLLECTION_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestNoGarbageCollectionScopeTestVtable {
        destroy: GCHeapTestNoGarbageCollectionScopeTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestNoGarbageCollectionScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestNoGarbageCollectionScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsGarbageCollectionAllowedTest {
    pub base: GCHeapTest,
}

impl GCHeapTestIsGarbageCollectionAllowedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        DisallowGarbageCollectionScope::is_garbage_collection_allowed(heap::Heap::get_heap_handle(
                            TestWithHeap::get_heap(&raw const (*this).base.base)
                        ))
                    ),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        228,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::object!(
                disallow_gc = DisallowGarbageCollectionScope::construct(
                    &raw mut (*Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)))
                        .base_heap_base
                        .base_heap_handle
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            DisallowGarbageCollectionScope::is_garbage_collection_allowed(heap::Heap::get_heap_handle(
                                TestWithHeap::get_heap(&raw const (*this).base.base)
                            ))
                        ),
                        expected_result: false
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
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                                __size: 48,
                                _of: std::marker::PhantomData,
                            },
                            233,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"subtle::DisallowGarbageCollectionScope::IsGarbageCollectionAllowed( GetHeap()->GetHeapHandle())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_garbage_collection_allowed_test_test_info() {
    *GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestIsGarbageCollectionAllowedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsGarbageCollectionAllowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrGCHeapTestIsGarbageCollectionAllowedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestIsGarbageCollectionAllowedTest>>(TestFactoryImplVtable::<GCHeapTestIsGarbageCollectionAllowedTest>::new_gc_heap_test_is_garbage_collection_allowed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestIsGarbageCollectionAllowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_IS_GARBAGE_COLLECTION_ALLOWED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestIsGarbageCollectionAllowedTestVtable {
        destroy: GCHeapTestIsGarbageCollectionAllowedTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestIsGarbageCollectionAllowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestIsGarbageCollectionAllowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsMarkingTest {
    pub base: GCHeapTest,
}

impl GCHeapTestIsMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_marking(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        241,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::start_incremental_garbage_collection(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_marking(
                        &raw const (*heap).base_heap_base.base_heap_handle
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::finalize_incremental_garbage_collection_if_running(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_marking(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Sweeper::finish_if_running(HeapBase::sweeper(Heap::as_base(heap)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_marking(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        247,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsMarking(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_IS_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_marking_test_test_info() {
    *GC_HEAP_TEST_IS_MARKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestIsMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrGCHeapTestIsMarkingTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<GCHeapTestIsMarkingTest>>(TestFactoryImplVtable::<
                        GCHeapTestIsMarkingTest,
                    >::new_gc_heap_test_is_marking_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestIsMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) = &raw const GC_HEAP_TEST_IS_MARKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
        type_info: std::ptr::null(),
        slots: GCHeapTestIsMarkingTestVtable {
            destroy: GCHeapTestIsMarkingTest::destroy,
            delete: |p0| unsafe {
                GCHeapTestIsMarkingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCHeapTestIsMarkingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsSweepingTest {
    pub base: GCHeapTest,
}

impl GCHeapTestIsSweepingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::start_incremental_garbage_collection(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        256,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::finalize_incremental_garbage_collection_if_running(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping(
                        &raw const (*heap).base_heap_base.base_heap_handle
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Sweeper::finish_if_running(HeapBase::sweeper(Heap::as_base(heap)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweeping(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_IS_SWEEPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_sweeping_test_test_info() {
    *GC_HEAP_TEST_IS_SWEEPING_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrGCHeapTestIsSweepingTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"IsSweeping".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        250,
                    );
                    t_2.live()
                },
                get_type_id_gc_heap_test(),
                SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    250,
                ),
                SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    250,
                ),
                UniquePtrGCHeapTestIsSweepingTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestIsSweepingTest>>(
                        TestFactoryImplVtable::<GCHeapTestIsSweepingTest>::new_gc_heap_test_is_sweeping_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCHeapTestIsSweepingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_IS_SWEEPING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
        type_info: std::ptr::null(),
        slots: GCHeapTestIsSweepingTestVtable {
            destroy: GCHeapTestIsSweepingTest::destroy,
            delete: |p0| unsafe {
                GCHeapTestIsSweepingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCHeapTestIsSweepingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedExpectSweepingOnOwningThread {
    pub heap_handle: *const HeapHandle,
}

impl GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn new(heap_handle: *const HeapHandle) -> Self { Self { heap_handle } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping_on_owning_thread(
                        (*this).heap_handle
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        271,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(heap_handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

impl Destroy for GCedExpectSweepingOnOwningThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCedExpectSweepingOnOwningThread::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsSweepingOnOwningThreadTest {
    pub base: GCHeapTest,
}

impl GCHeapTestIsSweepingOnOwningThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let config = GCConfig::precise_incremental_marking_concurrent_sweeping_config();
        let heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        make_garbage_collected_g_ced_expect_sweeping_on_owning_thread(
            heap::Heap::get_allocation_handle(&raw mut (*heap).base_heap),
            heap,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping_on_owning_thread(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::start_incremental_garbage_collection(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping_on_owning_thread(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::finalize_incremental_garbage_collection_if_running(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping_on_owning_thread(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Sweeper::finish_if_running(HeapBase::sweeper(Heap::as_base(heap)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_sweeping_on_owning_thread(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsSweepingOnOwningThread(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_sweeping_on_owning_thread_test_test_info() {
    *GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestIsSweepingOnOwningThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsSweepingOnOwningThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrGCHeapTestIsSweepingOnOwningThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestIsSweepingOnOwningThreadTest>>(TestFactoryImplVtable::<GCHeapTestIsSweepingOnOwningThreadTest>::new_gc_heap_test_is_sweeping_on_owning_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestIsSweepingOnOwningThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_IS_SWEEPING_ON_OWNING_THREAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestIsSweepingOnOwningThreadTestVtable {
        destroy: GCHeapTestIsSweepingOnOwningThreadTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestIsSweepingOnOwningThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestIsSweepingOnOwningThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectAtomicPause {
    pub handle: *mut HeapHandle,
}

impl ExpectAtomicPause {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_expect_atomic_pause(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut HeapHandle) {
        PrefinalizerRegistration::construct(
            &raw mut (*this).handle as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
        (*this).handle = handle;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause((*this).handle)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn pre_finalizer(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause((*this).handle)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        308,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(handle_)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

impl Destroy for ExpectAtomicPause {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExpectAtomicPause::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestIsInAtomicPauseTest {
    pub base: GCHeapTest,
}

impl GCHeapTestIsInAtomicPauseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let config = GCConfig::precise_incremental_config();
        let heap = Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base));
        make_garbage_collected_expect_atomic_pause(
            HeapBase::object_allocator(heap as *mut HeapBase) as *mut AllocationHandle,
            heap,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::start_incremental_garbage_collection(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Heap::finalize_incremental_garbage_collection_if_running(heap, config);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Sweeper::finish_if_running(HeapBase::sweeper(Heap::as_base(heap)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapState::is_in_atomic_pause(
                        &raw const (*heap).base_heap_base.base_heap_handle
                    )),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        328,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subtle::HeapState::IsInAtomicPause(*heap)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_is_in_atomic_pause_test_test_info() {
    *GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestIsInAtomicPauseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsInAtomicPause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    318,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                318,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                318,
            ),
            UniquePtrGCHeapTestIsInAtomicPauseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestIsInAtomicPauseTest>>(
                    TestFactoryImplVtable::<GCHeapTestIsInAtomicPauseTest>::new_gc_heap_test_is_in_atomic_pause_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestIsInAtomicPauseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_IS_IN_ATOMIC_PAUSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
        type_info: std::ptr::null(),
        slots: GCHeapTestIsInAtomicPauseTestVtable {
            destroy: GCHeapTestIsInAtomicPauseTest::destroy,
            delete: |p0| unsafe {
                GCHeapTestIsInAtomicPauseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCHeapTestIsInAtomicPauseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateEmptyHeapTest {
    pub base: GCHeapTest,
}

impl GCHeapTestTerminateEmptyHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        HeapBase::terminate(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase);
    }
}

pub static GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_empty_heap_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestTerminateEmptyHeapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateEmptyHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrGCHeapTestTerminateEmptyHeapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestTerminateEmptyHeapTest>>(TestFactoryImplVtable::<GCHeapTestTerminateEmptyHeapTest>::new_gc_heap_test_terminate_empty_heap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestTerminateEmptyHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_TERMINATE_EMPTY_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestTerminateEmptyHeapTestVtable {
        destroy: GCHeapTestTerminateEmptyHeapTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestTerminateEmptyHeapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestTerminateEmptyHeapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateClearsPersistentTest {
    pub base: GCHeapTest,
}

impl GCHeapTestTerminateClearsPersistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            foo = BasicPersistent::<Foo, StrongPersistentPolicy>::construct_foo(
                make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
                    &raw const (*this).base.base
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() })
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<Foo>(
                        BasicPersistent::<Foo, StrongPersistentPolicy>::get(foo)
                    ),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        335,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"foo.Get()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        HeapBase::terminate(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<Foo>(
                        BasicPersistent::<Foo, StrongPersistentPolicy>::get(foo)
                    ),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        337,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"foo.Get()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_clears_persistent_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestTerminateClearsPersistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateClearsPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrGCHeapTestTerminateClearsPersistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestTerminateClearsPersistentTest>>(TestFactoryImplVtable::<GCHeapTestTerminateClearsPersistentTest>::new_gc_heap_test_terminate_clears_persistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestTerminateClearsPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_TERMINATE_CLEARS_PERSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestTerminateClearsPersistentTestVtable {
        destroy: GCHeapTestTerminateClearsPersistentTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestTerminateClearsPersistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestTerminateClearsPersistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateInvokesDestructorTest {
    pub base: GCHeapTest,
}

impl GCHeapTestTerminateInvokesDestructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            foo = BasicPersistent::<Foo, StrongPersistentPolicy>::construct_foo(
                make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
                    &raw const (*this).base.base
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_464_VALUE.p() })
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        HeapBase::terminate(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Foo::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_invokes_destructor_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestTerminateInvokesDestructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateInvokesDestructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrGCHeapTestTerminateInvokesDestructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestTerminateInvokesDestructorTest>>(TestFactoryImplVtable::<GCHeapTestTerminateInvokesDestructorTest>::new_gc_heap_test_terminate_invokes_destructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestTerminateInvokesDestructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_TERMINATE_INVOKES_DESTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestTerminateInvokesDestructorTestVtable {
        destroy: GCHeapTestTerminateInvokesDestructorTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestTerminateInvokesDestructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestTerminateInvokesDestructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cloner {
    pub handle: *mut AllocationHandle,
    pub count: usize,
}

impl Cloner {
    #[inline]
    pub unsafe fn new(handle: *mut AllocationHandle, count: usize) -> Self { Self { handle, count } }

    #[inline]
    pub unsafe fn destroy_persistent(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicPersistent<Cloner, StrongPersistentPolicy>>(
                        NEW_INSTANCE_PERSISTENT.p()
                    ),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *DESTRUCTOR_COUNT_PERSISTENT.p() = (*DESTRUCTOR_COUNT_PERSISTENT.p()).wrapping_add(1);
        if (*this).count != 0 {
            BasicPersistent::<Cloner, StrongPersistentPolicy>::assign_2(
                NEW_INSTANCE_PERSISTENT.p(),
                make_garbage_collected_5::<*mut AllocationHandle, *mut usize, Cloner, *mut AllocationHandle, usize>(
                    (*this).handle,
                    (*this).handle,
                    &mut (*this).count.wrapping_sub(1),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_weak_persistent(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicPersistent<Cloner, WeakPersistentPolicy>>(
                        NEW_INSTANCE_WEAK_PERSISTENT.p()
                    ),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *DESTRUCTOR_COUNT_WEAK_PERSISTENT.p() = (*DESTRUCTOR_COUNT_WEAK_PERSISTENT.p()).wrapping_add(1);
        if (*this).count != 0 {
            BasicPersistent::<Cloner, WeakPersistentPolicy>::assign_2(
                NEW_INSTANCE_WEAK_PERSISTENT.p(),
                make_garbage_collected_cloner_usize((*this).handle, (*this).handle, &mut (*this).count.wrapping_sub(1)),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_cross_thread_persistent(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<
                        BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
                    >(NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p()),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p() = (*DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p()).wrapping_add(1);
        if (*this).count != 0 {
            BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::assign_ptr(
                NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p(),
                make_garbage_collected_cloner_usize_2(
                    (*this).handle,
                    (*this).handle,
                    &mut (*this).count.wrapping_sub(1),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_weak_cross_thread_persistent(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<
                        BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
                    >(NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p()),
                    expected_result: false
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            __size: 48,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_instance_".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p() =
            (*DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p()).wrapping_add(1);
        if (*this).count != 0 {
            BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::assign_ptr(
                NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p(),
                make_garbage_collected_cloner_usize_3(
                    (*this).handle,
                    (*this).handle,
                    &mut (*this).count.wrapping_sub(1),
                ),
            );
        }
    }
}

impl Destroy for Cloner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Cloner::destroy_persistent(this) }
}

pub static NEW_INSTANCE_PERSISTENT: rt::Global<BasicPersistent<Cloner, StrongPersistentPolicy>> = rt::Global::zeroed();

pub unsafe fn start_new_instance_persistent() {
    *NEW_INSTANCE_PERSISTENT.p() =
        BasicPersistent::<Cloner, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
            __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p(),
        }));
    rt::at_exit!(NEW_INSTANCE_PERSISTENT.p());
}

pub static NEW_INSTANCE_WEAK_PERSISTENT: rt::Global<BasicPersistent<Cloner, WeakPersistentPolicy>> =
    rt::Global::zeroed();

pub unsafe fn start_new_instance_weak_persistent() {
    *NEW_INSTANCE_WEAK_PERSISTENT.p() =
        BasicPersistent::<Cloner, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
            __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p(),
        }));
    rt::at_exit!(NEW_INSTANCE_WEAK_PERSISTENT.p());
}

pub static NEW_INSTANCE_CROSS_THREAD_PERSISTENT: rt::Global<
    BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
> = rt::Global::zeroed();

pub unsafe fn start_new_instance_cross_thread_persistent() {
    *NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p() =
        BasicCrossThreadPersistent::<Cloner, StrongCrossThreadPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p() },
        ));
    rt::at_exit!(NEW_INSTANCE_CROSS_THREAD_PERSISTENT.p());
}

pub static NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT: rt::Global<
    BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
> = rt::Global::zeroed();

pub unsafe fn start_new_instance_weak_cross_thread_persistent() {
    *NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p() =
        BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::new(SourceLocation::current(
            source_location { __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p() },
        ));
    rt::at_exit!(NEW_INSTANCE_WEAK_CROSS_THREAD_PERSISTENT.p());
}

pub static DESTRUCTOR_COUNT_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_WEAK_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub static DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT: rt::Global<usize> = rt::Global::zeroed();

pub unsafe fn terminate_reclaims_new_state_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(&raw mut platform);
    rt::scoped!(
        UniquePtrHeap,
        heap = {
            rt::temp!(t, HeapOptions);
            heap::Heap::create(<shared_ptr<Platform>>::new_copy(platform), {
                HeapOptions::default(t.p());
                t.live()
            })
        }
    );
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_persistent(
            make_garbage_collected_5::<*mut AllocationHandle, *mut i32, Cloner, *mut AllocationHandle, i32>(
                heap::Heap::get_allocation_handle(heap.arrow()),
                heap::Heap::get_allocation_handle(heap.arrow()),
                &mut 1
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_591_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_PERSISTENT.p() = 0;
    expect_true!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    HeapBase::terminate(Heap::from(heap.get()) as *mut HeapBase);
    expect_false!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            DESTRUCTOR_COUNT_PERSISTENT.p(),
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn terminate_reclaims_new_state_weak_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(&raw mut platform);
    rt::scoped!(
        UniquePtrHeap,
        heap = {
            rt::temp!(t, HeapOptions);
            heap::Heap::create(<shared_ptr<Platform>>::new_copy(platform), {
                HeapOptions::default(t.p());
                t.live()
            })
        }
    );
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_weak_persistent(
            make_garbage_collected_cloner_i32(
                heap::Heap::get_allocation_handle(heap.arrow()),
                heap::Heap::get_allocation_handle(heap.arrow()),
                &mut 1
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_229_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_WEAK_PERSISTENT.p() = 0;
    expect_true!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    HeapBase::terminate(Heap::from(heap.get()) as *mut HeapBase);
    expect_false!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            DESTRUCTOR_COUNT_WEAK_PERSISTENT.p(),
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn terminate_reclaims_new_state_cross_thread_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(&raw mut platform);
    rt::scoped!(
        UniquePtrHeap,
        heap = {
            rt::temp!(t, HeapOptions);
            heap::Heap::create(<shared_ptr<Platform>>::new_copy(platform), {
                HeapOptions::default(t.p());
                t.live()
            })
        }
    );
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_cross_thread_persistent(
            make_garbage_collected_cloner_i32_2(
                heap::Heap::get_allocation_handle(heap.arrow()),
                heap::Heap::get_allocation_handle(heap.arrow()),
                &mut 1
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p() = 0;
    expect_true!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    HeapBase::terminate(Heap::from(heap.get()) as *mut HeapBase);
    expect_false!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p(),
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn terminate_reclaims_new_state_weak_cross_thread_persistent(mut platform: shared_ptr<Platform>) {
    let _platform = rt::guard(&raw mut platform);
    rt::scoped!(
        UniquePtrHeap,
        heap = {
            rt::temp!(t, HeapOptions);
            heap::Heap::create(<shared_ptr<Platform>>::new_copy(platform), {
                HeapOptions::default(t.p());
                t.live()
            })
        }
    );
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_weak_cross_thread_persistent(
            make_garbage_collected_cloner_i32_3(
                heap::Heap::get_allocation_handle(heap.arrow()),
                heap::Heap::get_allocation_handle(heap.arrow()),
                &mut 1
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_528_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p() = 0;
    expect_true!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    HeapBase::terminate(Heap::from(heap.get()) as *mut HeapBase);
    expect_false!(t, BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<u32, usize>(
            &raw mut gtest_ar,
            c"2u".as_ptr(),
            c"ClonerImpl::destructor_count".as_ptr(),
            &2,
            DESTRUCTOR_COUNT_WEAK_CROSS_THREAD_PERSISTENT.p(),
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
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapTestTerminateReclaimsNewStateTest {
    pub base: GCHeapTest,
}

impl GCHeapTestTerminateReclaimsNewStateTest {
    pub unsafe fn test_body(this: *mut Self) {
        terminate_reclaims_new_state_persistent(<shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
            &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0,
        ));
        terminate_reclaims_new_state_weak_persistent(<shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
            &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0,
        ));
        terminate_reclaims_new_state_cross_thread_persistent(
            <shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
                &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0,
            ),
        );
        terminate_reclaims_new_state_weak_cross_thread_persistent(
            <shared_ptr<Platform>>::from_shared_ptr_move_test_platform(
                &mut rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0,
            ),
        );
    }
}

pub static GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_test_terminate_reclaims_new_state_test_test_info() {
    *GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapTestTerminateReclaimsNewStateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateReclaimsNewState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    397,
                );
                t_2.live()
            },
            get_type_id_gc_heap_test(),
            SuiteApiResolver::<GCHeapTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                397,
            ),
            SuiteApiResolver::<GCHeapTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                397,
            ),
            UniquePtrGCHeapTestTerminateReclaimsNewStateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapTestTerminateReclaimsNewStateTest>>(TestFactoryImplVtable::<GCHeapTestTerminateReclaimsNewStateTest>::new_gc_heap_test_terminate_reclaims_new_state_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapTestTerminateReclaimsNewStateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapTest::construct(this as *mut GCHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_TEST_TERMINATE_RECLAIMS_NEW_STATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapTest::destroy(this as *mut GCHeapTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapTestTerminateReclaimsNewStateTestVtable {
        destroy: GCHeapTestTerminateReclaimsNewStateTest::destroy,
        delete: |p0| unsafe {
            GCHeapTestTerminateReclaimsNewStateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapTestTerminateReclaimsNewStateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestTerminateProhibitsAllocationTest {
    pub base: GCHeapDeathTest,
}

impl GCHeapDeathTestTerminateProhibitsAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        HeapBase::terminate(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base.base)) as *mut HeapBase);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"MakeGarbageCollected<Foo>(GetAllocationHandle())".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        409,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                make_garbage_collected_allocation_handle_4::<Foo>(TestWithHeap::get_allocation_handle(
                                    &raw const (*this).base.base.base,
                                ));
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        409,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_terminate_prohibits_allocation_test_test_info() {
    *GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapDeathTestTerminateProhibitsAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateProhibitsAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    406,
                );
                t_2.live()
            },
            get_type_id_gc_heap_death_test(),
            SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                406,
            ),
            SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                406,
            ),
            UniquePtrGCHeapDeathTestTerminateProhibitsAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapDeathTestTerminateProhibitsAllocationTest>>(TestFactoryImplVtable::<GCHeapDeathTestTerminateProhibitsAllocationTest>::new_gc_heap_death_test_terminate_prohibits_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTestTerminateProhibitsAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapDeathTest::construct(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_DEATH_TEST_TERMINATE_PROHIBITS_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapDeathTest::destroy(this as *mut GCHeapDeathTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapDeathTestTerminateProhibitsAllocationTestVtable {
        destroy: GCHeapDeathTestTerminateProhibitsAllocationTest::destroy,
        delete: |p0| unsafe {
            GCHeapDeathTestTerminateProhibitsAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapDeathTestTerminateProhibitsAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn large_chain_of_new_states_persistent(heap: *mut heap::Heap) {
    let mut jump: i32 = 0;
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_persistent(
            make_garbage_collected_5::<*mut AllocationHandle, *mut i32, Cloner, *mut AllocationHandle, i32>(
                heap::Heap::get_allocation_handle(heap),
                heap::Heap::get_allocation_handle(heap),
                &mut 1000
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_PERSISTENT.p() = 0;
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_2::<Cloner>(
                    BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner)
                ),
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
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        __size: 48,
                        _of: std::marker::PhantomData,
                    },
                    418,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    // Terminate() requires destructors to stop creating new state within a few
    // garbage collections.
    loop {
        if jump == 0 && always_true() {
            let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
            if {
                rt::temp!(t, MatcherString);
                !DeathTest::create(
                    c"Heap::From(&heap)->Terminate()".as_ptr(),
                    {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    },
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    &raw mut gtest_dt,
                )
            } {
                jump = 1;
                continue;
            }
            if !gtest_dt.is_null() {
                let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                    TestRole::OVERSEE_TEST => {
                        if !DeathTestImpl::passed(
                            gtest_dt as *mut DeathTestImpl,
                            exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                        ) {
                            jump = 1;
                            continue;
                        }
                    }
                    TestRole::EXECUTE_TEST => {
                        let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                        if always_true() {
                            HeapBase::terminate(Heap::from(heap) as *mut HeapBase);
                        }
                        DeathTestImpl::abort(gtest_dt as *mut DeathTestImpl, DeathTestAbortReason::TEST_DID_NOT_DIE);
                    }
                }
            }
        } else {
            jump = 0;
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    DeathTest::last_message(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
        break;
    }
}

pub unsafe fn large_chain_of_new_states_cross_thread_persistent(heap: *mut heap::Heap) {
    let mut jump: i32 = 0;
    rt::object!(
        cloner = BasicPersistent::<Cloner, StrongPersistentPolicy>::construct_cross_thread_persistent(
            make_garbage_collected_cloner_i32_2(
                heap::Heap::get_allocation_handle(heap),
                heap::Heap::get_allocation_handle(heap),
                &mut 1000
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_610_VALUE.p() })
        )
    );
    *DESTRUCTOR_COUNT_CROSS_THREAD_PERSISTENT.p() = 0;
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_2::<Cloner>(
                    BasicPersistent::<Cloner, StrongPersistentPolicy>::get(cloner)
                ),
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
                    TestPartResultType::NonFatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                        __size: 48,
                        _of: std::marker::PhantomData,
                    },
                    418,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"cloner.Get()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    // Terminate() requires destructors to stop creating new state within a few
    // garbage collections.
    loop {
        if jump == 0 && always_true() {
            let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
            if {
                rt::temp!(t, MatcherString);
                !DeathTest::create(
                    c"Heap::From(&heap)->Terminate()".as_ptr(),
                    {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    },
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    &raw mut gtest_dt,
                )
            } {
                jump = 1;
                continue;
            }
            if !gtest_dt.is_null() {
                let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                    TestRole::OVERSEE_TEST => {
                        if !DeathTestImpl::passed(
                            gtest_dt as *mut DeathTestImpl,
                            exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                        ) {
                            jump = 1;
                            continue;
                        }
                    }
                    TestRole::EXECUTE_TEST => {
                        let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                        if always_true() {
                            HeapBase::terminate(Heap::from(heap) as *mut HeapBase);
                        }
                        DeathTestImpl::abort(gtest_dt as *mut DeathTestImpl, DeathTestAbortReason::TEST_DID_NOT_DIE);
                    }
                }
            }
        } else {
            jump = 0;
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                    421,
                    DeathTest::last_message(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
        break;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    pub base: GCHeapDeathTest,
}

impl GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        large_chain_of_new_states_persistent(TestWithHeap::get_heap(&raw const (*this).base.base.base));
    }
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_large_chain_of_new_states_persistent_test_test_info() {
    *GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapDeathTestLargeChainOfNewStatesPersistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeChainOfNewStatesPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    424,
                );
                t_2.live()
            },
            get_type_id_gc_heap_death_test(),
            SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                424,
            ),
            SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                424,
            ),
            UniquePtrGCHeapDeathTestLargeChainOfNewStatesPersistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapDeathTestLargeChainOfNewStatesPersistentTest>>(TestFactoryImplVtable::<GCHeapDeathTestLargeChainOfNewStatesPersistentTest>::new_gc_heap_death_test_large_chain_of_new_states_persistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTestLargeChainOfNewStatesPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapDeathTest::construct(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_PERSISTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapDeathTest::destroy(this as *mut GCHeapDeathTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapDeathTestLargeChainOfNewStatesPersistentTestVtable {
        destroy: GCHeapDeathTestLargeChainOfNewStatesPersistentTest::destroy,
        delete: |p0| unsafe {
            GCHeapDeathTestLargeChainOfNewStatesPersistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapDeathTestLargeChainOfNewStatesPersistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    pub base: GCHeapDeathTest,
}

impl GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    pub unsafe fn test_body(this: *mut Self) {
        large_chain_of_new_states_cross_thread_persistent(TestWithHeap::get_heap(&raw const (*this).base.base.base));
    }
}

pub static GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_heap_death_test_large_chain_of_new_states_cross_thread_persistent_test_test_info() {
    *GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCHeapDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeChainOfNewStatesCrossThreadPersistent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            get_type_id_gc_heap_death_test(),
            SuiteApiResolver::<GCHeapDeathTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<GCHeapDeathTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrGCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest>>(TestFactoryImplVtable::<GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest>::new_gc_heap_death_test_large_chain_of_new_states_cross_thread_persistent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCHeapDeathTest::construct(this as *mut GCHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const GC_HEAP_DEATH_TEST_LARGE_CHAIN_OF_NEW_STATES_CROSS_THREAD_PERSISTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCHeapDeathTest::destroy(this as *mut GCHeapDeathTest); }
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
    type_info: std::ptr::null(),
    slots: GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTestVtable {
        destroy: GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest::destroy,
        delete: |p0| unsafe {
            GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCHeapDeathTestLargeChainOfNewStatesCrossThreadPersistentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
