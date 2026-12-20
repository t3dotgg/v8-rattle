// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/metric-recorder-unittest.cc

use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::lib::__math::abs::abs_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3863_e3863, make_unique_T_712, unique_ptr_485d, unique_ptr_4fd1, unique_ptr_MetricRecorder,
    unique_ptr_a059, unique_ptr_dd75, unique_ptr_f36c,
};
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::metric_recorder::{
    MetricRecorder, MetricRecorder_GCCycle, MetricRecorder_MainThreadIncrementalMark,
    MetricRecorder_MainThreadIncrementalSweep,
};
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_InternalScope};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_isize_i32, CmpHelperLT_f64_f64, CmpHelperLT_u32_isize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_MetricRecorderTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderImpl {
    pub base: MetricRecorder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderImpl_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderImpl),
    pub delete: unsafe fn(*mut MetricRecorderImpl),
    pub AddMainThreadEvent: unsafe fn(*mut MetricRecorderImpl, *const MetricRecorder_GCCycle),
    pub AddMainThreadEvent_2: unsafe fn(*mut MetricRecorderImpl, *const MetricRecorder_MainThreadIncrementalMark),
    pub AddMainThreadEvent_3: unsafe fn(*mut MetricRecorderImpl, *const MetricRecorder_MainThreadIncrementalSweep),
}

pub static MetricRecorderImpl_VTABLE: rt::Const<(rt::VTable<MetricRecorderImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MetricRecorderImpl_vtable {
            destroy: MetricRecorderImpl::dtor,
            delete: |p0| unsafe {
                MetricRecorderImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AddMainThreadEvent: MetricRecorderImpl::AddMainThreadEvent,
            AddMainThreadEvent_2: MetricRecorderImpl::AddMainThreadEvent_MainThreadIncrementalMark_ref,
            AddMainThreadEvent_3: MetricRecorderImpl::AddMainThreadEvent_MainThreadIncrementalSweep_ref,
        },
    },));

impl MetricRecorderImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MetricRecorder::new() };
        this.base.vptr = &raw const MetricRecorderImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorder::dtor(this as *mut MetricRecorder); }

    #[inline]
    pub unsafe fn AddMainThreadEvent(this: *mut Self, event: *const MetricRecorder_GCCycle) {
        *MetricRecorderImpl_GCCycle_event.p() = *event;
        *MetricRecorderImpl_GCCycle_callcount.p() = (*MetricRecorderImpl_GCCycle_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalMark_ref(
        this: *mut Self,
        event: *const MetricRecorder_MainThreadIncrementalMark,
    ) {
        *MetricRecorderImpl_MainThreadIncrementalMark_event.p() = *event;
        *MetricRecorderImpl_MainThreadIncrementalMark_callcount.p() =
            (*MetricRecorderImpl_MainThreadIncrementalMark_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AddMainThreadEvent_MainThreadIncrementalSweep_ref(
        this: *mut Self,
        event: *const MetricRecorder_MainThreadIncrementalSweep,
    ) {
        *MetricRecorderImpl_MainThreadIncrementalSweep_event.p() = *event;
        *MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p() =
            (*MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p()).wrapping_add(1);
    }
}

pub static MetricRecorderImpl_GCCycle_callcount: rt::Global<usize> = rt::Global::new(0);

pub static MetricRecorderImpl_GCCycle_event: rt::Global<MetricRecorder_GCCycle> = rt::Global::zeroed();

pub unsafe fn start_MetricRecorderImpl_GCCycle_event() {
    MetricRecorder_GCCycle::ctor(MetricRecorderImpl_GCCycle_event.p());
}

pub static MetricRecorderImpl_MainThreadIncrementalMark_callcount: rt::Global<usize> = rt::Global::new(0);

pub static MetricRecorderImpl_MainThreadIncrementalMark_event: rt::Global<MetricRecorder_MainThreadIncrementalMark> =
    rt::Global::new(MetricRecorder_MainThreadIncrementalMark { duration_us: -1 });

pub static MetricRecorderImpl_MainThreadIncrementalSweep_callcount: rt::Global<usize> = rt::Global::new(0);

pub static MetricRecorderImpl_MainThreadIncrementalSweep_event: rt::Global<MetricRecorder_MainThreadIncrementalSweep> =
    rt::Global::new(MetricRecorder_MainThreadIncrementalSweep { duration_us: -1 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest {
    pub base: TestWithHeap,
    pub stats: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest),
    pub delete: unsafe fn(*mut MetricRecorderTest),
    pub SetUp: unsafe fn(*mut MetricRecorderTest),
    pub TearDown: unsafe fn(*mut MetricRecorderTest),
    pub TestBody: unsafe fn(*mut MetricRecorderTest),
    pub Setup: unsafe fn(*mut MetricRecorderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_VTABLE: rt::Const<(rt::VTable<MetricRecorderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MetricRecorderTest_vtable {
            destroy: MetricRecorderTest::dtor,
            delete: |p0| unsafe {
                MetricRecorderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MetricRecorderTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MetricRecorderTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).stats = HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
            this as *const TestWithHeap,
        )) as *mut HeapBase);
        StatsCollector::SetMetricRecorder(
            (*this).stats,
            unique_ptr_MetricRecorder::__Cr_new_T_192_5224d::<MetricRecorderImpl>(
                &mut rt::scoped(make_unique_T_712::<MetricRecorderImpl>(MetricRecorderImpl::new())).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn StartGC(this: *mut Self) {
        StatsCollector::NotifyMarkingStarted(
            (*this).stats,
            collection_type::kMajor,
            heap_marking_type::kIncremental,
            marking_config_is_forced_gc::kNotForced,
        );
    }

    #[inline]
    pub unsafe fn EndGC(this: *mut Self, marked_bytes: usize) {
        StatsCollector::NotifyMarkingCompleted((*this).stats, marked_bytes);
        StatsCollector::NotifySweepingCompleted((*this).stats, heap_sweeping_type::kIncremental);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_IncrementalScopesReportedImmediately_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_IncrementalScopesReportedImmediately_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_IncrementalScopesReportedImmediately_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_IncrementalScopesReportedImmediately_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_IncrementalScopesReportedImmediately_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_IncrementalScopesReportedImmediately_Test_vtable {
        destroy: MetricRecorderTest_IncrementalScopesReportedImmediately_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_IncrementalScopesReportedImmediately_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_IncrementalScopesReportedImmediately_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_IncrementalScopesReportedImmediately_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_IncrementalScopesReportedImmediately_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *MetricRecorderImpl_GCCycle_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalMark_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p() = 0;
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalMark_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kIncrementalMark,
            );
            let _scope = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(1),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &1,
                MetricRecorderImpl_MainThreadIncrementalMark_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_isize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_event.duration_us".as_ptr(),
                &0,
                &raw const (*MetricRecorderImpl_MainThreadIncrementalMark_event.p()).duration_us,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kIncrementalSweep,
            );
            let _scope_2 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(1),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &1,
                MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_isize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_event.duration_us".as_ptr(),
                &0,
                &raw const (*MetricRecorderImpl_MainThreadIncrementalSweep_event.p()).duration_us,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_GCCycle_callcount.p(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 0);
    }
}

pub static MetricRecorderTest_IncrementalScopesReportedImmediately_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_IncrementalScopesReportedImmediately_Test_test_info_() {
    *MetricRecorderTest_IncrementalScopesReportedImmediately_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_485d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalScopesReportedImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_485d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MetricRecorderTest_IncrementalScopesReportedImmediately_Test>,
                >(TestFactoryImpl::<
                    MetricRecorderTest_IncrementalScopesReportedImmediately_Test,
                >::internal_new_c66c8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_IncrementalScopesReportedImmediately_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_vtable {
        destroy: MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *MetricRecorderImpl_GCCycle_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalMark_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p() = 0;
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        {
            let _scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicMark,
            ));
        }
        {
            let _scope_2 = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicWeak,
            ));
        }
        {
            let _scope_3 = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicCompact,
            ));
        }
        {
            let _scope_4 = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicSweep,
            ));
        }
        {
            let _scope_5 = rt::scoped(StatsCollector_InternalScope::<0, 1>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kConcurrentMark,
            ));
        }
        {
            let _scope_6 = rt::scoped(StatsCollector_InternalScope::<0, 1>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kConcurrentSweep,
            ));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalMark_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_GCCycle_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 0);
    }
}

pub static MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_test_info_() {
    *MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f36c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonIncrementalScopesNotReportedImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_f36c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test>,
                >(TestFactoryImpl::<
                    MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test,
                >::internal_new_03c56());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_NonIncrementalScopesNotReportedImmediately_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_vtable {
        destroy: MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *MetricRecorderImpl_GCCycle_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalMark_callcount.p() = 0;
        *MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p() = 0;
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalMark_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MetricRecorderImpl_MainThreadIncrementalSweep_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &1,
                MetricRecorderImpl_GCCycle_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_test_info_() {
    *MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd75);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CycleEndMetricsReportedOnGcEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_dd75::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test>>(
                    TestFactoryImpl::<MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test>::internal_new_7dc7d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_CycleEndMetricsReportedOnGcEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_vtable {
        destroy: MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        {
            // Warmup scope to make sure everything is loaded in memory and reduce noise
            // in timing measurements.
            let _scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kIncrementalMark,
            ));
        }
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 1000);
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kIncrementalMark,
            );
            let _scope_2 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(10),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kIncrementalSweep,
            );
            let _scope_3 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(20),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicMark,
            );
            let _scope_4 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(30),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicWeak,
            );
            let _scope_5 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(50),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicCompact,
            );
            let _scope_6 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(60),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 0>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kAtomicSweep,
            );
            let _scope_7 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 0>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(70),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 1>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kConcurrentMark,
            );
            let _scope_8 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 1>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(80),
            );
        }
        {
            let mut scope = StatsCollector_InternalScope::<0, 1>::new(
                HeapBase::stats_collector(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )) as *mut HeapBase),
                StatsCollector::kConcurrentSweep,
            );
            let _scope_9 = rt::guard(&raw mut scope);
            StatsCollector_InternalScope::<0, 1>::DecreaseStartTimeForTesting(
                &raw mut scope,
                TimeDelta::FromMilliseconds(100),
            );
        }
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 300);
        // Check durations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .mark_duration_us".as_ptr(),
                c"10000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_incremental.mark_duration_us,
                &10000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .sweep_duration_us".as_ptr(),
                c"20000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_incremental.sweep_duration_us,
                &20000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.mark_duration_us".as_ptr(),
                c"30000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_atomic.base.mark_duration_us,
                &30000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_atomic.weak_duration_us,
                &50000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_atomic.compact_duration_us,
                &60000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.sweep_duration_us".as_ptr(),
                c"70000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread_atomic.base.sweep_duration_us,
                &70000,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.mark_duration_us".as_ptr(),
                c"40000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread.base.mark_duration_us,
                &40000,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread.weak_duration_us,
                &50000,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread.compact_duration_us,
                &60000,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.sweep_duration_us".as_ptr(),
                c"90000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).main_thread.base.sweep_duration_us,
                &90000,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.mark_duration_us".as_ptr(),
                c"120000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).total.base.mark_duration_us,
                &120000,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).total.weak_duration_us,
                &50000,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).total.compact_duration_us,
                &60000,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_isize_i32(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.sweep_duration_us".as_ptr(),
                c"190000".as_ptr(),
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).total.base.sweep_duration_us,
                &190000,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // Check collection rate and efficiency.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.7".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.collection_rate_in_percent".as_ptr(),
                0.7,
                (*MetricRecorderImpl_GCCycle_event.p()).collection_rate_in_percent,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_f64_f64(&raw mut gtest_ar, c"std::abs(MetricRecorderImpl::GCCycle_event.efficiency_in_bytes_per_us - (700.0 / (120000 + 50000 + 60000 + 190000)))".as_ptr(), c"kEfficiencyComparisonTolerance".as_ptr(), &abs_f64((*MetricRecorderImpl_GCCycle_event.p()).efficiency_in_bytes_per_us - 700.0 / (120000i32 + 50000 + 60000 + 190000) as f64), MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_TestBody_kEfficiencyComparisonTolerance_.p());
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_f64_f64(&raw mut gtest_ar, c"std::abs(MetricRecorderImpl::GCCycle_event .main_thread_efficiency_in_bytes_per_us - (700.0 / (40000 + 50000 + 60000 + 90000)))".as_ptr(), c"kEfficiencyComparisonTolerance".as_ptr(), &abs_f64((*MetricRecorderImpl_GCCycle_event.p()).main_thread_efficiency_in_bytes_per_us - 700.0 / (40000i32 + 50000 + 60000 + 90000) as f64), MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_TestBody_kEfficiencyComparisonTolerance_.p());
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_test_info_() {
    *MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3863_e3863);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CycleEndHistogramReportsCorrectValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                150,
            ),
            __Cr_unique_ptr_3863_e3863::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test>,
                >(TestFactoryImpl::<
                    MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test,
                >::internal_new_f3fc8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}

pub const MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_TestBody_kEfficiencyComparisonTolerance: f64 =
    0.0005;

pub static MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_TestBody_kEfficiencyComparisonTolerance_:
    rt::Const<f64> = rt::Const::new(
    MetricRecorderTest_CycleEndHistogramReportsCorrectValues_Test_TestBody_kEfficiencyComparisonTolerance,
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_vtable {
        destroy: MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Populate previous event.
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 1000);
        // Populate current event.
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 800);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"1000u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.before_bytes".as_ptr(),
                &1000,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"800u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.after_bytes".as_ptr(),
                &800,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"200u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes".as_ptr(),
                &200,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.before_bytes".as_ptr(),
                &0,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.after_bytes".as_ptr(),
                &0,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes".as_ptr(),
                &0,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.freed_bytes,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_test_info_() {
    *MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a059);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectSizeMetricsNoAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_a059::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test>>(
                    TestFactoryImpl::<MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test>::internal_new_16791(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_ObjectSizeMetricsNoAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test {
    pub base: MetricRecorderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_vtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test),
    pub delete: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test),
    pub SetUp: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test),
    pub TearDown: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test),
    pub TestBody: unsafe fn(*mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test),
    pub Setup: unsafe fn(
        *mut MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_vtable {
        destroy: MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test::dtor,
        delete: |p0| unsafe {
            MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MetricRecorderTest::ctor(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Populate previous event.
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        MetricRecorderTest::EndGC(this as *mut MetricRecorderTest, 1000);
        // Populate current event.
        MetricRecorderTest::StartGC(this as *mut MetricRecorderTest);
        StatsCollector::NotifyAllocation((*this).base.stats, 300);
        StatsCollector::NotifyAllocatedMemory((*this).base.stats, 1400);
        StatsCollector::NotifyFreedMemory((*this).base.stats, 700);
        StatsCollector::NotifyMarkingCompleted((*this).base.stats, 800);
        StatsCollector::NotifyAllocation((*this).base.stats, 150);
        StatsCollector::NotifyAllocatedMemory((*this).base.stats, 1000);
        StatsCollector::NotifyFreedMemory((*this).base.stats, 400);
        StatsCollector::NotifySweepingCompleted((*this).base.stats, heap_sweeping_type::kAtomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"1300u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.before_bytes".as_ptr(),
                &1300,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"800".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.after_bytes".as_ptr(),
                &800,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        286,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"500u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes".as_ptr(),
                &500,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).objects.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"700u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.before_bytes".as_ptr(),
                &700,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"300u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.after_bytes".as_ptr(),
                &300,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_isize(
                &raw mut gtest_ar,
                c"400u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes".as_ptr(),
                &400,
                &raw const (*MetricRecorderImpl_GCCycle_event.p()).memory.freed_bytes,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_test_info_() {
    *MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4fd1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectSizeMetricsWithAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTypeId_MetricRecorderTest(),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<MetricRecorderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_4fd1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test>>(
                    TestFactoryImpl::<MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test>::internal_new_4fca7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTest_ObjectSizeMetricsWithAllocations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MetricRecorderTest::dtor(this as *mut MetricRecorderTest); }
}
