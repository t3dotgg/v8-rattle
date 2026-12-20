// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-growing-unittest.cc

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{Heap_ResourceConstraints, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_1cb19;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__optional::optional::optional_EmbedderStackState;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::kMB;
use crate::src::heap::cppgc_internal::heap_config::{GCConfig, collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::heap_growing::HeapGrowing;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_1000_712_b1000, __Cr_unique_ptr_09b4_fe3265cce8b209b4, make_unique_350e, make_unique_58f4,
    make_unique_825a, make_unique_a652, make_unique_f5c1, unique_ptr_2467, unique_ptr_347c, unique_ptr_87dc,
    unique_ptr_ac48, unique_ptr_d7fe,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::Field_GCConfig_01c3;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_FunctionMocker_fn_0e7dd, internal_FunctionMocker_fn_491d5, internal_FunctionMocker_fn_539a5,
    internal_FunctionMocker_fn_68340, internal_FunctionMocker_fn_8cdf7, internal_FunctionMocker_fn_b7364,
    internal_FunctionMocker_fn_be2e8, internal_MockSpec_fn_a2b42, internal_TypedExpectation_fn_a107c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_GCConfig, PolymorphicMatcher_a673,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::unused__;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Mock, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollector_vtable {
    pub CollectGarbage: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut FakeGarbageCollector, GCConfig),
    pub RetryAllocate: unsafe fn(*mut FakeGarbageCollector, base_FunctionRef_fn_1cb19) -> bool,
    pub epoch: unsafe fn(*const FakeGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const FakeGarbageCollector) -> optional_EmbedderStackState,
    pub set_override_stack_state: unsafe fn(*mut FakeGarbageCollector, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut FakeGarbageCollector),
    pub UpdateAllocationTimeout: unsafe fn(*mut FakeGarbageCollector) -> optional_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeGarbageCollector {
    pub base: GarbageCollector,
    pub stats_collector_: *mut StatsCollector,
    pub live_bytes_: usize,
    pub callcount_: usize,
}

pub static FakeGarbageCollector_VTABLE: rt::Const<(rt::VTable<FakeGarbageCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FakeGarbageCollector_vtable {
            CollectGarbage: FakeGarbageCollector::CollectGarbage,
            StartIncrementalGarbageCollection: FakeGarbageCollector::StartIncrementalGarbageCollection,
            RetryAllocate: FakeGarbageCollector::RetryAllocate,
            epoch: FakeGarbageCollector::epoch,
            overridden_stack_state: FakeGarbageCollector::overridden_stack_state,
            set_override_stack_state: FakeGarbageCollector::set_override_stack_state,
            clear_overridden_stack_state: FakeGarbageCollector::clear_overridden_stack_state,
            UpdateAllocationTimeout: FakeGarbageCollector::UpdateAllocationTimeout,
        },
    },));

impl FakeGarbageCollector {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector) -> Self {
        let mut this =
            Self { base: GarbageCollector::new(), stats_collector_: stats_collector, live_bytes_: 0, callcount_: 0 };
        this.base.vptr = &raw const FakeGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn SetLiveBytes(this: *mut Self, live_bytes: usize) { (*this).live_bytes_ = live_bytes; }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self, config: GCConfig) {
        StatsCollector::NotifyMarkingStarted(
            (*this).stats_collector_,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted((*this).stats_collector_, (*this).live_bytes_);
        StatsCollector::NotifySweepingCompleted((*this).stats_collector_, heap_sweeping_type::kAtomic);
        (*this).callcount_ = (*this).callcount_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, config: GCConfig) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn RetryAllocate(this: *mut Self, allocate: base_FunctionRef_fn_1cb19) -> bool {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize { (*this).callcount_ }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional_EmbedderStackState {
        optional_EmbedderStackState::new()
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, state: EmbedderStackState) {}

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {}

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> optional_i32 {
        optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector_vtable {
    pub CollectGarbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub RetryAllocate: unsafe fn(*mut MockGarbageCollector, base_FunctionRef_fn_1cb19) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional_EmbedderStackState,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub UpdateAllocationTimeout: unsafe fn(*mut MockGarbageCollector) -> optional_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector {
    pub base: GarbageCollector,
    pub gmock01_CollectGarbage_61: internal_FunctionMocker_fn_b7364,
    pub gmock01_StartIncrementalGarbageCollection_62: internal_FunctionMocker_fn_b7364,
    pub gmock01_RetryAllocate_63: internal_FunctionMocker_fn_68340,
    pub gmock10_epoch_64: internal_FunctionMocker_fn_8cdf7,
    pub gmock10_overridden_stack_state_66: internal_FunctionMocker_fn_491d5,
    pub gmock01_set_override_stack_state_67: internal_FunctionMocker_fn_539a5,
    pub gmock00_clear_overridden_stack_state_68: internal_FunctionMocker_fn_0e7dd,
    pub gmock00_UpdateAllocationTimeout_70: internal_FunctionMocker_fn_be2e8,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::dtor(this) }
}

pub static MockGarbageCollector_VTABLE: rt::Const<(rt::VTable<MockGarbageCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockGarbageCollector_vtable {
            CollectGarbage: MockGarbageCollector::CollectGarbage,
            StartIncrementalGarbageCollection: MockGarbageCollector::StartIncrementalGarbageCollection,
            RetryAllocate: MockGarbageCollector::RetryAllocate,
            epoch: MockGarbageCollector::epoch,
            overridden_stack_state: MockGarbageCollector::overridden_stack_state,
            set_override_stack_state: MockGarbageCollector::set_override_stack_state,
            clear_overridden_stack_state: MockGarbageCollector::clear_overridden_stack_state,
            UpdateAllocationTimeout: MockGarbageCollector::UpdateAllocationTimeout,
        },
    },));

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const MockGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_b7364::ctor(&raw mut (*this).gmock01_CollectGarbage_61);
        internal_FunctionMocker_fn_b7364::ctor(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_62);
        internal_FunctionMocker_fn_68340::ctor(&raw mut (*this).gmock01_RetryAllocate_63);
        internal_FunctionMocker_fn_8cdf7::ctor(&raw mut (*this).gmock10_epoch_64);
        internal_FunctionMocker_fn_491d5::ctor(&raw mut (*this).gmock10_overridden_stack_state_66);
        internal_FunctionMocker_fn_539a5::ctor(&raw mut (*this).gmock01_set_override_stack_state_67);
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
        internal_FunctionMocker_fn_be2e8::ctor(&raw mut (*this).gmock00_UpdateAllocationTimeout_70);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_be2e8::dtor(&raw mut (*this).gmock00_UpdateAllocationTimeout_70);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
        internal_FunctionMocker_fn_539a5::dtor(&raw mut (*this).gmock01_set_override_stack_state_67);
        internal_FunctionMocker_fn_491d5::dtor(&raw mut (*this).gmock10_overridden_stack_state_66);
        internal_FunctionMocker_fn_8cdf7::dtor(&raw mut (*this).gmock10_epoch_64);
        internal_FunctionMocker_fn_68340::dtor(&raw mut (*this).gmock01_RetryAllocate_63);
        internal_FunctionMocker_fn_b7364::dtor(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_62);
        internal_FunctionMocker_fn_b7364::dtor(&raw mut (*this).gmock01_CollectGarbage_61);
    }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_CollectGarbage_61.base,
            this as *const rt::c_void,
            c"CollectGarbage".as_ptr(),
        );
        internal_FunctionMocker_fn_b7364::Invoke(&raw mut (*this).gmock01_CollectGarbage_61, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_CollectGarbage(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher_GCConfig,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_CollectGarbage_61.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_b7364::With(
            ret,
            &raw mut (*this).gmock01_CollectGarbage_61,
            &mut rt::scoped(Matcher_GCConfig::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_62.base,
            this as *const rt::c_void,
            c"StartIncrementalGarbageCollection".as_ptr(),
        );
        internal_FunctionMocker_fn_b7364::Invoke(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_62,
            gmock_a0,
        );
    }

    #[inline]
    pub unsafe fn gmock_StartIncrementalGarbageCollection(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher_GCConfig,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_62.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_b7364::With(
            ret,
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_62,
            &mut rt::scoped(Matcher_GCConfig::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn RetryAllocate(this: *mut Self, gmock_a0: base_FunctionRef_fn_1cb19) -> bool {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_RetryAllocate_63.base,
            this as *const rt::c_void,
            c"RetryAllocate".as_ptr(),
        );
        internal_FunctionMocker_fn_68340::Invoke(&raw mut (*this).gmock01_RetryAllocate_63, gmock_a0)
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_epoch_64.base,
            this as *const rt::c_void,
            c"epoch".as_ptr(),
        );
        internal_FunctionMocker_fn_8cdf7::Invoke(&raw mut (*(this as *mut Self)).gmock10_epoch_64)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional_EmbedderStackState {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_66.base,
            this as *const rt::c_void,
            c"overridden_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_491d5::Invoke(&raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_66)
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, gmock_a0: EmbedderStackState) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_set_override_stack_state_67.base,
            this as *const rt::c_void,
            c"set_override_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_539a5::Invoke(&raw mut (*this).gmock01_set_override_stack_state_67, gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_clear_overridden_stack_state_68.base,
            this as *const rt::c_void,
            c"clear_overridden_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_clear_overridden_stack_state_68);
    }

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> optional_i32 {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_UpdateAllocationTimeout_70.base,
            this as *const rt::c_void,
            c"UpdateAllocationTimeout".as_ptr(),
        );
        internal_FunctionMocker_fn_be2e8::Invoke(&raw mut (*this).gmock00_UpdateAllocationTimeout_70)
    }
}

pub unsafe fn FakeAllocate(stats_collector: *mut StatsCollector, bytes: usize) {
    StatsCollector::NotifyAllocation(stats_collector, bytes);
    StatsCollector::NotifySafePointForConservativeCollection(stats_collector);
}

pub static kNoPlatform: rt::Const<*mut Platform> = rt::Const::new(std::ptr::null_mut::<Platform>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_ConservativeGCInvoked_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_ConservativeGCInvoked_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_ConservativeGCInvoked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_ConservativeGCInvoked_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_ConservativeGCInvoked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_ConservativeGCInvoked_Test_vtable {
        destroy: HeapGrowingTest_ConservativeGCInvoked_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_ConservativeGCInvoked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_ConservativeGCInvoked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_ConservativeGCInvoked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_ConservativeGCInvoked_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut constraints = Heap_ResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                94,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            )
        };
        FakeAllocate(stats_collector, 100 * kMB);
    }
}

pub static HeapGrowingTest_ConservativeGCInvoked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_ConservativeGCInvoked_Test_test_info_() {
    *HeapGrowingTest_ConservativeGCInvoked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac48);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCInvoked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                83,
            ),
            unique_ptr_ac48::release({
                *t_4.p() = make_unique_350e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_ConservativeGCInvoked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_InitialHeapSize_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_InitialHeapSize_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_InitialHeapSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_InitialHeapSize_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_InitialHeapSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_InitialHeapSize_Test_vtable {
        destroy: HeapGrowingTest_InitialHeapSize_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_InitialHeapSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_InitialHeapSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_InitialHeapSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_InitialHeapSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut constraints = Heap_ResourceConstraints::new();
        // Use larger size to avoid running into small heap optimizations.
        let kObjectSize: usize = 10 * HeapGrowing::kMinLimitIncrease;
        constraints.initial_heap_size_bytes = kObjectSize;
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        FakeAllocate(stats_collector, kObjectSize.wrapping_sub(1));
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                111,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            )
        };
        FakeAllocate(stats_collector, kObjectSize);
    }
}

pub static HeapGrowingTest_InitialHeapSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_InitialHeapSize_Test_test_info_() {
    *HeapGrowingTest_InitialHeapSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2467);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitialHeapSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_2467::release({
                *t_4.p() = make_unique_f5c1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_InitialHeapSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_ConstantGrowingFactor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_ConstantGrowingFactor_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_ConstantGrowingFactor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_ConstantGrowingFactor_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_ConstantGrowingFactor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_ConstantGrowingFactor_Test_vtable {
        destroy: HeapGrowingTest_ConstantGrowingFactor_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_ConstantGrowingFactor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_ConstantGrowingFactor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_ConstantGrowingFactor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_ConstantGrowingFactor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use larger size to avoid running into small heap optimizations.
        let kObjectSize: usize = 10 * HeapGrowing::kMinLimitIncrease;
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = Heap_ResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = HeapGrowing::kMinLimitIncrease;
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            &raw mut gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &0,
                &FakeGarbageCollector::epoch(&raw const gc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        FakeGarbageCollector::SetLiveBytes(&raw mut gc, kObjectSize);
        FakeAllocate(stats_collector, kObjectSize.wrapping_add(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &1,
                &FakeGarbageCollector::epoch(&raw const gc),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_usize(
                &raw mut gtest_ar,
                c"1.5 * kObjectSize".as_ptr(),
                c"growing.limit_for_atomic_gc()".as_ptr(),
                &(1.5 * kObjectSize as f64),
                &HeapGrowing::limit_for_atomic_gc(&raw const growing),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static HeapGrowingTest_ConstantGrowingFactor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_ConstantGrowingFactor_Test_test_info_() {
    *HeapGrowingTest_ConstantGrowingFactor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_09b4_fe3265cce8b209b4);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstantGrowingFactor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                115,
            ),
            __Cr_unique_ptr_09b4_fe3265cce8b209b4::release({
                *t_4.p() = make_unique_58f4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_ConstantGrowingFactor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_SmallHeapGrowing_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_SmallHeapGrowing_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_SmallHeapGrowing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_SmallHeapGrowing_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_SmallHeapGrowing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_SmallHeapGrowing_Test_vtable {
        destroy: HeapGrowingTest_SmallHeapGrowing_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_SmallHeapGrowing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_SmallHeapGrowing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_SmallHeapGrowing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_SmallHeapGrowing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Larger constant to avoid running into special handling for smaller heaps.
        let kLargeAllocation: usize = 100 * kMB;
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        let mut gc = FakeGarbageCollector::new(stats_collector);
        let mut constraints = Heap_ResourceConstraints::new();
        // Force GC at the first update.
        constraints.initial_heap_size_bytes = 1;
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            &raw mut gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &0,
                &FakeGarbageCollector::epoch(&raw const gc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        FakeGarbageCollector::SetLiveBytes(&raw mut gc, 1);
        FakeAllocate(stats_collector, kLargeAllocation);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc.epoch()".as_ptr(),
                &1,
                &FakeGarbageCollector::epoch(&raw const gc),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1 + HeapGrowing::kMinLimitIncrease".as_ptr(),
                c"growing.limit_for_atomic_gc()".as_ptr(),
                &(1 + HeapGrowing::kMinLimitIncrease),
                &HeapGrowing::limit_for_atomic_gc(&raw const growing),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static HeapGrowingTest_SmallHeapGrowing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_SmallHeapGrowing_Test_test_info_() {
    *HeapGrowingTest_SmallHeapGrowing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7fe);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallHeapGrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_d7fe::release({
                *t_4.p() = make_unique_825a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_SmallHeapGrowing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_IncrementalGCStarted_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_IncrementalGCStarted_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_IncrementalGCStarted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_IncrementalGCStarted_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_IncrementalGCStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_IncrementalGCStarted_Test_vtable {
        destroy: HeapGrowingTest_IncrementalGCStarted_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_IncrementalGCStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_IncrementalGCStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_IncrementalGCStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_IncrementalGCStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let constraints = Heap_ResourceConstraints::new();
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_TypedExpectation_fn_a107c::Times(
                internal_MockSpec_fn_a2b42::InternalExpectedAt(
                    internal_MockSpec_fn_a2b42::call(
                        t_1.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    160,
                    c"gc".as_ptr(),
                    c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                        .as_ptr(),
                ),
                0,
            )
        };
        {
            rt::temp!(t_6, Matcher_GCConfig);
            rt::temp!(t_5, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_5.p(), gc, {
                Matcher_GCConfig::ctor_AnythingMatcher_ref_void(t_6.p(), unused__.p());
                t_6.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_5.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                162,
                c"gc".as_ptr(),
                c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
            )
        };
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        FakeAllocate(stats_collector, HeapGrowing::limit_for_atomic_gc(&raw const growing).wrapping_sub(1));
    }
}

pub static HeapGrowingTest_IncrementalGCStarted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_IncrementalGCStarted_Test_test_info_() {
    *HeapGrowingTest_IncrementalGCStarted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_87dc);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalGCStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_87dc::release({
                *t_4.p() = __Cr_make_unique_1000_712_b1000();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_IncrementalGCStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_IncrementalGCFinalized_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingTest_IncrementalGCFinalized_Test_vtable {
    pub destroy: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test),
    pub delete: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test),
    pub SetUp: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test),
    pub TearDown: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test),
    pub TestBody: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test),
    pub Setup: unsafe fn(*mut HeapGrowingTest_IncrementalGCFinalized_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapGrowingTest_IncrementalGCFinalized_Test_VTABLE: rt::Const<(
    rt::VTable<HeapGrowingTest_IncrementalGCFinalized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingTest_IncrementalGCFinalized_Test_vtable {
        destroy: HeapGrowingTest_IncrementalGCFinalized_Test::dtor,
        delete: |p0| unsafe {
            HeapGrowingTest_IncrementalGCFinalized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapGrowingTest_IncrementalGCFinalized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapGrowingTest_IncrementalGCFinalized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapGrowingTest_IncrementalGCFinalized_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(stats_collector, StatsCollector);
        StatsCollector::ctor(stats_collector, *kNoPlatform.p());
        let _stats_collector = rt::guard(stats_collector);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let constraints = Heap_ResourceConstraints::new();
        let mut growing = rt::room!(HeapGrowing);
        HeapGrowing::ctor(
            &raw mut growing,
            gc as *mut GarbageCollector,
            stats_collector,
            constraints,
            heap_marking_type::kIncrementalAndConcurrent,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        let _growing = rt::guard(&raw mut growing);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_TypedExpectation_fn_a107c::Times(
                internal_MockSpec_fn_a2b42::InternalExpectedAt(
                    internal_MockSpec_fn_a2b42::call(
                        t_1.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    176,
                    c"gc".as_ptr(),
                    c"CollectGarbage(::testing::Field(&GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                        .as_ptr(),
                ),
                0,
            )
        };
        {
            rt::temp!(t_6, Matcher_GCConfig);
            rt::temp!(t_5, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_5.p(), gc, {
                Matcher_GCConfig::ctor_AnythingMatcher_ref_void(t_6.p(), unused__.p());
                t_6.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_5.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                178,
                c"gc".as_ptr(),
                c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
            )
        };
        // Allocate 1 byte less the limit for atomic gc to trigger incremental gc.
        let bytes_for_incremental_gc: usize = HeapGrowing::limit_for_atomic_gc(&raw const growing).wrapping_sub(1);
        FakeAllocate(stats_collector, bytes_for_incremental_gc);
        Mock::VerifyAndClearExpectations(gc as *mut rt::c_void);
        {
            rt::temp!(t_10, PolymorphicMatcher_a673);
            rt::temp!(t_9, Matcher_GCConfig);
            rt::temp!(t_8, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_8.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_9.p(), {
                    Field_GCConfig_01c3(t_10.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_10.live()
                });
                t_9.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_8.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                185,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            )
        };
        {
            rt::temp!(t_13, Matcher_GCConfig);
            rt::temp!(t_12, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_12.p(), gc, {
                Matcher_GCConfig::ctor_AnythingMatcher_ref_void(t_13.p(), unused__.p());
                t_13.live()
            });
            internal_TypedExpectation_fn_a107c::Times(
                internal_MockSpec_fn_a2b42::InternalExpectedAt(
                    internal_MockSpec_fn_a2b42::call(
                        t_12.live(),
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                    c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                    186,
                    c"gc".as_ptr(),
                    c"StartIncrementalGarbageCollection(::testing::_)".as_ptr(),
                ),
                0,
            )
        };
        // Allocate the rest needed to trigger atomic gc ().
        FakeAllocate(stats_collector, StatsCollector::kAllocationThresholdBytes);
    }
}

pub static HeapGrowingTest_IncrementalGCFinalized_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapGrowingTest_IncrementalGCFinalized_Test_test_info_() {
    *HeapGrowingTest_IncrementalGCFinalized_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_347c);
        string::ctor_0(t_1.p(), c"HeapGrowingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalGCFinalized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/heap-growing-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_347c::release({
                *t_4.p() = make_unique_a652();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapGrowingTest_IncrementalGCFinalized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
