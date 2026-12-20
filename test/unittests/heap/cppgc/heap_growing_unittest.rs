// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-growing-unittest.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapResourceConstraints, HeapSweepingType};
use crate::include::cppgc::platform::Platform;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrHeapGrowingTestConservativeGCInvokedTest, UniquePtrHeapGrowingTestConstantGrowingFactorTest,
    UniquePtrHeapGrowingTestIncrementalGCFinalizedTest, UniquePtrHeapGrowingTestIncrementalGCStartedTest,
    UniquePtrHeapGrowingTestInitialHeapSizeTest, UniquePtrHeapGrowingTestSmallHeapGrowingTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::unreachable;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::MB;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    FieldMatcher, field,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::__STATIC;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, Mock, MockSpec_4, TypedExpectation_16, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollector {
    pub base: GarbageCollector,
    pub stats_collector: *mut StatsCollector,
    pub live_bytes: usize,
    pub callcount: usize,
}

impl FakeGarbageCollector {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector) -> Self {
        let mut this = Self { base: GarbageCollector::new(), stats_collector, live_bytes: 0, callcount: 0 };
        this.base.vptr = &raw const FAKE_GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn set_live_bytes(this: *mut Self, live_bytes: usize) { (*this).live_bytes = live_bytes; }

    #[inline]
    pub unsafe fn collect_garbage(this: *mut Self, config: GCConfig) {
        StatsCollector::notify_marking_started(
            (*this).stats_collector,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed((*this).stats_collector, (*this).live_bytes);
        StatsCollector::notify_sweeping_completed((*this).stats_collector, HeapSweepingType::Atomic);
        (*this).callcount = (*this).callcount.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, config: GCConfig) { unreachable!() }

    #[inline]
    pub unsafe fn retry_allocate(this: *mut Self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        unreachable!()
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).callcount }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        optional::<EmbedderStackState>::new_embedder_stack_state()
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {}

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {}

    #[inline]
    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut FakeGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const FakeGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const FakeGarbageCollector) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut FakeGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut FakeGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut FakeGarbageCollector) -> optional<i32>,
}

pub static FAKE_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<FakeGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FakeGarbageCollectorVtable {
            collect_garbage: FakeGarbageCollector::collect_garbage,
            start_incremental_garbage_collection: FakeGarbageCollector::start_incremental_garbage_collection,
            retry_allocate: FakeGarbageCollector::retry_allocate,
            epoch: FakeGarbageCollector::epoch,
            overridden_stack_state: FakeGarbageCollector::overridden_stack_state,
            set_override_stack_state: |p0, p1| unsafe {
                FakeGarbageCollector::set_override_stack_state(p0, EmbedderStackState::embedder_stack_state(p1))
            },
            clear_overridden_stack_state: FakeGarbageCollector::clear_overridden_stack_state,
            update_allocation_timeout: FakeGarbageCollector::update_allocation_timeout,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector {
    pub base: GarbageCollector,
    pub gmock01_collect_garbage_61: FunctionMocker,
    pub gmock01_start_incremental_garbage_collection_62: FunctionMocker,
    pub gmock01_retry_allocate_63: FunctionMocker,
    pub gmock10_epoch_64: FunctionMocker,
    pub gmock10_overridden_stack_state_66: FunctionMocker,
    pub gmock01_set_override_stack_state_67: FunctionMocker,
    pub gmock00_clear_overridden_stack_state_68: FunctionMocker,
    pub gmock00_update_allocation_timeout_70: FunctionMocker,
}

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const MOCK_GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_14(&raw mut (*this).gmock01_collect_garbage_61);
        FunctionMocker::construct_14(&raw mut (*this).gmock01_start_incremental_garbage_collection_62);
        FunctionMocker::construct_2(&raw mut (*this).gmock01_retry_allocate_63);
        FunctionMocker::construct_6(&raw mut (*this).gmock10_epoch_64);
        FunctionMocker::construct_4(&raw mut (*this).gmock10_overridden_stack_state_66);
        FunctionMocker::construct_13(&raw mut (*this).gmock01_set_override_stack_state_67);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
        FunctionMocker::construct_5(&raw mut (*this).gmock00_update_allocation_timeout_70);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_5(&raw mut (*this).gmock00_update_allocation_timeout_70);
        FunctionMocker::destroy_12(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
        FunctionMocker::destroy_13(&raw mut (*this).gmock01_set_override_stack_state_67);
        FunctionMocker::destroy_4(&raw mut (*this).gmock10_overridden_stack_state_66);
        FunctionMocker::destroy_6(&raw mut (*this).gmock10_epoch_64);
        FunctionMocker::destroy_2(&raw mut (*this).gmock01_retry_allocate_63);
        FunctionMocker::destroy_14(&raw mut (*this).gmock01_start_incremental_garbage_collection_62);
        FunctionMocker::destroy_14(&raw mut (*this).gmock01_collect_garbage_61);
    }

    #[inline]
    pub unsafe fn collect_garbage(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_collect_garbage_61.base,
            this as *const rt::c_void,
            c"CollectGarbage".as_ptr(),
        );
        FunctionMocker::invoke::<GCConfig>(&raw mut (*this).gmock01_collect_garbage_61, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage(ret: *mut MockSpec_4, this: *mut Self, gmock_a0: *const Matcher<GCConfig>) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_collect_garbage_61.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<GCConfig>(
            ret,
            &raw mut (*this).gmock01_collect_garbage_61,
            &mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_start_incremental_garbage_collection_62.base,
            this as *const rt::c_void,
            c"StartIncrementalGarbageCollection".as_ptr(),
        );
        FunctionMocker::invoke::<GCConfig>(&raw mut (*this).gmock01_start_incremental_garbage_collection_62, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_start_incremental_garbage_collection(
        ret: *mut MockSpec_4,
        this: *mut Self,
        gmock_a0: *const Matcher<GCConfig>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_start_incremental_garbage_collection_62.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<GCConfig>(
            ret,
            &raw mut (*this).gmock01_start_incremental_garbage_collection_62,
            &mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn retry_allocate(this: *mut Self, gmock_a0: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_retry_allocate_63.base,
            this as *const rt::c_void,
            c"RetryAllocate".as_ptr(),
        );
        FunctionMocker::invoke_3::<FunctionRef<unsafe fn(usize) -> bool>, bool>(
            &raw mut (*this).gmock01_retry_allocate_63,
            gmock_a0,
        )
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*(this as *mut Self)).gmock10_epoch_64.base,
            this as *const rt::c_void,
            c"epoch".as_ptr(),
        );
        FunctionMocker::invoke_2::<usize>(&raw mut (*(this as *mut Self)).gmock10_epoch_64)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_66.base,
            this as *const rt::c_void,
            c"overridden_stack_state".as_ptr(),
        );
        FunctionMocker::invoke_2::<optional<EmbedderStackState>>(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_66,
        )
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, gmock_a0: EmbedderStackState) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_set_override_stack_state_67.base,
            this as *const rt::c_void,
            c"set_override_stack_state".as_ptr(),
        );
        FunctionMocker::invoke::<EmbedderStackState>(&raw mut (*this).gmock01_set_override_stack_state_67, gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_clear_overridden_stack_state_68.base,
            this as *const rt::c_void,
            c"clear_overridden_stack_state".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_update_allocation_timeout_70.base,
            this as *const rt::c_void,
            c"UpdateAllocationTimeout".as_ptr(),
        );
        FunctionMocker::invoke_2::<optional<i32>>(&raw mut (*this).gmock00_update_allocation_timeout_70)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut MockGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut MockGarbageCollector) -> optional<i32>,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::destroy(this) }
}

pub static MOCK_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<MockGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockGarbageCollectorVtable {
            collect_garbage: MockGarbageCollector::collect_garbage,
            start_incremental_garbage_collection: MockGarbageCollector::start_incremental_garbage_collection,
            retry_allocate: MockGarbageCollector::retry_allocate,
            epoch: MockGarbageCollector::epoch,
            overridden_stack_state: MockGarbageCollector::overridden_stack_state,
            set_override_stack_state: |p0, p1| unsafe {
                MockGarbageCollector::set_override_stack_state(p0, EmbedderStackState::embedder_stack_state(p1))
            },
            clear_overridden_stack_state: MockGarbageCollector::clear_overridden_stack_state,
            update_allocation_timeout: MockGarbageCollector::update_allocation_timeout,
        },
    },));

pub unsafe fn fake_allocate(stats_collector: *mut StatsCollector, bytes: usize) {
    StatsCollector::notify_allocation(stats_collector, bytes);
    StatsCollector::notify_safe_point_for_conservative_collection(stats_collector);
}

pub static NO_PLATFORM: rt::Const<*mut Platform> = rt::Const::new(std::ptr::null_mut::<Platform>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestConservativeGCInvokedTest {
    pub base: Test,
}

impl HeapGrowingTestConservativeGCInvokedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        rt::object!(
            growing = HeapGrowing::construct(
                gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(
                    {
                        MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                field(
                                    t.p(),
                                    offset_of!(GCConfig, stack_state) as isize,
                                    EmbedderStackState::MayContainHeapPointers,
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    },
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                94,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            );
        }
        fake_allocate(stats_collector, 100 * MB);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestConservativeGCInvokedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCInvoked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrHeapGrowingTestConservativeGCInvokedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestConservativeGCInvokedTest>>(TestFactoryImplVtable::<HeapGrowingTestConservativeGCInvokedTest>::new_heap_growing_test_conservative_gc_invoked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestConservativeGCInvokedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_GROWING_TEST_CONSERVATIVE_GC_INVOKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestConservativeGCInvokedTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest),
    pub delete: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest),
    pub setup: unsafe fn(*mut HeapGrowingTestConservativeGCInvokedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_CONSERVATIVE_GC_INVOKED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestConservativeGCInvokedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestConservativeGCInvokedTestVtable {
        destroy: HeapGrowingTestConservativeGCInvokedTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestConservativeGCInvokedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestConservativeGCInvokedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestInitialHeapSizeTest {
    pub base: Test,
}

impl HeapGrowingTestInitialHeapSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let mut constraints = HeapResourceConstraints::new();
        // Use larger size to avoid running into small heap optimizations.
        let object_size: usize = 10 * HeapGrowing::MIN_LIMIT_INCREASE;
        constraints.initial_heap_size_bytes = object_size;
        rt::object!(
            growing = HeapGrowing::construct(
                gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        fake_allocate(stats_collector, 10 * HeapGrowing::MIN_LIMIT_INCREASE - 1);
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(
                    {
                        MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                field(
                                    t.p(),
                                    offset_of!(GCConfig, stack_state) as isize,
                                    EmbedderStackState::MayContainHeapPointers,
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    },
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                111,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            );
        }
        fake_allocate(stats_collector, object_size);
    }
}

pub static HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_initial_heap_size_test_test_info() {
    *HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestInitialHeapSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitialHeapSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrHeapGrowingTestInitialHeapSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestInitialHeapSizeTest>>(TestFactoryImplVtable::<HeapGrowingTestInitialHeapSizeTest>::new_heap_growing_test_initial_heap_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestInitialHeapSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestInitialHeapSizeTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest),
    pub delete: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest),
    pub setup: unsafe fn(*mut HeapGrowingTestInitialHeapSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestInitialHeapSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestInitialHeapSizeTestVtable {
        destroy: HeapGrowingTestInitialHeapSizeTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestInitialHeapSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestInitialHeapSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestConstantGrowingFactorTest {
    pub base: Test,
}

impl HeapGrowingTestConstantGrowingFactorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use larger size to avoid running into small heap optimizations.
        let object_size: usize = 10 * HeapGrowing::MIN_LIMIT_INCREASE;
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = HeapGrowing::MIN_LIMIT_INCREASE;
        rt::object!(
            growing = HeapGrowing::construct(
                &raw mut gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &0,
                &FakeGarbageCollector::epoch(&raw const gc),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        FakeGarbageCollector::set_live_bytes(&raw mut gc, object_size);
        fake_allocate(stats_collector, 10 * HeapGrowing::MIN_LIMIT_INCREASE + 1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &1,
                &FakeGarbageCollector::epoch(&raw const gc),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, usize>(
                &raw mut gtest_ar,
                c"1.5 * kObjectSize".as_ptr(),
                c"growing.limit_for_atomic_gc()".as_ptr(),
                &(1.5 * object_size as f64),
                &HeapGrowing::limit_for_atomic_gc(growing),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_constant_growing_factor_test_test_info() {
    *HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestConstantGrowingFactorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstantGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrHeapGrowingTestConstantGrowingFactorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestConstantGrowingFactorTest>>(TestFactoryImplVtable::<HeapGrowingTestConstantGrowingFactorTest>::new_heap_growing_test_constant_growing_factor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestConstantGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestConstantGrowingFactorTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest),
    pub delete: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest),
    pub setup: unsafe fn(*mut HeapGrowingTestConstantGrowingFactorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestConstantGrowingFactorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestConstantGrowingFactorTestVtable {
        destroy: HeapGrowingTestConstantGrowingFactorTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestConstantGrowingFactorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestConstantGrowingFactorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestSmallHeapGrowingTest {
    pub base: Test,
}

impl HeapGrowingTestSmallHeapGrowingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Larger constant to avoid running into special handling for smaller heaps.
        let large_allocation: usize = 100 * MB;
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        rt::object!(
            growing = HeapGrowing::construct(
                &raw mut gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &0,
                &FakeGarbageCollector::epoch(&raw const gc),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        FakeGarbageCollector::set_live_bytes(&raw mut gc, 1);
        fake_allocate(stats_collector, large_allocation);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &1,
                &FakeGarbageCollector::epoch(&raw const gc),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1 + HeapGrowing::kMinLimitIncrease".as_ptr(),
                c"growing.limit_for_atomic_gc()".as_ptr(),
                &(1 + HeapGrowing::MIN_LIMIT_INCREASE),
                &HeapGrowing::limit_for_atomic_gc(growing),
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
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_small_heap_growing_test_test_info() {
    *HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestSmallHeapGrowingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallHeapGrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrHeapGrowingTestSmallHeapGrowingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestSmallHeapGrowingTest>>(TestFactoryImplVtable::<HeapGrowingTestSmallHeapGrowingTest>::new_heap_growing_test_small_heap_growing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestSmallHeapGrowingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestSmallHeapGrowingTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest),
    pub delete: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest),
    pub setup: unsafe fn(*mut HeapGrowingTestSmallHeapGrowingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestSmallHeapGrowingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestSmallHeapGrowingTestVtable {
        destroy: HeapGrowingTestSmallHeapGrowingTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestSmallHeapGrowingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestSmallHeapGrowingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestIncrementalGCStartedTest {
    pub base: Test,
}

impl HeapGrowingTestIncrementalGCStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let constraints = HeapResourceConstraints::new();
        rt::object!(
            growing = HeapGrowing::construct(
                gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            TypedExpectation_16::times_i32(
                MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                    MockSpec_4::call(
                        {
                            MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                                PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                    field(
                                        t.p(),
                                        offset_of!(GCConfig, stack_state) as isize,
                                        EmbedderStackState::MayContainHeapPointers,
                                    );
                                    t.live()
                                });
                                t_2.live()
                            });
                            t_3.live()
                        },
                        WithoutMatchers::get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    160,
                    c"gc".as_ptr(),
                    c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                        .as_ptr(),
                ),
                0,
            );
        }
        {
            rt::temp!(t, Matcher<GCConfig>);
            rt::temp!(t_2, MockSpec_4);
            MockGarbageCollector::gmock_start_incremental_garbage_collection(t_2.p(), gc, {
                <Matcher<GCConfig>>::construct_from_m(t.p(), __STATIC.p());
                t.live()
            });
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                162,
                c"gc".as_ptr(),
                c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
            );
        }
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        fake_allocate(stats_collector, HeapGrowing::limit_for_atomic_gc(growing).wrapping_sub(1));
    }
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_incremental_gc_started_test_test_info() {
    *HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestIncrementalGCStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalGCStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrHeapGrowingTestIncrementalGCStartedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestIncrementalGCStartedTest>>(TestFactoryImplVtable::<HeapGrowingTestIncrementalGCStartedTest>::new_heap_growing_test_incremental_gc_started_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestIncrementalGCStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestIncrementalGCStartedTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest),
    pub delete: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest),
    pub setup: unsafe fn(*mut HeapGrowingTestIncrementalGCStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestIncrementalGCStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestIncrementalGCStartedTestVtable {
        destroy: HeapGrowingTestIncrementalGCStartedTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestIncrementalGCStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestIncrementalGCStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestIncrementalGCFinalizedTest {
    pub base: Test,
}

impl HeapGrowingTestIncrementalGCFinalizedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let constraints = HeapResourceConstraints::new();
        rt::object!(
            growing = HeapGrowing::construct(
                gc as *mut GarbageCollector,
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            TypedExpectation_16::times_i32(
                MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                    MockSpec_4::call(
                        {
                            MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                                PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                    field(
                                        t.p(),
                                        offset_of!(GCConfig, stack_state) as isize,
                                        EmbedderStackState::MayContainHeapPointers,
                                    );
                                    t.live()
                                });
                                t_2.live()
                            });
                            t_3.live()
                        },
                        WithoutMatchers::get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    176,
                    c"gc".as_ptr(),
                    c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                        .as_ptr(),
                ),
                0,
            );
        }
        {
            rt::temp!(t, Matcher<GCConfig>);
            rt::temp!(t_2, MockSpec_4);
            MockGarbageCollector::gmock_start_incremental_garbage_collection(t_2.p(), gc, {
                <Matcher<GCConfig>>::construct_from_m(t.p(), __STATIC.p());
                t.live()
            });
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                178,
                c"gc".as_ptr(),
                c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
            );
        }
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        let bytes_for_incremental_gc = HeapGrowing::limit_for_atomic_gc(growing).wrapping_sub(1);
        fake_allocate(stats_collector, bytes_for_incremental_gc);
        Mock::verify_and_clear_expectations(gc as *mut rt::c_void);
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(
                    {
                        MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                field(
                                    t.p(),
                                    offset_of!(GCConfig, stack_state) as isize,
                                    EmbedderStackState::MayContainHeapPointers,
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    },
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                185,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<GCConfig>);
            rt::temp!(t_2, MockSpec_4);
            MockGarbageCollector::gmock_start_incremental_garbage_collection(t_2.p(), gc, {
                <Matcher<GCConfig>>::construct_from_m(t.p(), __STATIC.p());
                t.live()
            });
            TypedExpectation_16::times_i32(
                MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                    MockSpec_4::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    186,
                    c"gc".as_ptr(),
                    c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
                ),
                0,
            );
        }
        // Allocate the rest needed to trigger atomic gc ().
        fake_allocate(stats_collector, StatsCollector::ALLOCATION_THRESHOLD_BYTES);
    }
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_incremental_gc_finalized_test_test_info() {
    *HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapGrowingTestIncrementalGCFinalizedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalGCFinalized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrHeapGrowingTestIncrementalGCFinalizedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapGrowingTestIncrementalGCFinalizedTest>>(TestFactoryImplVtable::<HeapGrowingTestIncrementalGCFinalizedTest>::new_heap_growing_test_incremental_gc_finalized_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTestIncrementalGCFinalizedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestIncrementalGCFinalizedTestVtable {
    pub destroy: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest),
    pub delete: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest),
    pub set_up: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest),
    pub tear_down: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest),
    pub test_body: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest),
    pub setup: unsafe fn(*mut HeapGrowingTestIncrementalGCFinalizedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTestIncrementalGCFinalizedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTestIncrementalGCFinalizedTestVtable {
        destroy: HeapGrowingTestIncrementalGCFinalizedTest::destroy,
        delete: |p0| unsafe {
            HeapGrowingTestIncrementalGCFinalizedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapGrowingTestIncrementalGCFinalizedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
