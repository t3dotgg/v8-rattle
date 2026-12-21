// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-growing-unittest.cc

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapResourceConstraints, HeapSweepingType};
use crate::include::cppgc::platform::Platform;
use crate::lib::functional::{__policy_storage, function, function_2, function_3, function_6};
use crate::lib::memory::{
    UniquePtrHeapGrowingTestConservativeGCInvokedTest, UniquePtrHeapGrowingTestConstantGrowingFactorTest,
    UniquePtrHeapGrowingTestIncrementalGCFinalizedTest, UniquePtrHeapGrowingTestIncrementalGCStartedTest,
    UniquePtrHeapGrowingTestInitialHeapSizeTest, UniquePtrHeapGrowingTestSmallHeapGrowingTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::string::string;
use crate::lib::tuple::{TupleMatcher, tuple_0};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::unreachable;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::MB;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::lib::tuple::{TupleEmbedderStackState, TupleFnFunctionRef, TupleGCConfig};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    FieldMatcher, field,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    BuiltInDefaultValue, BuiltInDefaultValueBool, BuiltInDefaultValueUsize,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::N__STATIC;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, Mock, MockSpec, expect_call_2,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollector {
    pub base: GarbageCollector,
    pub stats_collector: Ptr<StatsCollector>,
    pub live_bytes: usize,
    pub callcount: usize,
}

rt::derives!(FakeGarbageCollector, base: GarbageCollector);

impl FakeGarbageCollector {
    #[inline]
    pub unsafe fn new(stats_collector: Ptr<StatsCollector>) -> Self {
        let mut this = Self { base: GarbageCollector::new(), stats_collector, live_bytes: 0, callcount: 0 };
        this.vptr = Ptr::new(rt::table!(FAKE_GARBAGE_COLLECTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_live_bytes(&self, live_bytes: usize) { self.m().live_bytes = live_bytes; }

    #[inline]
    pub unsafe fn collect_garbage(&self, config: GCConfig) {
        self.stats_collector.notify_marking_started(
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        self.stats_collector.notify_marking_completed(self.live_bytes);
        self.stats_collector.notify_sweeping_completed(HeapSweepingType::Atomic);
        self.m().callcount = self.callcount.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(&self, config: GCConfig) { unreachable!() }

    #[inline]
    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool { unreachable!() }

    #[inline]
    pub unsafe fn epoch(&self) -> usize { self.callcount }

    #[inline]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> { optional_2::new() }

    #[inline]
    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {}

    #[inline]
    pub unsafe fn clear_overridden_stack_state(&self) {}

    #[inline]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut FakeGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const FakeGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const FakeGarbageCollector) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut FakeGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut FakeGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut FakeGarbageCollector) -> optional_2<i32>,
}

pub static FAKE_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<FakeGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FakeGarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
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

rt::derives!(MockGarbageCollector, base: GarbageCollector);

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<GarbageCollector>().m() = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_GARBAGE_COLLECTOR_VTABLE));
        self.gmock01_collect_garbage_61.construct_14();
        self.gmock01_start_incremental_garbage_collection_62.construct_14();
        self.gmock01_retry_allocate_63.construct_2();
        self.gmock10_epoch_64.construct_6();
        self.gmock10_overridden_stack_state_66.construct_4();
        self.gmock01_set_override_stack_state_67.construct_13();
        self.gmock00_clear_overridden_stack_state_68.construct_12();
        self.gmock00_update_allocation_timeout_70.construct_5();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_GARBAGE_COLLECTOR_VTABLE));
        self.gmock00_update_allocation_timeout_70.destroy::<tuple_0, tuple_0, function_3<optional_2<i32>>>();
        self.gmock00_clear_overridden_stack_state_68.destroy::<tuple_0, tuple_0, function_6>();
        self.gmock01_set_override_stack_state_67.destroy::<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, function<*const __policy_storage, i32>>();
        self.gmock10_overridden_stack_state_66
            .destroy::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>();
        self.gmock10_epoch_64.destroy::<tuple_0, tuple_0, function_3<usize>>();
        self.gmock01_retry_allocate_63.destroy::<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>();
        self.gmock01_start_incremental_garbage_collection_62.destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>();
        self.gmock01_collect_garbage_61.destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>();
    }

    #[inline]
    pub unsafe fn collect_garbage(&self, gmock_a0: GCConfig) {
        self.gmock01_collect_garbage_61.set_owner_and_name(self.p().cast(), c"CollectGarbage".p());
        self.gmock01_collect_garbage_61.invoke::<_, _, *mut GCConfig>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<GCConfig>>>>,
        gmock_a0: Ptr<Matcher<GCConfig>>,
    ) {
        self.gmock01_collect_garbage_61.register_owner(self.p().cast());
        self.gmock01_collect_garbage_61.with(ret, Ptr::to(&mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(&self, gmock_a0: GCConfig) {
        self.gmock01_start_incremental_garbage_collection_62
            .set_owner_and_name(self.p().cast(), c"StartIncrementalGarbageCollection".p());
        self.gmock01_start_incremental_garbage_collection_62.invoke::<_, _, *mut GCConfig>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_start_incremental_garbage_collection(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<GCConfig>>>>,
        gmock_a0: Ptr<Matcher<GCConfig>>,
    ) {
        self.gmock01_start_incremental_garbage_collection_62.register_owner(self.p().cast());
        self.gmock01_start_incremental_garbage_collection_62
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn retry_allocate(&self, gmock_a0: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        self.gmock01_retry_allocate_63.set_owner_and_name(self.p().cast(), c"RetryAllocate".p());
        self.gmock01_retry_allocate_63
            .invoke_3::<_, bool, _, FunctionRef<unsafe fn(usize) -> bool>, BuiltInDefaultValueBool>(gmock_a0)
    }

    #[inline]
    pub unsafe fn epoch(&self) -> usize {
        self.gmock10_epoch_64.set_owner_and_name(self.p().cast(), c"epoch".p());
        self.gmock10_epoch_64.invoke_2::<usize, usize, BuiltInDefaultValueUsize>()
    }

    #[inline]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        self.gmock10_overridden_stack_state_66.set_owner_and_name(self.p().cast(), c"overridden_stack_state".p());
        self.gmock10_overridden_stack_state_66.invoke_2::<optional_2<EmbedderStackState>, optional_2<EmbedderStackState>, BuiltInDefaultValue<optional_2<EmbedderStackState>>>()
    }

    #[inline]
    pub unsafe fn set_override_stack_state(&self, gmock_a0: EmbedderStackState) {
        self.gmock01_set_override_stack_state_67.set_owner_and_name(self.p().cast(), c"set_override_stack_state".p());
        self.gmock01_set_override_stack_state_67.invoke::<_, _, i32>(gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(&self) {
        self.gmock00_clear_overridden_stack_state_68
            .set_owner_and_name(self.p().cast(), c"clear_overridden_stack_state".p());
        self.gmock00_clear_overridden_stack_state_68.invoke_fn();
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> {
        self.gmock00_update_allocation_timeout_70.set_owner_and_name(self.p().cast(), c"UpdateAllocationTimeout".p());
        self.gmock00_update_allocation_timeout_70
            .invoke_2::<optional_2<i32>, optional_2<i32>, BuiltInDefaultValue<optional_2<i32>>>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut MockGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut MockGarbageCollector) -> optional_2<i32>,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::destroy(&*this) }
}

pub static MOCK_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<MockGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockGarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
        },
    },));

pub unsafe fn fake_allocate(stats_collector: Ptr<StatsCollector>, bytes: usize) {
    stats_collector.notify_allocation(bytes);
    stats_collector.notify_safe_point_for_conservative_collection();
}

pub static NO_PLATFORM: rt::Const<Ptr<Platform>> = rt::Const::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTestConservativeGCInvokedTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestConservativeGCInvokedTest, base: Test);

impl HeapGrowingTestConservativeGCInvokedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        rt::object!(
            growing = HeapGrowing::construct(
                gc.cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        expect_call_2!(gc, c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc", 94);
        fake_allocate(stats_collector, 100 * MB);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCInvoked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 83), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestConservativeGCInvokedTest>(TestFactoryImpl::<HeapGrowingTestConservativeGCInvokedTest>::new_heap_growing_test_conservative_gc_invoked_test())).0).release().cast())
    };
}

impl HeapGrowingTestConservativeGCInvokedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_CONSERVATIVE_GC_INVOKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestConservativeGCInvokedTestVtable {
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
pub struct HeapGrowingTestInitialHeapSizeTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestInitialHeapSizeTest, base: Test);

impl HeapGrowingTestInitialHeapSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let mut constraints = HeapResourceConstraints::new();
        // Use larger size to avoid running into small heap optimizations.
        let object_size: usize = 10 * HeapGrowing::MIN_LIMIT_INCREASE;
        constraints.initial_heap_size_bytes = object_size;
        rt::object!(
            growing = HeapGrowing::construct(
                gc.cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        fake_allocate(stats_collector, 10 * HeapGrowing::MIN_LIMIT_INCREASE - 1);
        expect_call_2!(gc, c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc", 111);
        fake_allocate(stats_collector, object_size);
    }
}

pub static HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_initial_heap_size_test_test_info() {
    *HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InitialHeapSize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    98,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                98,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                98,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestInitialHeapSizeTest>(
                    TestFactoryImpl::<HeapGrowingTestInitialHeapSizeTest>::new_heap_growing_test_initial_heap_size_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapGrowingTestInitialHeapSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_INITIAL_HEAP_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestInitialHeapSizeTestVtable {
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
pub struct HeapGrowingTestConstantGrowingFactorTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestConstantGrowingFactorTest, base: Test);

impl HeapGrowingTestConstantGrowingFactorTest {
    pub unsafe fn test_body(&self) {
        // Use larger size to avoid running into small heap optimizations.
        let object_size: usize = 10 * HeapGrowing::MIN_LIMIT_INCREASE;
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = HeapGrowing::MIN_LIMIT_INCREASE;
        rt::object!(
            growing = HeapGrowing::construct(
                gc.p().cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut gc.epoch()),
            u32,
            usize,
            c"0u",
            c"gc.epoch()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            126
        );
        gc.set_live_bytes(object_size);
        fake_allocate(stats_collector, 10 * HeapGrowing::MIN_LIMIT_INCREASE + 1);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut gc.epoch()),
            u32,
            usize,
            c"1u",
            c"gc.epoch()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            129
        );
        expect_eq_2!(
            Ptr::to(&mut (1.5 * object_size as f64)),
            Ptr::to(&mut growing.limit_for_atomic_gc()),
            f64,
            usize,
            c"1.5 * kObjectSize",
            c"growing.limit_for_atomic_gc()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            130
        );
    }
}

pub static HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_constant_growing_factor_test_test_info() {
    *HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstantGrowingFactor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 115), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestConstantGrowingFactorTest>(TestFactoryImpl::<HeapGrowingTestConstantGrowingFactorTest>::new_heap_growing_test_constant_growing_factor_test())).0).release().cast())
    };
}

impl HeapGrowingTestConstantGrowingFactorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_CONSTANT_GROWING_FACTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestConstantGrowingFactorTestVtable {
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
pub struct HeapGrowingTestSmallHeapGrowingTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestSmallHeapGrowingTest, base: Test);

impl HeapGrowingTestSmallHeapGrowingTest {
    pub unsafe fn test_body(&self) {
        // Larger constant to avoid running into special handling for smaller heaps.
        let large_allocation: usize = 100 * MB;
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = HeapResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        rt::object!(
            growing = HeapGrowing::construct(
                gc.p().cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut gc.epoch()),
            u32,
            usize,
            c"0u",
            c"gc.epoch()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            144
        );
        gc.set_live_bytes(1);
        fake_allocate(stats_collector, large_allocation);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut gc.epoch()),
            u32,
            usize,
            c"1u",
            c"gc.epoch()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            147
        );
        expect_eq_2!(
            Ptr::to(&mut (1 + HeapGrowing::MIN_LIMIT_INCREASE)),
            Ptr::to(&mut growing.limit_for_atomic_gc()),
            usize,
            usize,
            c"1 + HeapGrowing::kMinLimitIncrease",
            c"growing.limit_for_atomic_gc()",
            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc",
            148
        );
    }
}

pub static HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_small_heap_growing_test_test_info() {
    *HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallHeapGrowing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 133), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestSmallHeapGrowingTest>(TestFactoryImpl::<HeapGrowingTestSmallHeapGrowingTest>::new_heap_growing_test_small_heap_growing_test())).0).release().cast())
    };
}

impl HeapGrowingTestSmallHeapGrowingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_SMALL_HEAP_GROWING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestSmallHeapGrowingTestVtable {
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
pub struct HeapGrowingTestIncrementalGCStartedTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestIncrementalGCStartedTest, base: Test);

impl HeapGrowingTestIncrementalGCStartedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let constraints = HeapResourceConstraints::new();
        rt::object!(
            growing = HeapGrowing::construct(
                gc.cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            ({
                field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                t.live().to_matcher::<GCConfig, GCConfig>(t_2.p());
                gc.gmock_collect_garbage(t_3.p(), t_2.live());
                t_3.live()
            })
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                160,
                c"gc".p(),
                c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))".p(),
            )
            .times_i32(0);
        }
        {
            rt::temp!(t, Matcher<GCConfig>);
            t.p().construct_from_value_void(N__STATIC.p());
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            gc.gmock_start_incremental_garbage_collection(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                    162,
                    c"gc".p(),
                    c"StartIncrementalGarbageCollection(::testing::_)".p(),
                );
        }
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        fake_allocate(stats_collector, growing.limit_for_atomic_gc().wrapping_sub(1));
    }
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_incremental_gc_started_test_test_info() {
    *HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalGCStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 151), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestIncrementalGCStartedTest>(TestFactoryImpl::<HeapGrowingTestIncrementalGCStartedTest>::new_heap_growing_test_incremental_gc_started_test())).0).release().cast())
    };
}

impl HeapGrowingTestIncrementalGCStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_INCREMENTAL_GC_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestIncrementalGCStartedTestVtable {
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
pub struct HeapGrowingTestIncrementalGCFinalizedTest {
    pub base: Test,
}

rt::derives!(HeapGrowingTestIncrementalGCFinalizedTest, base: Test);

impl HeapGrowingTestIncrementalGCFinalizedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stats_collector = StatsCollector::construct(*NO_PLATFORM.p()));
        rt::object!(gc = MockGarbageCollector::construct());
        let constraints = HeapResourceConstraints::new();
        rt::object!(
            growing = HeapGrowing::construct(
                gc.cast(),
                stats_collector,
                constraints,
                HeapMarkingType::IncrementalAndConcurrent,
                HeapSweepingType::IncrementalAndConcurrent
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            ({
                field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                t.live().to_matcher::<GCConfig, GCConfig>(t_2.p());
                gc.gmock_collect_garbage(t_3.p(), t_2.live());
                t_3.live()
            })
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                176,
                c"gc".p(),
                c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))".p(),
            )
            .times_i32(0);
        }
        {
            rt::temp!(t, Matcher<GCConfig>);
            t.p().construct_from_value_void(N__STATIC.p());
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            gc.gmock_start_incremental_garbage_collection(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                    178,
                    c"gc".p(),
                    c"StartIncrementalGarbageCollection(::testing::_)".p(),
                );
        }
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        let bytes_for_incremental_gc = growing.limit_for_atomic_gc().wrapping_sub(1);
        fake_allocate(stats_collector, bytes_for_incremental_gc);
        Mock::verify_and_clear_expectations(gc.cast());
        expect_call_2!(gc, c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc", 185);
        {
            rt::temp!(t, Matcher<GCConfig>);
            t.p().construct_from_value_void(N__STATIC.p());
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            gc.gmock_start_incremental_garbage_collection(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(),
                    186,
                    c"gc".p(),
                    c"StartIncrementalGarbageCollection(::testing::_)".p(),
                )
                .times_i32(0);
        }
        // Allocate the rest needed to trigger atomic gc ().
        fake_allocate(stats_collector, StatsCollector::ALLOCATION_THRESHOLD_BYTES);
    }
}

pub static HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_growing_test_incremental_gc_finalized_test_test_info() {
    *HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapGrowingTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalGCFinalized".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 167), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapGrowingTestIncrementalGCFinalizedTest>(TestFactoryImpl::<HeapGrowingTestIncrementalGCFinalizedTest>::new_heap_growing_test_incremental_gc_finalized_test())).0).release().cast())
    };
}

impl HeapGrowingTestIncrementalGCFinalizedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_TEST_INCREMENTAL_GC_FINALIZED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapGrowingTestIncrementalGCFinalizedTestVtable {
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
