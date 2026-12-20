// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stats-collector-unittest.cc

use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_934e_a934e, __Cr_unique_ptr_e0ab_ee0ab, make_unique_T_712, unique_ptr_1171, unique_ptr_18c5,
    unique_ptr_194b, unique_ptr_396d, unique_ptr_7bf6, unique_ptr_8018, unique_ptr_84cf, unique_ptr_9b08,
    unique_ptr_b569, unique_ptr_c6c2, unique_ptr_d3d8, unique_ptr_eb73, unique_ptr_ee30, unique_ptr_f104,
    unique_ptr_f14e,
};
use crate::lib::string::basic_string;
use crate::src::heap::cppgc_internal::heap_config::{collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_AllocationObserver, StatsCollector_kAllocationThresholdBytes_,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperLT_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_StatsCollectorTest;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, UntypedFunctionMockerBase, internal_MockSpec_fn_079f7,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kNoMarkedBytes: usize = 0;

pub const kMinReportedSize: usize = StatsCollector::kAllocationThresholdBytes;

pub static kMinReportedSize_: rt::Const<usize> = rt::Const::new(kMinReportedSize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest {
    pub base: Test,
    pub stats: StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest),
    pub delete: unsafe fn(*mut StatsCollectorTest),
    pub SetUp: unsafe fn(*mut StatsCollectorTest),
    pub TearDown: unsafe fn(*mut StatsCollectorTest),
    pub TestBody: unsafe fn(*mut StatsCollectorTest),
    pub Setup: unsafe fn(*mut StatsCollectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_VTABLE: rt::Const<(rt::VTable<StatsCollectorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatsCollectorTest_vtable {
            destroy: StatsCollectorTest::dtor,
            delete: |p0| unsafe {
                StatsCollectorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StatsCollectorTest_VTABLE.0.0.slots as *const rt::Table;
        StatsCollector::dtor(&raw mut (*this).stats);
        Test::dtor(this as *mut Test);
    }
}

pub static StatsCollectorTest_kNoPlatform: rt::Const<*mut Platform> = rt::Const::new(std::ptr::null_mut::<Platform>());

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StatsCollectorTest_VTABLE.0.0.slots as *const rt::Table;
        StatsCollector::ctor(&raw mut (*this).stats, *StatsCollectorTest_kNoPlatform.p());
    }

    #[inline]
    pub unsafe fn FakeAllocate(this: *mut Self, bytes: usize) {
        StatsCollector::NotifyAllocation(&raw mut (*this).stats, bytes);
        StatsCollector::NotifySafePointForConservativeCollection(&raw mut (*this).stats);
    }

    #[inline]
    pub unsafe fn FakeFree(this: *mut Self, bytes: usize) {
        StatsCollector::NotifyExplicitFree(&raw mut (*this).stats, bytes);
        StatsCollector::NotifySafePointForConservativeCollection(&raw mut (*this).stats);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_NoMarkedBytes_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_NoMarkedBytes_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test),
    pub Setup: unsafe fn(*mut StatsCollectorTest_NoMarkedBytes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_NoMarkedBytes_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_NoMarkedBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_NoMarkedBytes_Test_vtable {
        destroy: StatsCollectorTest_NoMarkedBytes_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_NoMarkedBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_NoMarkedBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_NoMarkedBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr = &raw const StatsCollectorTest_NoMarkedBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, kNoMarkedBytes);
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        let event = *StatsCollector::GetPreviousEventForTesting(&raw const (*this).base.stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"event.marked_bytes".as_ptr(),
                &0,
                &raw const event.marked_bytes,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static StatsCollectorTest_NoMarkedBytes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_NoMarkedBytes_Test_test_info_() {
    *StatsCollectorTest_NoMarkedBytes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoMarkedBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_c6c2::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_NoMarkedBytes_Test>>(TestFactoryImpl::<
                        StatsCollectorTest_NoMarkedBytes_Test,
                    >::internal_new_2fdac(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_NoMarkedBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_EventPrevGCMarkedObjectSize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test),
    pub Setup:
        unsafe fn(*mut StatsCollectorTest_EventPrevGCMarkedObjectSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_vtable {
        destroy: StatsCollectorTest_EventPrevGCMarkedObjectSize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_EventPrevGCMarkedObjectSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_EventPrevGCMarkedObjectSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_EventPrevGCMarkedObjectSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, 1024);
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        let event = *StatsCollector::GetPreviousEventForTesting(&raw const (*this).base.stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"event.marked_bytes".as_ptr(),
                &1024,
                &raw const event.marked_bytes,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_test_info_() {
    *StatsCollectorTest_EventPrevGCMarkedObjectSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bf6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EventPrevGCMarkedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_7bf6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_EventPrevGCMarkedObjectSize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_EventPrevGCMarkedObjectSize_Test>::internal_new_3eaae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_EventPrevGCMarkedObjectSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_vtable {
        destroy: StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kObjectSize: usize = 17;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"StatsCollector::kAllocationThresholdBytes".as_ptr(),
                &raw const kObjectSize,
                StatsCollector_kAllocationThresholdBytes_.p(),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kObjectSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_test_info_() {
    *StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationNoReportBelowAllocationThresholdBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                60,
            ),
            unique_ptr_d3d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test,
                >::internal_new_a59a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AllocationNoReportBelowAllocationThresholdBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_vtable {
        destroy: StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kObjectSize = StatsCollector::kAllocationThresholdBytes;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"StatsCollector::kAllocationThresholdBytes".as_ptr(),
                &raw const kObjectSize,
                StatsCollector_kAllocationThresholdBytes_.p(),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kObjectSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &raw const kObjectSize,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_test_info_() {
    *StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f14e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlllocationReportAboveAllocationThresholdBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_f14e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test,
                >::internal_new_ddee9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AlllocationReportAboveAllocationThresholdBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_InitialAllocatedObjectSize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_InitialAllocatedObjectSize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test),
    pub Setup:
        unsafe fn(*mut StatsCollectorTest_InitialAllocatedObjectSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_InitialAllocatedObjectSize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_InitialAllocatedObjectSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_InitialAllocatedObjectSize_Test_vtable {
        destroy: StatsCollectorTest_InitialAllocatedObjectSize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_InitialAllocatedObjectSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_InitialAllocatedObjectSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_InitialAllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_InitialAllocatedObjectSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, kNoMarkedBytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_InitialAllocatedObjectSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_InitialAllocatedObjectSize_Test_test_info_() {
    *StatsCollectorTest_InitialAllocatedObjectSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_934e_a934e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitialAllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                74,
            ),
            __Cr_unique_ptr_934e_a934e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_InitialAllocatedObjectSize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_InitialAllocatedObjectSize_Test>::internal_new_35a18(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_InitialAllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test),
    pub Setup: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AllocatedObjectSize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AllocatedObjectSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AllocatedObjectSize_Test_vtable {
        destroy: StatsCollectorTest_AllocatedObjectSize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AllocatedObjectSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AllocatedObjectSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AllocatedObjectSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                kMinReportedSize_.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                kMinReportedSize_.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                kMinReportedSize_.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AllocatedObjectSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AllocatedObjectSize_Test_test_info_() {
    *StatsCollectorTest_AllocatedObjectSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1171);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_1171::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_AllocatedObjectSize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_AllocatedObjectSize_Test>::internal_new_7a418(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_vtable {
        destroy: StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                kMinReportedSize_.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, kNoMarkedBytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_test_info_() {
    *StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eb73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatedObjectSizeNoMarkedBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_eb73::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test>::internal_new_e4491(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AllocatedObjectSizeNoMarkedBytes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_vtable {
        destroy: StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            &raw mut (*this).base.stats,
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                kMinReportedSize_.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyMarkingCompleted(&raw mut (*this).base.stats, kMinReportedSize);
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &(2 * kMinReportedSize),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifySweepingCompleted(&raw mut (*this).base.stats, heap_sweeping_type::kAtomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &(2 * kMinReportedSize),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_test_info_() {
    *StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatedObjectSizeAllocateAfterMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_18c5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test,
                >::internal_new_2e009());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AllocatedObjectSizeAllocateAfterMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAllocationObserver_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut MockAllocationObserver, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut MockAllocationObserver, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut MockAllocationObserver, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut MockAllocationObserver, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut MockAllocationObserver, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAllocationObserver {
    pub base: StatsCollector_AllocationObserver,
    pub gmock01_AllocatedObjectSizeIncreased_124: FunctionMocker,
    pub gmock01_AllocatedObjectSizeDecreased_125: FunctionMocker,
    pub gmock01_ResetAllocatedObjectSize_126: FunctionMocker,
    pub gmock01_AllocatedSizeIncreased_127: FunctionMocker,
    pub gmock01_AllocatedSizeDecreased_128: FunctionMocker,
}

impl rt::Destroy for MockAllocationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockAllocationObserver) { MockAllocationObserver::dtor(this) }
}

pub static MockAllocationObserver_VTABLE: rt::Const<(rt::VTable<MockAllocationObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockAllocationObserver_vtable {
            AllocatedObjectSizeIncreased: MockAllocationObserver::AllocatedObjectSizeIncreased,
            AllocatedObjectSizeDecreased: MockAllocationObserver::AllocatedObjectSizeDecreased,
            ResetAllocatedObjectSize: MockAllocationObserver::ResetAllocatedObjectSize,
            AllocatedSizeIncreased: MockAllocationObserver::AllocatedSizeIncreased,
            AllocatedSizeDecreased: MockAllocationObserver::AllocatedSizeDecreased,
        },
    },));

impl MockAllocationObserver {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut StatsCollector_AllocationObserver) = StatsCollector_AllocationObserver::new();
        (*this).base.vptr = &raw const MockAllocationObserver_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124);
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125);
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_ResetAllocatedObjectSize_126);
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_AllocatedSizeIncreased_127);
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_AllocatedSizeDecreased_128);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockAllocationObserver_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_AllocatedSizeDecreased_128);
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_AllocatedSizeIncreased_127);
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_ResetAllocatedObjectSize_126);
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125);
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124);
    }

    #[inline]
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeIncreased".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_AllocatedObjectSizeIncreased(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_AllocatedObjectSizeIncreased_124,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeDecreased".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_AllocatedObjectSizeDecreased(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_AllocatedObjectSizeDecreased_125,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_126.base,
            this as *const rt::c_void,
            c"ResetAllocatedObjectSize".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_ResetAllocatedObjectSize_126, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_ResetAllocatedObjectSize(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_126.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_126,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn AllocatedSizeIncreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_AllocatedSizeIncreased_127.base,
            this as *const rt::c_void,
            c"AllocatedSizeIncreased".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_AllocatedSizeIncreased_127, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_AllocatedSizeIncreased(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_AllocatedSizeIncreased_127.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_AllocatedSizeIncreased_127,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn AllocatedSizeDecreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_AllocatedSizeDecreased_128.base,
            this as *const rt::c_void,
            c"AllocatedSizeDecreased".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_AllocatedSizeDecreased_128, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_AllocatedSizeDecreased(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_AllocatedSizeDecreased_128.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_AllocatedSizeDecreased_128,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_RegisterUnregisterObserver_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_RegisterUnregisterObserver_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test),
    pub Setup:
        unsafe fn(*mut StatsCollectorTest_RegisterUnregisterObserver_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_RegisterUnregisterObserver_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_RegisterUnregisterObserver_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_RegisterUnregisterObserver_Test_vtable {
        destroy: StatsCollectorTest_RegisterUnregisterObserver_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_RegisterUnregisterObserver_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_RegisterUnregisterObserver_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_RegisterUnregisterObserver_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_RegisterUnregisterObserver_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(observer, MockAllocationObserver);
        MockAllocationObserver::ctor(observer);
        let _observer = rt::guard(observer);
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
    }
}

pub static StatsCollectorTest_RegisterUnregisterObserver_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_RegisterUnregisterObserver_Test_test_info_() {
    *StatsCollectorTest_RegisterUnregisterObserver_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b569);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterUnregisterObserver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_b569::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_RegisterUnregisterObserver_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_RegisterUnregisterObserver_Test>::internal_new_7f88f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_RegisterUnregisterObserver_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_vtable {
        destroy: StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(observer, MockAllocationObserver);
        MockAllocationObserver::ctor(observer);
        let _observer = rt::guard(observer);
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
        {
            rt::temp!(t_2, Matcher<usize>);
            rt::temp!(t_1, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedObjectSizeIncreased(t_1.p(), observer, {
                <Matcher<usize>>::ctor_usize(t_2.p(), kMinReportedSize);
                t_2.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                140,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            rt::temp!(t_5, Matcher<usize>);
            rt::temp!(t_4, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedObjectSizeDecreased(t_4.p(), observer, {
                <Matcher<usize>>::ctor_usize(t_5.p(), kMinReportedSize);
                t_5.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                142,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeDecreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::FakeFree(this as *mut StatsCollectorTest, kMinReportedSize);
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
    }
}

pub static StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_test_info_() {
    *StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObserveAllocatedObjectSizeIncreaseAndDecrease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                137,
            ),
            unique_ptr_ee30::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test,
                >::internal_new_dd459());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ObserveAllocatedObjectSizeIncreaseAndDecrease_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

pub unsafe fn FakeGC(stats: *mut StatsCollector, marked_bytes: usize) {
    StatsCollector::NotifyMarkingStarted(
        stats,
        collection_type::kMajor,
        heap_marking_type::kAtomic,
        marking_config_is_forced_gc::kNotForced,
    );
    StatsCollector::NotifyMarkingCompleted(stats, marked_bytes);
    StatsCollector::NotifySweepingCompleted(stats, heap_sweeping_type::kAtomic);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveResetAllocatedObjectSize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_ObserveResetAllocatedObjectSize_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_vtable {
        destroy: StatsCollectorTest_ObserveResetAllocatedObjectSize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ObserveResetAllocatedObjectSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ObserveResetAllocatedObjectSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ObserveResetAllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(observer, MockAllocationObserver);
        MockAllocationObserver::ctor(observer);
        let _observer = rt::guard(observer);
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
        {
            rt::temp!(t_2, Matcher<usize>);
            rt::temp!(t_1, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedObjectSizeIncreased(t_1.p(), observer, {
                <Matcher<usize>>::ctor_usize(t_2.p(), kMinReportedSize);
                t_2.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                162,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            rt::temp!(t_5, Matcher<usize>);
            rt::temp!(t_4, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_ResetAllocatedObjectSize(t_4.p(), observer, {
                <Matcher<usize>>::ctor_usize(t_5.p(), 64);
                t_5.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                164,
                c"observer".as_ptr(),
                c"ResetAllocatedObjectSize(64)".as_ptr(),
            );
        }
        FakeGC(&raw mut (*this).base.stats, 64);
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
    }
}

pub static StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_test_info_() {
    *StatsCollectorTest_ObserveResetAllocatedObjectSize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_194b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObserveResetAllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_194b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_ObserveResetAllocatedObjectSize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_ObserveResetAllocatedObjectSize_Test>::internal_new_e8f6f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ObserveResetAllocatedObjectSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_vtable {
        destroy: StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(observer, MockAllocationObserver);
        MockAllocationObserver::ctor(observer);
        let _observer = rt::guard(observer);
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
        {
            rt::temp!(t_2, Matcher<usize>);
            rt::temp!(t_1, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedSizeIncreased(t_1.p(), observer, {
                <Matcher<usize>>::ctor_usize(
                    t_2.p(),
                    StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kAllocatedMemorySize,
                );
                t_2.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                173,
                c"observer".as_ptr(),
                c"AllocatedSizeIncreased(kAllocatedMemorySize)".as_ptr(),
            );
        }
        StatsCollector::NotifyAllocatedMemory(
            &raw mut (*this).base.stats,
            StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kAllocatedMemorySize as isize,
        );
        {
            rt::temp!(t_5, Matcher<usize>);
            rt::temp!(t_4, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedSizeDecreased(t_4.p(), observer, {
                <Matcher<usize>>::ctor_usize(
                    t_5.p(),
                    StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kFreedMemorySize,
                );
                t_5.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                176,
                c"observer".as_ptr(),
                c"AllocatedSizeDecreased(kFreedMemorySize)".as_ptr(),
            );
        }
        StatsCollector::NotifyFreedMemory(
            &raw mut (*this).base.stats,
            StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kFreedMemorySize as isize,
        );
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollector_AllocationObserver,
        );
    }
}

pub static StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_test_info_() {
    *StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObserveAllocatedMemoryIncreaseAndDecrease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_84cf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test,
                >::internal_new_b868a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

pub const StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kAllocatedMemorySize: usize = 4096;

pub const StatsCollectorTest_ObserveAllocatedMemoryIncreaseAndDecrease_Test_TestBody_kFreedMemorySize: usize = 2048;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTriggeringGC_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTriggeringGC {
    pub base: StatsCollector_AllocationObserver,
    /// // Mock out the rest to trigger warnings if used.
    pub gmock01_AllocatedObjectSizeDecreased_198: FunctionMocker,
    pub gmock01_ResetAllocatedObjectSize_199: FunctionMocker,
    pub increase_call_count: usize,
    pub increased_size_bytes: usize,
    pub stats: *mut StatsCollector,
    pub survival_ratio_: f64,
}

impl rt::Destroy for AllocationObserverTriggeringGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationObserverTriggeringGC) { AllocationObserverTriggeringGC::dtor(this) }
}

pub static AllocationObserverTriggeringGC_VTABLE: rt::Const<(rt::VTable<AllocationObserverTriggeringGC_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationObserverTriggeringGC_vtable {
            AllocatedObjectSizeIncreased: AllocationObserverTriggeringGC::AllocatedObjectSizeIncreased,
            AllocatedObjectSizeDecreased: AllocationObserverTriggeringGC::AllocatedObjectSizeDecreased,
            ResetAllocatedObjectSize: AllocationObserverTriggeringGC::ResetAllocatedObjectSize,
            AllocatedSizeIncreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeIncreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
            AllocatedSizeDecreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeDecreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
        },
    },));

impl AllocationObserverTriggeringGC {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_ResetAllocatedObjectSize_199);
        FunctionMocker::internal_dtor_afe30(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_198);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, stats: *mut StatsCollector, survival_ratio: f64) {
        *(this as *mut StatsCollector_AllocationObserver) = StatsCollector_AllocationObserver::new();
        (*this).base.vptr = &raw const AllocationObserverTriggeringGC_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_198);
        FunctionMocker::internal_ctor_4c322(&raw mut (*this).gmock01_ResetAllocatedObjectSize_199);
        (*this).increase_call_count = 0;
        (*this).increased_size_bytes = 0;
        (*this).stats = stats;
        (*this).survival_ratio_ = survival_ratio;
    }

    #[inline]
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, bytes: usize) {
        (*this).increase_call_count = (*this).increase_call_count.wrapping_add(1);
        (*this).increased_size_bytes = (*this).increased_size_bytes.wrapping_add(bytes);
        if (*this).increase_call_count == 1 {
            FakeGC((*this).stats, rt::f64_to_usize(bytes as f64 * (*this).survival_ratio_));
        }
    }

    /// // Mock out the rest to trigger warnings if used.
    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, gmock_a0: usize) {
        // // Mock out the rest to trigger warnings if used.
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_AllocatedObjectSizeDecreased_198.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeDecreased".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_AllocatedObjectSizeDecreased_198, gmock_a0);
    }

    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_199.base,
            this as *const rt::c_void,
            c"ResetAllocatedObjectSize".as_ptr(),
        );
        FunctionMocker::Invoke_usize(&raw mut (*this).gmock01_ResetAllocatedObjectSize_199, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_ResetAllocatedObjectSize(
        ret: *mut internal_MockSpec_fn_079f7,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_199.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_usize(
            ret,
            &raw mut (*this).gmock01_ResetAllocatedObjectSize_199,
            &mut rt::scoped(<Matcher<usize>>::testing_new_Matcher_usize_ref_a379f(gmock_a0)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserverTriggersGC_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ObserverTriggersGC_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test),
    pub Setup: unsafe fn(*mut StatsCollectorTest_ObserverTriggersGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ObserverTriggersGC_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ObserverTriggersGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ObserverTriggersGC_Test_vtable {
        destroy: StatsCollectorTest_ObserverTriggersGC_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ObserverTriggersGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ObserverTriggersGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ObserverTriggersGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ObserverTriggersGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSurvivalRatio: f64 = 0.5;
        rt::local!(gc_observer, AllocationObserverTriggeringGC);
        AllocationObserverTriggeringGC::ctor(gc_observer, &raw mut (*this).base.stats, kSurvivalRatio);
        let _gc_observer = rt::guard(gc_observer);
        rt::local!(mock_observer, MockAllocationObserver);
        MockAllocationObserver::ctor(mock_observer);
        let _mock_observer = rt::guard(mock_observer);
        // Internal detail: First registered observer is also notified first.
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            gc_observer as *mut StatsCollector_AllocationObserver,
        );
        StatsCollector::RegisterObserver(
            &raw mut (*this).base.stats,
            mock_observer as *mut StatsCollector_AllocationObserver,
        );
        // Both observers see the exact allocated object size byte count.
        {
            rt::temp!(t_2, Matcher<usize>);
            rt::temp!(t_1, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_ResetAllocatedObjectSize(t_1.p(), mock_observer, {
                <Matcher<usize>>::ctor_usize(t_2.p(), rt::f64_to_usize(kMinReportedSize as f64 * kSurvivalRatio));
                t_2.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                219,
                c"mock_observer".as_ptr(),
                c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".as_ptr(),
            );
        }
        {
            rt::temp!(t_5, Matcher<usize>);
            rt::temp!(t_4, internal_MockSpec_fn_079f7);
            AllocationObserverTriggeringGC::gmock_ResetAllocatedObjectSize(t_4.p(), gc_observer, {
                <Matcher<usize>>::ctor_usize(t_5.p(), rt::f64_to_usize(kMinReportedSize as f64 * kSurvivalRatio));
                t_5.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                221,
                c"gc_observer".as_ptr(),
                c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".as_ptr(),
            );
        }
        // Since the GC clears counters, mock_observer should see an increase call
        // with a delta of zero bytes. This expectation makes use of the internal
        // detail that first registered observer triggers GC.
        {
            rt::temp!(t_8, Matcher<usize>);
            rt::temp!(t_7, internal_MockSpec_fn_079f7);
            MockAllocationObserver::gmock_AllocatedObjectSizeIncreased(t_7.p(), mock_observer, {
                <Matcher<usize>>::ctor_usize(t_8.p(), 0);
                t_8.live()
            });
            internal_MockSpec_fn_079f7::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_971bc(
                internal_MockSpec_fn_079f7::call(
                    t_7.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                226,
                c"mock_observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(0)".as_ptr(),
            );
        }
        // Trigger scenario.
        StatsCollectorTest::FakeAllocate(this as *mut StatsCollectorTest, kMinReportedSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc_observer.increase_call_count".as_ptr(),
                &1,
                &raw const (*gc_observer).increase_call_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"gc_observer.increased_size_bytes".as_ptr(),
                kMinReportedSize_.p(),
                &raw const (*gc_observer).increased_size_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            gc_observer as *mut StatsCollector_AllocationObserver,
        );
        StatsCollector::UnregisterObserver(
            &raw mut (*this).base.stats,
            mock_observer as *mut StatsCollector_AllocationObserver,
        );
    }
}

pub static StatsCollectorTest_ObserverTriggersGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ObserverTriggersGC_Test_test_info_() {
    *StatsCollectorTest_ObserverTriggersGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f104);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObserverTriggersGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_f104::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_ObserverTriggersGC_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_ObserverTriggersGC_Test>::internal_new_fb94c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ObserverTriggersGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedMemorySize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_AllocatedMemorySize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test),
    pub Setup: unsafe fn(*mut StatsCollectorTest_AllocatedMemorySize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_AllocatedMemorySize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_AllocatedMemorySize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_AllocatedMemorySize_Test_vtable {
        destroy: StatsCollectorTest_AllocatedMemorySize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_AllocatedMemorySize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_AllocatedMemorySize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_AllocatedMemorySize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_AllocatedMemorySize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyAllocatedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifyFreedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_AllocatedMemorySize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_AllocatedMemorySize_Test_test_info_() {
    *StatsCollectorTest_AllocatedMemorySize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8018);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocatedMemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_8018::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_AllocatedMemorySize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_AllocatedMemorySize_Test>::internal_new_97ff8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_AllocatedMemorySize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_DiscardedMemorySize_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_DiscardedMemorySize_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test),
    pub Setup: unsafe fn(*mut StatsCollectorTest_DiscardedMemorySize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_DiscardedMemorySize_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_DiscardedMemorySize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_DiscardedMemorySize_Test_vtable {
        destroy: StatsCollectorTest_DiscardedMemorySize_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_DiscardedMemorySize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_DiscardedMemorySize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_DiscardedMemorySize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_DiscardedMemorySize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &0,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::IncrementDiscardedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::DecrementDiscardedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &0,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_DiscardedMemorySize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_DiscardedMemorySize_Test_test_info_() {
    *StatsCollectorTest_DiscardedMemorySize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_396d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiscardedMemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_396d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_DiscardedMemorySize_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_DiscardedMemorySize_Test>::internal_new_a8758(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_DiscardedMemorySize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_vtable {
        destroy: StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyAllocatedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::NotifyFreedMemory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_test_info_() {
    *StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResidentMemorySizeWithoutDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                254,
            ),
            unique_ptr_9b08::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test>,
                >(TestFactoryImpl::<
                    StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test,
                >::internal_new_17134());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ResidentMemorySizeWithoutDiscarded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test {
    pub base: StatsCollectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_vtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test),
    pub delete: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test),
    pub SetUp: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test),
    pub TearDown: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test),
    pub TestBody: unsafe fn(*mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test),
    pub Setup: unsafe fn(
        *mut StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_vtable {
        destroy: StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test::dtor,
        delete: |p0| unsafe {
            StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StatsCollectorTest::ctor(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StatsCollector::NotifyAllocatedMemory(&raw mut (*this).base.stats, 8192);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"8192u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &8192,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        StatsCollector::IncrementDiscardedMemory(&raw mut (*this).base.stats, 4096);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4096u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &4096,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        StatsCollector::DecrementDiscardedMemory(&raw mut (*this).base.stats, 4096);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"8192u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &8192,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        StatsCollector::NotifyFreedMemory(&raw mut (*this).base.stats, 8192);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_test_info_() {
    *StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e0ab_ee0ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResidentMemorySizeWithDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            GetTypeId_StatsCollectorTest(),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<StatsCollectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                262,
            ),
            __Cr_unique_ptr_e0ab_ee0ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test>>(
                    TestFactoryImpl::<StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test>::internal_new_c91e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTest_ResidentMemorySizeWithDiscarded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatsCollectorTest::dtor(this as *mut StatsCollectorTest); }
}
