// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-unittest.cc

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{
    UniquePtrDateTestDateParseLegacyUseCounterTest, UniquePtrDateTestDaylightSavingsTimeTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::base::macros::arraysize_2;
use crate::src::date::date::DateCache;
use crate::src::execution::isolate::Isolate;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_date_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest {
    pub base: TestWithContext,
}

rt::derives!(DateTest, base: TestWithContext);

impl DateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn check_dst(&self, time: isize) {
        let date_cache = TestWithIsolate::i_isolate(self).date_cache();
        let actual = date_cache.to_local(time);
        let expected = time.wrapping_add(date_cache.dyn_get_local_offset_from_os(time, true) as isize);
        check_eq!(actual, expected, c"actual == expected");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestVtable {
    pub destroy: unsafe fn(*mut DateTest),
    pub delete: unsafe fn(*mut DateTest),
    pub set_up: unsafe fn(*mut DateTest),
    pub tear_down: unsafe fn(*mut DateTest),
    pub test_body: unsafe fn(*mut DateTest),
    pub setup: unsafe fn(*mut DateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DATE_TEST_VTABLE: rt::Const<(rt::VTable<DateTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DateTestVtable {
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
pub struct DateCacheMock {
    pub base: DateCache,
    pub local_offset: i32,
    pub rules: Ptr<DateCacheMockRule>,
    pub rules_count: i32,
}

rt::derives!(DateCacheMock, base: DateCache);

impl DateCacheMock {
    #[inline]
    pub unsafe fn destroy(&self) { DateCache::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheMockRule {
    pub year: i32,
    pub start_month: i32,
    pub start_day: i32,
    pub end_month: i32,
    pub end_day: i32,
    pub offset_sec: i32,
}

impl DateCacheMock {
    #[inline]
    pub unsafe fn construct(&self, local_offset: i32, rules: Ptr<DateCacheMockRule>, rules_count: i32) {
        DateCache::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DATE_CACHE_MOCK_VTABLE));
        self.m().local_offset = local_offset;
        self.m().rules = rules;
        self.m().rules_count = rules_count;
    }

    #[inline]
    pub unsafe fn get_daylight_savings_offset_from_os(&self, time_sec: isize) -> i32 {
        let days = DateCache::days_from_time(time_sec.wrapping_mul(1000));
        let time_in_day_sec = DateCache::time_in_day(time_sec.wrapping_mul(1000), days) / 1000;
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        self.year_month_day_from_days(days, year.p(), month.p(), day.p());
        let rule = self.find_rule_for(year, month, day, time_in_day_sec);
        if rule.is_null() { 0 } else { rule.offset_sec.wrapping_mul(1000) }
    }

    #[inline]
    pub unsafe fn get_local_offset_from_os(&self, time_ms: isize, is_utc: bool) -> i32 {
        self.local_offset.wrapping_add(self.get_daylight_savings_offset_from_os(time_ms / 1000))
    }

    #[inline]
    pub unsafe fn find_rule_for(
        &self,
        year: i32,
        month: i32,
        day: i32,
        time_in_day_sec: i32,
    ) -> Ptr<DateCacheMockRule> {
        let mut result: Ptr<DateCacheMockRule> = Ptr::null();
        let mut i: i32 = 0;
        while i < self.rules_count {
            if self.match_(self.rules.offset(i as isize), year, month, day, time_in_day_sec) {
                result = self.rules.offset(i as isize);
            }
            i += 1;
        }
        result
    }

    #[inline]
    pub unsafe fn match_(
        &self,
        rule: Ptr<DateCacheMockRule>,
        year: i32,
        month: i32,
        day: i32,
        time_in_day_sec: i32,
    ) -> bool {
        if rule.year != 0 && rule.year != year {
            return false;
        }
        if rule.start_month > month {
            return false;
        }
        if rule.end_month < month {
            return false;
        }
        let start_day = self.compute_rule_day(year, rule.start_month, rule.start_day);
        if rule.start_month == month && start_day > day {
            return false;
        }
        if rule.start_month == month && start_day == day && 2 * 3600 > time_in_day_sec {
            return false;
        }
        let end_day = self.compute_rule_day(year, rule.end_month, rule.end_day);
        if rule.end_month == month && end_day < day {
            return false;
        }
        if rule.end_month == month && end_day == day && 2 * 3600 <= time_in_day_sec {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn compute_rule_day(&self, year: i32, month: i32, mut day: i32) -> i32 {
        if day != 0 {
            return day;
        }
        let days = self.days_from_year_month(year, month);
        // Find the first Sunday of the month.
        while self.weekday(days.wrapping_add(day)) != 6 {
            day = day.wrapping_add(1);
        }
        day.wrapping_add(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheMockVtable {
    pub destroy: unsafe fn(*mut DateCacheMock),
    pub delete: unsafe fn(*mut DateCacheMock),
    pub get_daylight_savings_offset_from_os: unsafe fn(*mut DateCacheMock, isize) -> i32,
    pub get_local_offset_from_os: unsafe fn(*mut DateCacheMock, isize, bool) -> i32,
}

pub static DATE_CACHE_MOCK_VTABLE: rt::Const<(rt::VTable<DateCacheMockVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DateCacheMockVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_daylight_savings_offset_from_os: |p0, p1| unsafe { (*p0).get_daylight_savings_offset_from_os(p1) },
        get_local_offset_from_os: |p0, p1, p2| unsafe { (*p0).get_local_offset_from_os(p1, p2) },
    },
},));

pub unsafe fn time_from_year_month_day(date_cache: Ptr<DateCache>, year: i32, month: i32, day: i32) -> isize {
    let result = date_cache.days_from_year_month(year, month) as isize;
    (result + day as isize - 1) * DateCache::MS_PER_DAY
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDaylightSavingsTimeTest {
    pub base: DateTest,
}

rt::derives!(DateTestDaylightSavingsTimeTest, base: DateTest);

impl DateTestDaylightSavingsTimeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut rules: [DateCacheMockRule; 4] = [
            /* DST from March to November in any year. */
            DateCacheMockRule { year: 0, start_month: 2, start_day: 0, end_month: 10, end_day: 0, offset_sec: 3600 },
            /* DST from March to August 20 in 2010. */
            DateCacheMockRule { year: 2010, start_month: 2, start_day: 0, end_month: 7, end_day: 20, offset_sec: 3600 },
            /* No DST from August 20 to September 10 in 2010. */
            DateCacheMockRule { year: 2010, start_month: 7, start_day: 20, end_month: 8, end_day: 10, offset_sec: 0 },
            /* DST from September 10 to November in 2010. */
            DateCacheMockRule {
                year: 2010,
                start_month: 8,
                start_day: 10,
                end_month: 10,
                end_day: 0,
                offset_sec: 3600,
            },
        ];
        let local_offset_ms: i32 = -36000000; // -10 hours.
        let date_cache = rt::operator_new(size_of::<DateCacheMock>()).cast::<DateCacheMock>();
        date_cache.construct(local_offset_ms, rules.p().cast(), arraysize_2!(rules));
        TestWithIsolate::isolate(self).cast::<Isolate>().set_date_cache(date_cache.cast());
        let start_of_2010 = time_from_year_month_day(date_cache.cast(), 2010, 0, 1);
        let start_of_2011 = time_from_year_month_day(date_cache.cast(), 2011, 0, 1);
        let august_20 = time_from_year_month_day(date_cache.cast(), 2010, 7, 20);
        let september_10 = time_from_year_month_day(date_cache.cast(), 2010, 8, 10);
        self.check_dst(august_20.wrapping_add(september_10) / 2);
        self.check_dst(september_10);
        self.check_dst(september_10.wrapping_add((2i32 * 3600) as isize));
        self.check_dst(september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        self.check_dst(august_20.wrapping_add((2i32 * 3600) as isize));
        self.check_dst(august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        self.check_dst(august_20);
        // Check each day of 2010.
        let mut time = start_of_2011.wrapping_add((2i32 * 3600) as isize);
        while time >= start_of_2010 {
            self.check_dst(time);
            self.check_dst(time.wrapping_sub(1000));
            self.check_dst(time.wrapping_add(1000));
            time = time.wrapping_sub(DateCache::MS_PER_DAY);
        }
        // Check one day from 2010 to 2100.
        let mut year: i32 = 2100;
        while year >= 2010 {
            self.check_dst(time_from_year_month_day(date_cache.cast(), year, 5, 5));
            year -= 1;
        }
        self.check_dst(august_20.wrapping_add(september_10) / 2);
        self.check_dst(september_10);
        self.check_dst(september_10.wrapping_add((2i32 * 3600) as isize));
        self.check_dst(september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        self.check_dst(august_20.wrapping_add((2i32 * 3600) as isize));
        self.check_dst(august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        self.check_dst(august_20);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DateTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DaylightSavingsTime".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/date/date-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    99,
                ))
                .0,
            ),
            get_type_id_date_test(),
            SuiteApiResolver::<DateTest>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".p(),
                99,
            ),
            SuiteApiResolver::<DateTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".p(),
                99,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDateTestDaylightSavingsTimeTest>(
                    TestFactoryImpl::<DateTestDaylightSavingsTimeTest>::new_date_test_daylight_savings_time_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DateTestDaylightSavingsTimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DateTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DATE_TEST_DAYLIGHT_SAVINGS_TIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDaylightSavingsTimeTestVtable {
    pub destroy: unsafe fn(*mut DateTestDaylightSavingsTimeTest),
    pub delete: unsafe fn(*mut DateTestDaylightSavingsTimeTest),
    pub set_up: unsafe fn(*mut DateTestDaylightSavingsTimeTest),
    pub tear_down: unsafe fn(*mut DateTestDaylightSavingsTimeTest),
    pub test_body: unsafe fn(*mut DateTestDaylightSavingsTimeTest),
    pub setup: unsafe fn(*mut DateTestDaylightSavingsTimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DATE_TEST_DAYLIGHT_SAVINGS_TIME_TEST_VTABLE: rt::Const<
    (rt::VTable<DateTestDaylightSavingsTimeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DateTestDaylightSavingsTimeTestVtable {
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

pub static LEGACY_PARSE_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn date_parse_legacy_counter_callback(isolate: Ptr<v8_isolate::Isolate>, feature: UseCounterFeature) {
    if matches!(feature, UseCounterFeature::LegacyDateParser) {
        *LEGACY_PARSE_COUNT.p().m() = (*LEGACY_PARSE_COUNT.p()).wrapping_add(1);
    }
}

pub unsafe fn date_parse_legacy_counter_callback_plain(p0: *mut v8_isolate::Isolate, p1: u32) {
    date_parse_legacy_counter_callback(Ptr::new(p0), UseCounterFeature::from_raw(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDateParseLegacyUseCounterTest {
    pub base: DateTest,
}

rt::derives!(DateTestDateParseLegacyUseCounterTest, base: DateTest);

impl DateTestDateParseLegacyUseCounterTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::isolate(self).set_use_counter_callback(Some(date_parse_legacy_counter_callback_plain));
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        TestWithIsolate::run_js(self, c"Date.parse('2015-02-31')".p());
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        TestWithIsolate::run_js(self, c"Date.parse('2015-02-31T11:22:33.444Z01:23')".p());
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        TestWithIsolate::run_js(self, c"Date.parse('2015-02-31T11:22:33.444')".p());
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        TestWithIsolate::run_js(self, c"Date.parse('2000 01 01')".p());
        check_eq!(1, *LEGACY_PARSE_COUNT.p(), c"1 == legacy_parse_count");
        TestWithIsolate::run_js(self, c"Date.parse('2015-02-31T11:22:33.444     ')".p());
        check_eq!(1, *LEGACY_PARSE_COUNT.p(), c"1 == legacy_parse_count");
    }
}

pub static DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_date_test_date_parse_legacy_use_counter_test_test_info() {
    *DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DateTest".p(), rt::zeroed!(allocator<i8>))).0), c"DateParseLegacyUseCounter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/date/date-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_date_test(), SuiteApiResolver::<DateTest>::get_set_up_case_or_suite(c"../../test/unittests/date/date-unittest.cc".p(), 155), SuiteApiResolver::<DateTest>::get_tear_down_case_or_suite(c"../../test/unittests/date/date-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDateTestDateParseLegacyUseCounterTest>(TestFactoryImpl::<DateTestDateParseLegacyUseCounterTest>::new_date_test_date_parse_legacy_use_counter_test())).0).release().cast())
    };
}

impl DateTestDateParseLegacyUseCounterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DateTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DateTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDateParseLegacyUseCounterTestVtable {
    pub destroy: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest),
    pub delete: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest),
    pub set_up: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest),
    pub tear_down: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest),
    pub test_body: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest),
    pub setup: unsafe fn(*mut DateTestDateParseLegacyUseCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<DateTestDateParseLegacyUseCounterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DateTestDateParseLegacyUseCounterTestVtable {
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
