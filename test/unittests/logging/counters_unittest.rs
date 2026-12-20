// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/logging/counters-unittest.cc

use crate::lib::atomic::AtomicBaseI32;
use crate::lib::memory::{
    UniquePtrAggregatedMemoryHistogramTestManySamples1Test, UniquePtrAggregatedMemoryHistogramTestManySamples2Test,
    UniquePtrAggregatedMemoryHistogramTestOneSample1Test, UniquePtrAggregatedMemoryHistogramTestOneSample2Test,
    UniquePtrAggregatedMemoryHistogramTestOneSample3Test, UniquePtrAggregatedMemoryHistogramTestOneSample4Test,
    UniquePtrAggregatedMemoryHistogramTestTwoSamples1Test, UniquePtrAggregatedMemoryHistogramTestTwoSamples2Test,
    UniquePtrAggregatedMemoryHistogramTestTwoSamples3Test, UniquePtrAggregatedMemoryHistogramTestTwoSamples4Test,
    UniquePtrAggregatedMemoryHistogramTestTwoSamples5Test, UniquePtrAggregatedMemoryHistogramTestTwoSamples6Test,
    UniquePtrAggregatedMemoryHistogramTestTwoSamples7Test, UniquePtrAggregatedMemoryHistogramTestTwoSamples8Test,
    UniquePtrSnapshotNativeCounterTestWriteBarrierTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorI32Allocator;
use crate::src::base::logging::v8_fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::logging::counters::{Counters, Histogram, StatsCounter};
use crate::src::utils::utils::print_f;
use crate::test_::unittests::copies::src::logging::counters::AggregatedMemoryHistogram;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_aggregated_memory_histogram_test, get_type_id_snapshot_native_counter_test,
};
use crate::test_::unittests::test_utils::WithInternalIsolateMixinTestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockHistogram {
    pub base: Histogram,
    pub samples: VectorI32Allocator,
}

impl MockHistogram {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Histogram::construct(this as *mut Histogram);
        (*this).samples = VectorI32Allocator::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).samples);
        Histogram::destroy(this as *mut Histogram);
    }

    #[inline]
    pub unsafe fn add_sample(this: *mut Self, value: i32) {
        VectorI32Allocator::push_back(&raw mut (*this).samples, value);
    }

    #[inline]
    pub unsafe fn samples(this: *mut Self) -> *mut VectorI32Allocator { &raw mut (*this).samples }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest {
    pub base: Test,
    pub aggregated: AggregatedMemoryHistogram,
    pub mock: MockHistogram,
}

impl AggregatedMemoryHistogramTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).aggregated = AggregatedMemoryHistogram::with_backing_histogram(&raw mut (*this).mock);
        MockHistogram::construct(&raw mut (*this).mock);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_VTABLE.0.0.slots as *const rt::Table;
        MockHistogram::destroy(&raw mut (*this).mock);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn add_sample(this: *mut Self, current_ms: f64, current_value: f64) {
        AggregatedMemoryHistogram::add_sample(&raw mut (*this).aggregated, current_ms, current_value);
    }

    #[inline]
    pub unsafe fn samples(this: *mut Self) -> *mut VectorI32Allocator { MockHistogram::samples(&raw mut (*this).mock) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTest),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_VTABLE: rt::Const<(rt::VTable<AggregatedMemoryHistogramTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AggregatedMemoryHistogramTestVtable {
            destroy: AggregatedMemoryHistogramTest::destroy,
            delete: |p0| unsafe {
                AggregatedMemoryHistogramTest::destroy(p0);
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
pub struct SnapshotNativeCounterTest {
    pub base: WithInternalIsolateMixinTestWithPlatform,
}

impl SnapshotNativeCounterTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithPlatform::destroy(this as *mut WithInternalIsolateMixinTestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithPlatform::construct(this as *mut WithInternalIsolateMixinTestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const SNAPSHOT_NATIVE_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn supports_native_counters(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::megamorphic_stub_cache_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->megamorphic_stub_cache_misses()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::megamorphic_stub_cache_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::megamorphic_stub_cache_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->megamorphic_stub_cache_probes()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::megamorphic_stub_cache_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::number_string_cache_double_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->number_string_cache_double_misses()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::number_string_cache_double_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::number_string_cache_double_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->number_string_cache_double_probes()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::number_string_cache_double_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::number_string_cache_smi_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->number_string_cache_smi_misses()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::number_string_cache_smi_misses(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::number_string_cache_smi_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->number_string_cache_smi_probes()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::number_string_cache_smi_probes(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn regexp_entry_native(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::regexp_entry_native(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->regexp_entry_native()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::regexp_entry_native(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn write_barriers(this: *mut Self) -> i32 {
        rt::check!(StatsCounter::enabled(Counters::write_barriers(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform)))), v8_fatal, c"isolate()->counters()->write_barriers()->Enabled()");
        AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(Counters::write_barriers(Isolate::counters(WithInternalIsolateMixinTestWithPlatform::isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(this as *const WithInternalIsolateMixinTestWithPlatform))))).base.base)
    }

    #[inline]
    pub unsafe fn print_all(this: *mut Self) {
        print_f(c"V8.WriteBarriers = %d\n".as_ptr(), rt::va!(Self::write_barriers(this)));
        print_f(c"V8.RegExpEntryNative = %d\n".as_ptr(), rt::va!(Self::regexp_entry_native(this)));
        print_f(c"V8.MegamorphicStubCacheProbes = %d\n".as_ptr(), rt::va!(Self::megamorphic_stub_cache_probes(this)));
        print_f(c"V8.MegamorphicStubCacheMisses = %d\n".as_ptr(), rt::va!(Self::megamorphic_stub_cache_misses(this)));
        print_f(c"V8.NumberStringCacheSmiProbes = %d\n".as_ptr(), rt::va!(Self::number_string_cache_smi_probes(this)));
        print_f(c"V8.NumberStringCacheSmiMisses = %d\n".as_ptr(), rt::va!(Self::number_string_cache_smi_misses(this)));
        print_f(
            c"V8.NumberStringCacheDoubleProbes = %d\n".as_ptr(),
            rt::va!(Self::number_string_cache_double_probes(this)),
        );
        print_f(
            c"V8.NumberStringCacheDoubleMisses = %d\n".as_ptr(),
            rt::va!(Self::number_string_cache_double_misses(this)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTestVtable {
    pub destroy: unsafe fn(*mut SnapshotNativeCounterTest),
    pub delete: unsafe fn(*mut SnapshotNativeCounterTest),
    pub set_up: unsafe fn(*mut SnapshotNativeCounterTest),
    pub tear_down: unsafe fn(*mut SnapshotNativeCounterTest),
    pub test_body: unsafe fn(*mut SnapshotNativeCounterTest),
    pub setup: unsafe fn(*mut SnapshotNativeCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_NATIVE_COUNTER_TEST_VTABLE: rt::Const<(rt::VTable<SnapshotNativeCounterTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SnapshotNativeCounterTestVtable {
            destroy: SnapshotNativeCounterTest::destroy,
            delete: |p0| unsafe {
                SnapshotNativeCounterTest::destroy(p0);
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
pub struct AggregatedMemoryHistogramTestOneSample1Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestOneSample1Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        82,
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
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestOneSample1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OneSample1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrAggregatedMemoryHistogramTestOneSample1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestOneSample1Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestOneSample1Test>::new_aggregated_memory_histogram_test_one_sample1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestOneSample1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample1TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE1_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestOneSample1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample1TestVtable {
        destroy: AggregatedMemoryHistogramTestOneSample1Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestOneSample1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestOneSample1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample2Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestOneSample2Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestOneSample2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OneSample2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrAggregatedMemoryHistogramTestOneSample2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestOneSample2Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestOneSample2Test>::new_aggregated_memory_histogram_test_one_sample2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestOneSample2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample2TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestOneSample2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample2TestVtable {
        destroy: AggregatedMemoryHistogramTestOneSample2Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestOneSample2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestOneSample2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample3Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestOneSample3Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample3_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestOneSample3Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OneSample3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrAggregatedMemoryHistogramTestOneSample3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestOneSample3Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestOneSample3Test>::new_aggregated_memory_histogram_test_one_sample3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestOneSample3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample3TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestOneSample3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample3TestVtable {
        destroy: AggregatedMemoryHistogramTestOneSample3Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestOneSample3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestOneSample3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample4Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestOneSample4Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 7.5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &1,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample4_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestOneSample4Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OneSample4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrAggregatedMemoryHistogramTestOneSample4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestOneSample4Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestOneSample4Test>::new_aggregated_memory_histogram_test_one_sample4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestOneSample4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestOneSample4TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestOneSample4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestOneSample4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample4TestVtable {
        destroy: AggregatedMemoryHistogramTestOneSample4Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestOneSample4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestOneSample4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples1Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples1Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples1_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples1Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples1Test>::new_aggregated_memory_histogram_test_two_samples1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples1TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples1TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples1Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples2Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples2Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples2Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples2Test>::new_aggregated_memory_histogram_test_two_samples2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples2TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples2TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples2Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples3Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples3Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 2e01, 5e02);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 5e02);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &500,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples3_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples3Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples3Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples3Test>::new_aggregated_memory_histogram_test_two_samples3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples3TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples3TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples3Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples4Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples4Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 0.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &750,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"250".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &250,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples4_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples4Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                142,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples4Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples4Test>::new_aggregated_memory_histogram_test_two_samples4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples4TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples4TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples4Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples5Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples5Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"250".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &250,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"750".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &750,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples5_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples5Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples5Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples5Test>::new_aggregated_memory_histogram_test_two_samples5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples5TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples5TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples5Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples6Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples6Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(500 + 1000) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 1000) / 2),
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &1000,
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples6_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples6Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                160,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples6Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples6Test>::new_aggregated_memory_histogram_test_two_samples6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples6TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples6TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples6Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples7Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples7Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 0.0);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 25.0, 0.0);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 1e03);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(500 + 750) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 750) / 2),
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(250 + 500) / 2".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &((250 + 500) / 2),
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples7_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples7Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples7Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples7Test>::new_aggregated_memory_histogram_test_two_samples7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples7TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples7TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples7Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples8Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestTwoSamples8Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 1e01, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 15.0, 0.0);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 25.0, 1e03);
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 3e01, 0.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"samples()->size()".as_ptr(),
                &2,
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(500 + 250) / 2".as_ptr(),
                c"(*samples())[0]".as_ptr(),
                &((500 + 250) / 2),
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    0,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(750 + 500) / 2".as_ptr(),
                c"(*samples())[1]".as_ptr(),
                &((750 + 500) / 2),
                VectorI32Allocator::index(
                    AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                    1,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples8_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestTwoSamples8Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TwoSamples8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrAggregatedMemoryHistogramTestTwoSamples8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestTwoSamples8Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestTwoSamples8Test>::new_aggregated_memory_histogram_test_two_samples8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestTwoSamples8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestTwoSamples8TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestTwoSamples8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestTwoSamples8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples8TestVtable {
        destroy: AggregatedMemoryHistogramTestTwoSamples8Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestTwoSamples8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestTwoSamples8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestManySamples1Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestManySamples1Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        let max_samples: i32 = 1000;
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 0.0, 0.0);
        AggregatedMemoryHistogramTest::add_sample(
            this as *mut AggregatedMemoryHistogramTest,
            (10 * max_samples) as f64,
            (10 * max_samples) as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"static_cast<unsigned>(kMaxSamples)".as_ptr(),
                c"samples()->size()".as_ptr(),
                &(max_samples as u32),
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..max_samples {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"i * 10 + 5".as_ptr(),
                    c"(*samples())[i]".as_ptr(),
                    &(i * 10 + 5),
                    VectorI32Allocator::index(
                        AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                        i as usize,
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            199,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_many_samples1_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestManySamples1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ManySamples1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrAggregatedMemoryHistogramTestManySamples1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestManySamples1Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestManySamples1Test>::new_aggregated_memory_histogram_test_many_samples1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestManySamples1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestManySamples1TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestManySamples1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestManySamples1TestVtable {
        destroy: AggregatedMemoryHistogramTestManySamples1Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestManySamples1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestManySamples1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestManySamples2Test {
    pub base: AggregatedMemoryHistogramTest,
}

impl AggregatedMemoryHistogramTestManySamples2Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).histogram_interval, 10);
        let max_samples: i32 = 1000;
        AggregatedMemoryHistogramTest::add_sample(this as *mut AggregatedMemoryHistogramTest, 0.0, 0.0);
        AggregatedMemoryHistogramTest::add_sample(
            this as *mut AggregatedMemoryHistogramTest,
            (10 * (2 * max_samples)) as f64,
            (10 * (2 * max_samples)) as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"static_cast<unsigned>(kMaxSamples)".as_ptr(),
                c"samples()->size()".as_ptr(),
                &(max_samples as u32),
                &VectorI32Allocator::size(AggregatedMemoryHistogramTest::samples(
                    this as *mut AggregatedMemoryHistogramTest,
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
                        c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..max_samples {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"i * 10 + 5".as_ptr(),
                    c"(*samples())[i]".as_ptr(),
                    &(i * 10 + 5),
                    VectorI32Allocator::index(
                        AggregatedMemoryHistogramTest::samples(this as *mut AggregatedMemoryHistogramTest),
                        i as usize,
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            210,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_many_samples2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAggregatedMemoryHistogramTestManySamples2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"AggregatedMemoryHistogramTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ManySamples2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_aggregated_memory_histogram_test(),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrAggregatedMemoryHistogramTestManySamples2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AggregatedMemoryHistogramTestManySamples2Test>>(TestFactoryImplVtable::<AggregatedMemoryHistogramTestManySamples2Test>::new_aggregated_memory_histogram_test_many_samples2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AggregatedMemoryHistogramTestManySamples2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AggregatedMemoryHistogramTest::construct(this as *mut AggregatedMemoryHistogramTest);
        (*this).base.base.vptr =
            &raw const AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatedMemoryHistogramTest::destroy(this as *mut AggregatedMemoryHistogramTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTestManySamples2TestVtable {
    pub destroy: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test),
    pub delete: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test),
    pub set_up: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test),
    pub tear_down: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test),
    pub test_body: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test),
    pub setup: unsafe fn(*mut AggregatedMemoryHistogramTestManySamples2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_VTABLE: rt::Const<(
    rt::VTable<AggregatedMemoryHistogramTestManySamples2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AggregatedMemoryHistogramTestManySamples2TestVtable {
        destroy: AggregatedMemoryHistogramTestManySamples2Test::destroy,
        delete: |p0| unsafe {
            AggregatedMemoryHistogramTestManySamples2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AggregatedMemoryHistogramTestManySamples2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTestWriteBarrierTest {
    pub base: SnapshotNativeCounterTest,
}

impl SnapshotNativeCounterTestWriteBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithInternalIsolateMixinTestWithPlatform::run_js_object(
            this as *mut WithInternalIsolateMixinTestWithPlatform,
            c"let o = {a: 42};".as_ptr(),
        );
        if !FlagValues::SINGLE_GENERATION.to_bool()
            && SnapshotNativeCounterTest::supports_native_counters(this as *const SnapshotNativeCounterTest)
        {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"write_barriers()".as_ptr(),
                    &0,
                    &SnapshotNativeCounterTest::write_barriers(this as *mut SnapshotNativeCounterTest),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            218,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"write_barriers()".as_ptr(),
                    &0,
                    &SnapshotNativeCounterTest::write_barriers(this as *mut SnapshotNativeCounterTest),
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
                            c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                            220,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        SnapshotNativeCounterTest::print_all(this as *mut SnapshotNativeCounterTest);
    }
}

pub static SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_snapshot_native_counter_test_write_barrier_test_test_info() {
    *SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSnapshotNativeCounterTestWriteBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SnapshotNativeCounterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_snapshot_native_counter_test(),
            SuiteApiResolver::<SnapshotNativeCounterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<SnapshotNativeCounterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/counters-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrSnapshotNativeCounterTestWriteBarrierTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SnapshotNativeCounterTestWriteBarrierTest>>(TestFactoryImplVtable::<SnapshotNativeCounterTestWriteBarrierTest>::new_snapshot_native_counter_test_write_barrier_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SnapshotNativeCounterTestWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SnapshotNativeCounterTest::construct(this as *mut SnapshotNativeCounterTest);
        *(this as *mut *const rt::Table) =
            &raw const SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SnapshotNativeCounterTest::destroy(this as *mut SnapshotNativeCounterTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotNativeCounterTestWriteBarrierTestVtable {
    pub destroy: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest),
    pub delete: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest),
    pub set_up: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest),
    pub tear_down: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest),
    pub test_body: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest),
    pub setup: unsafe fn(*mut SnapshotNativeCounterTestWriteBarrierTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_VTABLE: rt::Const<(
    rt::VTable<SnapshotNativeCounterTestWriteBarrierTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SnapshotNativeCounterTestWriteBarrierTestVtable {
        destroy: SnapshotNativeCounterTestWriteBarrierTest::destroy,
        delete: |p0| unsafe {
            SnapshotNativeCounterTestWriteBarrierTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SnapshotNativeCounterTestWriteBarrierTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
