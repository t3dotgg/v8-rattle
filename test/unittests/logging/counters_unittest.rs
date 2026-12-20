// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/logging/counters-unittest.cc

use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_18f0_b18f0, make_unique_T_712, unique_ptr_00d5, unique_ptr_1099, unique_ptr_1367, unique_ptr_262d,
    unique_ptr_33b7, unique_ptr_6818, unique_ptr_7163, unique_ptr_9ad7, unique_ptr_a5df, unique_ptr_a61f,
    unique_ptr_a656, unique_ptr_c7a5, unique_ptr_de83, unique_ptr_f6e5,
};
use crate::lib::__vector::vector::vector_i32;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::logging::counters::{Counters, Histogram, StatsCounter};
use crate::src::objects::objects::Object;
use crate::src::utils::utils::PrintF;
use crate::test_::unittests::copies::src::logging::counters::AggregatedMemoryHistogram_MockHistogram;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_AggregatedMemoryHistogramTest, GetTypeId_SnapshotNativeCounterTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContextAndCounters, WithDefaultPlatformMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct MockHistogram {
    pub base: Histogram,
    pub samples_: vector_i32,
}

impl MockHistogram {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Histogram::ctor(this as *mut Histogram);
        (*this).samples_ = vector_i32::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).samples_);
        Histogram::dtor(this as *mut Histogram);
    }

    #[inline]
    pub unsafe fn AddSample(this: *mut Self, value: i32) {
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*this).samples_, value);
    }

    #[inline]
    pub unsafe fn samples(this: *mut Self) -> *mut vector_i32 { &raw mut (*this).samples_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest {
    pub base: Test,
    pub aggregated_: AggregatedMemoryHistogram_MockHistogram,
    pub mock_: MockHistogram,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub Setup: unsafe fn(*mut AggregatedMemoryHistogramTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_VTABLE: rt::Const<(rt::VTable<AggregatedMemoryHistogramTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AggregatedMemoryHistogramTest_vtable {
            destroy: AggregatedMemoryHistogramTest::dtor,
            delete: |p0| unsafe {
                AggregatedMemoryHistogramTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AggregatedMemoryHistogramTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AggregatedMemoryHistogramTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).aggregated_ = AggregatedMemoryHistogram_MockHistogram::new_MockHistogram_ptr(&raw mut (*this).mock_);
        MockHistogram::ctor(&raw mut (*this).mock_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AggregatedMemoryHistogramTest_VTABLE.0.0.slots as *const rt::Table;
        MockHistogram::dtor(&raw mut (*this).mock_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn AddSample(this: *mut Self, current_ms: f64, current_value: f64) {
        AggregatedMemoryHistogram_MockHistogram::AddSample(&raw mut (*this).aggregated_, current_ms, current_value);
    }

    #[inline]
    pub unsafe fn samples(this: *mut Self) -> *mut vector_i32 { MockHistogram::samples(&raw mut (*this).mock_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTest {
    pub base: TestWithNativeContextAndCounters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTest_vtable {
    pub destroy: unsafe fn(*mut SnapshotNativeCounterTest),
    pub delete: unsafe fn(*mut SnapshotNativeCounterTest),
    pub SetUp: unsafe fn(*mut SnapshotNativeCounterTest),
    pub TearDown: unsafe fn(*mut SnapshotNativeCounterTest),
    pub TestBody: unsafe fn(*mut SnapshotNativeCounterTest),
    pub Setup: unsafe fn(*mut SnapshotNativeCounterTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotNativeCounterTest_VTABLE: rt::Const<(rt::VTable<SnapshotNativeCounterTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotNativeCounterTest_vtable {
            destroy: SnapshotNativeCounterTest::dtor,
            delete: |p0| unsafe {
                SnapshotNativeCounterTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SnapshotNativeCounterTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndCounters::internal_dtor_a8d2b(this as *mut TestWithNativeContextAndCounters);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndCounters::internal_ctor_aba1b(this as *mut TestWithNativeContextAndCounters);
        *(this as *mut *const rt::Table) = &raw const SnapshotNativeCounterTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn SupportsNativeCounters(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::megamorphic_stub_cache_misses(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->megamorphic_stub_cache_misses()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::megamorphic_stub_cache_misses(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                ),
            ))))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::megamorphic_stub_cache_probes(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->megamorphic_stub_cache_probes()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::megamorphic_stub_cache_probes(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                ),
            ))))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::number_string_cache_double_misses(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->number_string_cache_double_misses()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::number_string_cache_double_misses(
                Isolate::counters(TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                )),
            )))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::number_string_cache_double_probes(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->number_string_cache_double_probes()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::number_string_cache_double_probes(
                Isolate::counters(TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                )),
            )))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::number_string_cache_smi_misses(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->number_string_cache_smi_misses()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::number_string_cache_smi_misses(
                Isolate::counters(TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                )),
            )))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::number_string_cache_smi_probes(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->number_string_cache_smi_probes()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::number_string_cache_smi_probes(
                Isolate::counters(TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                )),
            )))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn regexp_entry_native(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::regexp_entry_native(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->regexp_entry_native()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::regexp_entry_native(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                ),
            ))))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn write_barriers(this: *mut Self) -> i32 {
        rt::check!(
            StatsCounter::Enabled(Counters::write_barriers(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters
                )
            ))),
            V8_Fatal,
            c"isolate()->counters()->write_barriers()->Enabled()"
        );
        <__Cr___atomic_base_65f19<i32>>::to_i32(
            &raw const (*StatsCounter::GetInternalPointer(Counters::write_barriers(Isolate::counters(
                TestWithNativeContextAndCounters::isolate::<WithDefaultPlatformMixin<Test>, 1>(
                    this as *const TestWithNativeContextAndCounters,
                ),
            ))))
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn PrintAll(this: *mut Self) {
        PrintF(c"V8.WriteBarriers = %d\n".as_ptr(), rt::va!(Self::write_barriers(this)));
        PrintF(c"V8.RegExpEntryNative = %d\n".as_ptr(), rt::va!(Self::regexp_entry_native(this)));
        PrintF(c"V8.MegamorphicStubCacheProbes = %d\n".as_ptr(), rt::va!(Self::megamorphic_stub_cache_probes(this)));
        PrintF(c"V8.MegamorphicStubCacheMisses = %d\n".as_ptr(), rt::va!(Self::megamorphic_stub_cache_misses(this)));
        PrintF(c"V8.NumberStringCacheSmiProbes = %d\n".as_ptr(), rt::va!(Self::number_string_cache_smi_probes(this)));
        PrintF(c"V8.NumberStringCacheSmiMisses = %d\n".as_ptr(), rt::va!(Self::number_string_cache_smi_misses(this)));
        PrintF(
            c"V8.NumberStringCacheDoubleProbes = %d\n".as_ptr(),
            rt::va!(Self::number_string_cache_double_probes(this)),
        );
        PrintF(
            c"V8.NumberStringCacheDoubleMisses = %d\n".as_ptr(),
            rt::va!(Self::number_string_cache_double_misses(this)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample1_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample1_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test),
    pub Setup: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_OneSample1_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_OneSample1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_OneSample1_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_OneSample1_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_OneSample1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_OneSample1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_OneSample1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_OneSample1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_OneSample1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_OneSample1_Test_test_info_() {
    *AggregatedMemoryHistogramTest_OneSample1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1099);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSample1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_1099::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_OneSample1_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_OneSample1_Test>::internal_new_83070(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_OneSample1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample2_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample2_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test),
    pub Setup: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_OneSample2_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_OneSample2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_OneSample2_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_OneSample2_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_OneSample2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_OneSample2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_OneSample2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_OneSample2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_OneSample2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_OneSample2_Test_test_info_() {
    *AggregatedMemoryHistogramTest_OneSample2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSample2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_33b7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_OneSample2_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_OneSample2_Test>::internal_new_6601c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_OneSample2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample3_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample3_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test),
    pub Setup: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_OneSample3_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_OneSample3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_OneSample3_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_OneSample3_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_OneSample3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_OneSample3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_OneSample3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_OneSample3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_OneSample3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_OneSample3_Test_test_info_() {
    *AggregatedMemoryHistogramTest_OneSample3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_18f0_b18f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSample3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                93,
            ),
            __Cr_unique_ptr_18f0_b18f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_OneSample3_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_OneSample3_Test>::internal_new_4b9e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_OneSample3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample4_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_OneSample4_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test),
    pub Setup: unsafe fn(*mut AggregatedMemoryHistogramTest_OneSample4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_OneSample4_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_OneSample4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_OneSample4_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_OneSample4_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_OneSample4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_OneSample4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_OneSample4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_OneSample4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 7.5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_OneSample4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_OneSample4_Test_test_info_() {
    *AggregatedMemoryHistogramTest_OneSample4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneSample4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_f6e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_OneSample4_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_OneSample4_Test>::internal_new_6cedf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_OneSample4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples1_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples1_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples1_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples1_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples1_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples1_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1367);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_1367::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples1_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples1_Test>::internal_new_84cf4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples2_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples2_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples2_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples2_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples2_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples2_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_c7a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples2_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples2_Test>::internal_new_5041a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples3_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples3_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples3_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples3_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples3_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 2e01, 5e02);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 5e02);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &500,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples3_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a656);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_a656::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples3_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples3_Test>::internal_new_144a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples4_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples4_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples4_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples4_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples4_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples4_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 0.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"250".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &250,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples4_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples4_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ad7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_9ad7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples4_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples4_Test>::internal_new_75e92(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples5_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples5_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples5_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples5_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples5_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples5_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"250".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &250,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &750,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples5_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples5_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de83);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_de83::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples5_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples5_Test>::internal_new_e741f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples6_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples6_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples6_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples6_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples6_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples6_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(500 + 1000) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 1000) / 2),
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples6_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples6_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6818);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    160,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                160,
            ),
            unique_ptr_6818::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples6_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples6_Test>::internal_new_56579(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples7_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples7_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples7_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples7_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples7_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples7_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 25.0, 0.0);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(500 + 750) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 750) / 2),
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(250 + 500) / 2".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &((250 + 500) / 2),
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples7_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples7_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_262d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                170,
            ),
            unique_ptr_262d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples7_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples7_Test>::internal_new_a17e7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples8_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_TwoSamples8_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_TwoSamples8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_TwoSamples8_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_TwoSamples8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_TwoSamples8_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_TwoSamples8_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_TwoSamples8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_TwoSamples8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_TwoSamples8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_TwoSamples8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 15.0, 0.0);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 25.0, 1e03);
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 3e01, 0.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(500 + 250) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 250) / 2),
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"(750 + 500) / 2".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &((750 + 500) / 2),
                vector_i32::op_index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
                ),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_TwoSamples8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_TwoSamples8_Test_test_info_() {
    *AggregatedMemoryHistogramTest_TwoSamples8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a61f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TwoSamples8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                181,
            ),
            unique_ptr_a61f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_TwoSamples8_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_TwoSamples8_Test>::internal_new_98081(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_TwoSamples8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_ManySamples1_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_ManySamples1_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_ManySamples1_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_ManySamples1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_ManySamples1_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_ManySamples1_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_ManySamples1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_ManySamples1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_ManySamples1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_ManySamples1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        let kMaxSamples: i32 = 1000;
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 0.0, 0.0);
        AggregatedMemoryHistogramTest::AddSample(
            this as *mut AggregatedMemoryHistogramTest,
            10i32.wrapping_mul(kMaxSamples) as f64,
            10i32.wrapping_mul(kMaxSamples) as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"static_cast<unsigned>(kMaxSamples)".as_ptr(),
                c"samples()->size()".as_ptr(),
                &(kMaxSamples as u32),
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for i in 0..kMaxSamples {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"i * 10 + 5".as_ptr(),
                    c"(*samples())[i]".as_ptr(),
                    &i.wrapping_mul(10).wrapping_add(5),
                    vector_i32::op_index(
                        AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                        i as usize,
                    ),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            199,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_ManySamples1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_ManySamples1_Test_test_info_() {
    *AggregatedMemoryHistogramTest_ManySamples1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7163);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ManySamples1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_7163::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_ManySamples1_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_ManySamples1_Test>::internal_new_f9f7a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_ManySamples1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_ManySamples2_Test {
    pub base: AggregatedMemoryHistogramTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest_ManySamples2_Test_vtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test),
    pub SetUp: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test),
    pub TearDown: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test),
    pub TestBody: unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test),
    pub Setup:
        unsafe fn(*mut AggregatedMemoryHistogramTest_ManySamples2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AggregatedMemoryHistogramTest_ManySamples2_Test_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTest_ManySamples2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTest_ManySamples2_Test_vtable {
        destroy: AggregatedMemoryHistogramTest_ManySamples2_Test::dtor,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTest_ManySamples2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AggregatedMemoryHistogramTest_ManySamples2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AggregatedMemoryHistogramTest_ManySamples2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AggregatedMemoryHistogramTest::ctor(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AggregatedMemoryHistogramTest_ManySamples2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).histogram_interval, 10);
        let kMaxSamples: i32 = 1000;
        AggregatedMemoryHistogramTest::AddSample(this as *mut AggregatedMemoryHistogramTest, 0.0, 0.0);
        AggregatedMemoryHistogramTest::AddSample(
            this as *mut AggregatedMemoryHistogramTest,
            10i32.wrapping_mul(2i32.wrapping_mul(kMaxSamples)) as f64,
            10i32.wrapping_mul(2i32.wrapping_mul(kMaxSamples)) as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"static_cast<unsigned>(kMaxSamples)".as_ptr(),
                c"samples()->size()".as_ptr(),
                &(kMaxSamples as u32),
                &vector_i32::size(AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest)),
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for i in 0..kMaxSamples {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"i * 10 + 5".as_ptr(),
                    c"(*samples())[i]".as_ptr(),
                    &i.wrapping_mul(10).wrapping_add(5),
                    vector_i32::op_index(
                        AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                        i as usize,
                    ),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            210,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static AggregatedMemoryHistogramTest_ManySamples2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AggregatedMemoryHistogramTest_ManySamples2_Test_test_info_() {
    *AggregatedMemoryHistogramTest_ManySamples2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_00d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AggregatedMemoryHistogramTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ManySamples2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_AggregatedMemoryHistogramTest(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_00d5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AggregatedMemoryHistogramTest_ManySamples2_Test>>(
                    TestFactoryImpl::<AggregatedMemoryHistogramTest_ManySamples2_Test>::internal_new_3faff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTest_ManySamples2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatedMemoryHistogramTest::dtor(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTest_WriteBarrier_Test {
    pub base: SnapshotNativeCounterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTest_WriteBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test),
    pub delete: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test),
    pub SetUp: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test),
    pub TearDown: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test),
    pub TestBody: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test),
    pub Setup: unsafe fn(*mut SnapshotNativeCounterTest_WriteBarrier_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SnapshotNativeCounterTest_WriteBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<SnapshotNativeCounterTest_WriteBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotNativeCounterTest_WriteBarrier_Test_vtable {
        destroy: SnapshotNativeCounterTest_WriteBarrier_Test::dtor,
        delete: |p0| unsafe {
            SnapshotNativeCounterTest_WriteBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SnapshotNativeCounterTest_WriteBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SnapshotNativeCounterTest_WriteBarrier_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SnapshotNativeCounterTest::ctor(this as *mut SnapshotNativeCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const SnapshotNativeCounterTest_WriteBarrier_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContextAndCounters::RunJS::<Object, WithDefaultPlatformMixin<Test>, 1>(
            this as *mut TestWithNativeContextAndCounters,
            c"let o = {a: 42};".as_ptr(),
        );
        if !FlagValues::single_generation.to_bool()
            && SnapshotNativeCounterTest::SupportsNativeCounters(this as *const SnapshotNativeCounterTest)
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"write_barriers()".as_ptr(),
                    &0,
                    &SnapshotNativeCounterTest::write_barriers(this as *mut SnapshotNativeCounterTest),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"write_barriers()".as_ptr(),
                    &0,
                    &SnapshotNativeCounterTest::write_barriers(this as *mut SnapshotNativeCounterTest),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        SnapshotNativeCounterTest::PrintAll(this as *mut SnapshotNativeCounterTest);
    }
}

pub static SnapshotNativeCounterTest_WriteBarrier_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SnapshotNativeCounterTest_WriteBarrier_Test_test_info_() {
    *SnapshotNativeCounterTest_WriteBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5df);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SnapshotNativeCounterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            GetTypeId_SnapshotNativeCounterTest(),
            SuiteApiResolver::<SnapshotNativeCounterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<SnapshotNativeCounterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                214,
            ),
            unique_ptr_a5df::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SnapshotNativeCounterTest_WriteBarrier_Test>>(
                    TestFactoryImpl::<SnapshotNativeCounterTest_WriteBarrier_Test>::internal_new_51e79(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotNativeCounterTest_WriteBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SnapshotNativeCounterTest::dtor(this as *mut SnapshotNativeCounterTest); }
}
