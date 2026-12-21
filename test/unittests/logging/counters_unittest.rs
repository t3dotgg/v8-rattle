// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/logging/counters-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::v8_fatal;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::logging::counters::Histogram;
use crate::src::utils::utils::printf;
use crate::test_::unittests::copies::src::logging::counters::AggregatedMemoryHistogram;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_aggregated_memory_histogram_test, get_type_id_snapshot_native_counter_test,
};
use crate::test_::unittests::test_utils::TestWithNativeContextAndCounters;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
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
pub struct MockHistogram {
    pub base: Histogram,
    pub samples: vector<i32, allocator<i32>>,
}

rt::derives!(MockHistogram, base: Histogram);

impl MockHistogram {
    #[inline]
    pub unsafe fn construct(&self) {
        Histogram::construct(self);
        self.m().samples = vector::<i32, allocator<i32>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.samples.destroy();
        Histogram::destroy(self);
    }

    #[inline]
    pub unsafe fn add_sample(&self, value: i32) { self.samples.push_back_copy(value); }

    #[inline]
    pub unsafe fn samples(&self) -> Ptr<vector<i32, allocator<i32>>> { self.samples.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogramTest {
    pub base: Test,
    pub aggregated: AggregatedMemoryHistogram,
    pub mock: MockHistogram,
}

rt::derives!(AggregatedMemoryHistogramTest, base: Test);

impl AggregatedMemoryHistogramTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_VTABLE));
        self.m().aggregated = AggregatedMemoryHistogram::with_backing_histogram(self.mock.p());
        self.mock.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_VTABLE));
        self.mock.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn add_sample(&self, current_ms: f64, current_value: f64) {
        self.aggregated.add_sample(current_ms, current_value);
    }

    #[inline]
    pub unsafe fn samples(&self) -> Ptr<vector<i32, allocator<i32>>> { self.mock.samples() }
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
        type_info: ptr::null(),
        slots: AggregatedMemoryHistogramTestVtable {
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
pub struct SnapshotNativeCounterTest {
    pub base: TestWithNativeContextAndCounters,
}

rt::derives!(SnapshotNativeCounterTest, base: TestWithNativeContextAndCounters);

impl SnapshotNativeCounterTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndCounters::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndCounters::construct_test_with_platform_with_isolate_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SNAPSHOT_NATIVE_COUNTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn supports_native_counters(&self) -> bool { false }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().megamorphic_stub_cache_misses().enabled(),
            v8_fatal,
            c"isolate()->counters()->megamorphic_stub_cache_misses()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .megamorphic_stub_cache_misses()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().megamorphic_stub_cache_probes().enabled(),
            v8_fatal,
            c"isolate()->counters()->megamorphic_stub_cache_probes()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .megamorphic_stub_cache_probes()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin()
                .counters()
                .number_string_cache_double_misses()
                .enabled(),
            v8_fatal,
            c"isolate()->counters()->number_string_cache_double_misses()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .number_string_cache_double_misses()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin()
                .counters()
                .number_string_cache_double_probes()
                .enabled(),
            v8_fatal,
            c"isolate()->counters()->number_string_cache_double_probes()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .number_string_cache_double_probes()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().number_string_cache_smi_misses().enabled(),
            v8_fatal,
            c"isolate()->counters()->number_string_cache_smi_misses()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .number_string_cache_smi_misses()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().number_string_cache_smi_probes().enabled(),
            v8_fatal,
            c"isolate()->counters()->number_string_cache_smi_probes()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .number_string_cache_smi_probes()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn regexp_entry_native(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().regexp_entry_native().enabled(),
            v8_fatal,
            c"isolate()->counters()->regexp_entry_native()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .regexp_entry_native()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn write_barriers(&self) -> i32 {
        rt::check!(
            self.isolate_test_with_platform_with_isolate_mixin().counters().write_barriers().enabled(),
            v8_fatal,
            c"isolate()->counters()->write_barriers()->Enabled()"
        );
        self.isolate_test_with_platform_with_isolate_mixin()
            .counters()
            .write_barriers()
            .get_internal_pointer()
            .to_value()
    }

    #[inline]
    pub unsafe fn print_all(&self) {
        printf(c"V8.WriteBarriers = %d\n".p(), rt::va!(self.write_barriers()));
        printf(c"V8.RegExpEntryNative = %d\n".p(), rt::va!(self.regexp_entry_native()));
        printf(c"V8.MegamorphicStubCacheProbes = %d\n".p(), rt::va!(self.megamorphic_stub_cache_probes()));
        printf(c"V8.MegamorphicStubCacheMisses = %d\n".p(), rt::va!(self.megamorphic_stub_cache_misses()));
        printf(c"V8.NumberStringCacheSmiProbes = %d\n".p(), rt::va!(self.number_string_cache_smi_probes()));
        printf(c"V8.NumberStringCacheSmiMisses = %d\n".p(), rt::va!(self.number_string_cache_smi_misses()));
        printf(c"V8.NumberStringCacheDoubleProbes = %d\n".p(), rt::va!(self.number_string_cache_double_probes()));
        printf(c"V8.NumberStringCacheDoubleMisses = %d\n".p(), rt::va!(self.number_string_cache_double_misses()));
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
        type_info: ptr::null(),
        slots: SnapshotNativeCounterTestVtable {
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
pub struct AggregatedMemoryHistogramTestOneSample1Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestOneSample1Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestOneSample1Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(2e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"1U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            81
        );
        expect_eq_2!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(0),
            i32,
            i32,
            c"1000",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            82
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSample1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 77), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestOneSample1Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestOneSample1Test>::new_aggregated_memory_histogram_test_one_sample1_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestOneSample1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample1TestVtable {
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
pub struct AggregatedMemoryHistogramTestOneSample2Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestOneSample2Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestOneSample2Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 5e02);
        self.add_sample(2e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"1U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            89
        );
        expect_eq_2!(
            Ptr::to(&mut 750),
            self.samples().index_mut(0),
            i32,
            i32,
            c"750",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            90
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSample2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 85)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 85), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 85), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestOneSample2Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestOneSample2Test>::new_aggregated_memory_histogram_test_one_sample2_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestOneSample2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample2TestVtable {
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
pub struct AggregatedMemoryHistogramTestOneSample3Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestOneSample3Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestOneSample3Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 5e02);
        self.add_sample(15.0, 5e02);
        self.add_sample(15.0, 1e03);
        self.add_sample(2e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"1U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            99
        );
        expect_eq_2!(
            Ptr::to(&mut 750),
            self.samples().index_mut(0),
            i32,
            i32,
            c"750",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            100
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample3_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSample3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 93), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestOneSample3Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestOneSample3Test>::new_aggregated_memory_histogram_test_one_sample3_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestOneSample3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample3TestVtable {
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
pub struct AggregatedMemoryHistogramTestOneSample4Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestOneSample4Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestOneSample4Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 5e02);
        self.add_sample(15.0, 7.5e02);
        self.add_sample(2e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"1U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            108
        );
        expect_eq_2!(
            Ptr::to(&mut 750),
            self.samples().index_mut(0),
            i32,
            i32,
            c"750",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            109
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_one_sample4_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneSample4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 103), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestOneSample4Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestOneSample4Test>::new_aggregated_memory_histogram_test_one_sample4_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestOneSample4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_ONE_SAMPLE4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestOneSample4TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples1Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples1Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples1Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(3e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            116
        );
        expect_eq!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(0),
            i32,
            i32,
            c"1000",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            117
        );
        expect_eq_2!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(1),
            i32,
            i32,
            c"1000",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            118
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples1_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 112), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples1Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples1Test>::new_aggregated_memory_histogram_test_two_samples1_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples1TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples2Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples2Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples2Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(2e01, 1e03);
        self.add_sample(3e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            126
        );
        expect_eq!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(0),
            i32,
            i32,
            c"1000",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            127
        );
        expect_eq_2!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(1),
            i32,
            i32,
            c"1000",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            128
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 121), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples2Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples2Test>::new_aggregated_memory_histogram_test_two_samples2_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples2TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples3Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples3Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples3Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(2e01, 1e03);
        self.add_sample(2e01, 5e02);
        self.add_sample(3e01, 5e02);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(0),
            i32,
            i32,
            c"1000",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            138
        );
        expect_eq_2!(
            Ptr::to(&mut 500),
            self.samples().index_mut(1),
            i32,
            i32,
            c"500",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            139
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples3_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 131), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples3Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples3Test>::new_aggregated_memory_histogram_test_two_samples3_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples3TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples4Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples4Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples4Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(3e01, 0.0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            146
        );
        expect_eq!(
            Ptr::to(&mut 750),
            self.samples().index_mut(0),
            i32,
            i32,
            c"750",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            147
        );
        expect_eq_2!(
            Ptr::to(&mut 250),
            self.samples().index_mut(1),
            i32,
            i32,
            c"250",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            148
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples4_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 142), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples4Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples4Test>::new_aggregated_memory_histogram_test_two_samples4_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples4TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples5Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples5Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples5Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 0.0);
        self.add_sample(3e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            155
        );
        expect_eq!(
            Ptr::to(&mut 250),
            self.samples().index_mut(0),
            i32,
            i32,
            c"250",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            156
        );
        expect_eq_2!(
            Ptr::to(&mut 750),
            self.samples().index_mut(1),
            i32,
            i32,
            c"750",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            157
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples5_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 151), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples5Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples5Test>::new_aggregated_memory_histogram_test_two_samples5_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples5TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples6Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples6Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples6Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 0.0);
        self.add_sample(15.0, 1e03);
        self.add_sample(3e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            165
        );
        expect_eq!(
            Ptr::to(&mut ((500 + 1000) / 2)),
            self.samples().index_mut(0),
            i32,
            i32,
            c"(500 + 1000) / 2",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            166
        );
        expect_eq_2!(
            Ptr::to(&mut 1000),
            self.samples().index_mut(1),
            i32,
            i32,
            c"1000",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            167
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples6_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 160)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 160), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 160), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples6Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples6Test>::new_aggregated_memory_histogram_test_two_samples6_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples6TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples7Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples7Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples7Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 0.0);
        self.add_sample(15.0, 1e03);
        self.add_sample(25.0, 0.0);
        self.add_sample(3e01, 1e03);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            176
        );
        expect_eq!(
            Ptr::to(&mut ((500 + 750) / 2)),
            self.samples().index_mut(0),
            i32,
            i32,
            c"(500 + 750) / 2",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            177
        );
        expect_eq_2!(
            Ptr::to(&mut ((250 + 500) / 2)),
            self.samples().index_mut(1),
            i32,
            i32,
            c"(250 + 500) / 2",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            178
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples7_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 170), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples7Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples7Test>::new_aggregated_memory_histogram_test_two_samples7_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples7TestVtable {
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
pub struct AggregatedMemoryHistogramTestTwoSamples8Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestTwoSamples8Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestTwoSamples8Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        self.add_sample(1e01, 1e03);
        self.add_sample(15.0, 0.0);
        self.add_sample(25.0, 1e03);
        self.add_sample(3e01, 0.0);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"2U",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut ((500 + 250) / 2)),
            self.samples().index_mut(0),
            i32,
            i32,
            c"(500 + 250) / 2",
            c"(*samples())[0]",
            c"../../test/unittests/logging/counters-unittest.cc",
            188
        );
        expect_eq_2!(
            Ptr::to(&mut ((750 + 500) / 2)),
            self.samples().index_mut(1),
            i32,
            i32,
            c"(750 + 500) / 2",
            c"(*samples())[1]",
            c"../../test/unittests/logging/counters-unittest.cc",
            189
        );
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_two_samples8_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoSamples8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 181), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestTwoSamples8Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestTwoSamples8Test>::new_aggregated_memory_histogram_test_two_samples8_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestTwoSamples8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_TWO_SAMPLES8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestTwoSamples8TestVtable {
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
pub struct AggregatedMemoryHistogramTestManySamples1Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestManySamples1Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestManySamples1Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        let max_samples: i32 = 1000;
        self.add_sample(0.0, 0.0);
        self.add_sample((10 * max_samples) as f64, (10 * max_samples) as f64);
        expect_eq!(
            Ptr::to(&mut (max_samples as u32)),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"static_cast<unsigned>(kMaxSamples)",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            197
        );
        for i in 0..max_samples {
            expect_eq_2!(
                Ptr::to(&mut (i * 10 + 5)),
                self.samples().index_mut(i as usize),
                i32,
                i32,
                c"i * 10 + 5",
                c"(*samples())[i]",
                c"../../test/unittests/logging/counters-unittest.cc",
                199
            );
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_many_samples1_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"ManySamples1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 192), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestManySamples1Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestManySamples1Test>::new_aggregated_memory_histogram_test_many_samples1_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestManySamples1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestManySamples1TestVtable {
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
pub struct AggregatedMemoryHistogramTestManySamples2Test {
    pub base: AggregatedMemoryHistogramTest,
}

rt::derives!(AggregatedMemoryHistogramTestManySamples2Test, base: AggregatedMemoryHistogramTest);

impl AggregatedMemoryHistogramTestManySamples2Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.histogram_interval.set(10);
        let max_samples: i32 = 1000;
        self.add_sample(0.0, 0.0);
        self.add_sample((10 * (2 * max_samples)) as f64, (10 * (2 * max_samples)) as f64);
        expect_eq!(
            Ptr::to(&mut (max_samples as u32)),
            Ptr::to(&mut self.samples().size()),
            u32,
            usize,
            c"static_cast<unsigned>(kMaxSamples)",
            c"samples()->size()",
            c"../../test/unittests/logging/counters-unittest.cc",
            208
        );
        for i in 0..max_samples {
            expect_eq_2!(
                Ptr::to(&mut (i * 10 + 5)),
                self.samples().index_mut(i as usize),
                i32,
                i32,
                c"i * 10 + 5",
                c"(*samples())[i]",
                c"../../test/unittests/logging/counters-unittest.cc",
                210
            );
        }
    }
}

pub static AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_aggregated_memory_histogram_test_many_samples2_test_test_info() {
    *AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AggregatedMemoryHistogramTest".p(), rt::zeroed!(allocator<i8>))).0), c"ManySamples2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_aggregated_memory_histogram_test(), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 203), SuiteApiResolver::<AggregatedMemoryHistogramTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAggregatedMemoryHistogramTestManySamples2Test>(TestFactoryImpl::<AggregatedMemoryHistogramTestManySamples2Test>::new_aggregated_memory_histogram_test_many_samples2_test())).0).release().cast())
    };
}

impl AggregatedMemoryHistogramTestManySamples2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        AggregatedMemoryHistogramTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AGGREGATED_MEMORY_HISTOGRAM_TEST_MANY_SAMPLES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AggregatedMemoryHistogramTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AggregatedMemoryHistogramTestManySamples2TestVtable {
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
pub struct SnapshotNativeCounterTestWriteBarrierTest {
    pub base: SnapshotNativeCounterTest,
}

rt::derives!(SnapshotNativeCounterTestWriteBarrierTest, base: SnapshotNativeCounterTest);

impl SnapshotNativeCounterTestWriteBarrierTest {
    pub unsafe fn test_body(&self) {
        self.run_js_object(c"let o = {a: 42};".p());
        if !FlagValues::SINGLE_GENERATION.to_value() && self.supports_native_counters() {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32(c"0".p(), c"write_barriers()".p(), Ptr::to(&mut 0), Ptr::to(&mut self.write_barriers())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/logging/counters-unittest.cc".p(),
                        218,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        } else {
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut self.write_barriers()),
                i32,
                i32,
                c"0",
                c"write_barriers()",
                c"../../test/unittests/logging/counters-unittest.cc",
                220
            );
        }
        self.print_all();
    }
}

pub static SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_snapshot_native_counter_test_write_barrier_test_test_info() {
    *SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SnapshotNativeCounterTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrier".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/logging/counters-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_type_id_snapshot_native_counter_test(), SuiteApiResolver::<SnapshotNativeCounterTest>::get_set_up_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 214), SuiteApiResolver::<SnapshotNativeCounterTest>::get_tear_down_case_or_suite(c"../../test/unittests/logging/counters-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSnapshotNativeCounterTestWriteBarrierTest>(TestFactoryImpl::<SnapshotNativeCounterTestWriteBarrierTest>::new_snapshot_native_counter_test_write_barrier_test())).0).release().cast())
    };
}

impl SnapshotNativeCounterTestWriteBarrierTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SnapshotNativeCounterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SNAPSHOT_NATIVE_COUNTER_TEST_WRITE_BARRIER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SnapshotNativeCounterTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SnapshotNativeCounterTestWriteBarrierTestVtable {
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
