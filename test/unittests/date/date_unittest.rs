// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{
    UniquePtrDateTestDateParseLegacyUseCounterTest, UniquePtrDateTestDaylightSavingsTimeTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::src::date::date::{DateCache, DateCacheVtable};
use crate::src::execution::isolate::Isolate;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_date_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn check_dst(this: *mut Self, time: isize) {
        let date_cache = Isolate::date_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let actual = DateCache::to_local(date_cache, time);
        let expected = time.wrapping_add(((**(date_cache as *const *const DateCacheVtable)).get_local_offset_from_os)(
            date_cache, time, true,
        ) as isize);
        let _cmp = cmp_eq_impl_isize_isize(actual, expected);
        rt::check!(_cmp, v8_fatal, c"actual == expected");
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
    type_info: std::ptr::null(),
    slots: DateTestVtable {
        destroy: DateTest::destroy,
        delete: |p0| unsafe {
            DateTest::destroy(p0);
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
pub struct DateCacheMock {
    pub base: DateCache,
    pub local_offset: i32,
    pub rules: *mut DateCacheMockRule,
    pub rules_count: i32,
}

impl DateCacheMock {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateCache::destroy(this as *mut DateCache); }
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
    pub unsafe fn construct(this: *mut Self, local_offset: i32, rules: *mut DateCacheMockRule, rules_count: i32) {
        DateCache::construct(this as *mut DateCache);
        (*this).base.vptr = &raw const DATE_CACHE_MOCK_VTABLE.0.0.slots as *const rt::Table;
        (*this).local_offset = local_offset;
        (*this).rules = rules;
        (*this).rules_count = rules_count;
    }

    #[inline]
    pub unsafe fn get_daylight_savings_offset_from_os(this: *mut Self, time_sec: isize) -> i32 {
        let days = DateCache::days_from_time(time_sec.wrapping_mul(1000));
        let time_in_day_sec = DateCache::time_in_day(time_sec.wrapping_mul(1000), days) / 1000;
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        DateCache::year_month_day_from_days(this as *mut DateCache, days, &raw mut year, &raw mut month, &raw mut day);
        let rule = Self::find_rule_for(this, year, month, day, time_in_day_sec);
        if rule.is_null() { 0 } else { (*rule).offset_sec.wrapping_mul(1000) }
    }

    #[inline]
    pub unsafe fn get_local_offset_from_os(this: *mut Self, time_ms: isize, is_utc: bool) -> i32 {
        (*this).local_offset.wrapping_add(Self::get_daylight_savings_offset_from_os(this, time_ms / 1000))
    }

    #[inline]
    pub unsafe fn find_rule_for(
        this: *mut Self,
        year: i32,
        month: i32,
        day: i32,
        time_in_day_sec: i32,
    ) -> *mut DateCacheMockRule {
        let mut result: *mut DateCacheMockRule = std::ptr::null_mut::<DateCacheMockRule>();
        let mut i: i32 = 0;
        while i < (*this).rules_count {
            if Self::match_(this, (*this).rules.offset(i as isize), year, month, day, time_in_day_sec) {
                result = (*this).rules.offset(i as isize);
            }
            i += 1;
        }
        result
    }

    #[inline]
    pub unsafe fn match_(
        this: *mut Self,
        rule: *mut DateCacheMockRule,
        year: i32,
        month: i32,
        day: i32,
        time_in_day_sec: i32,
    ) -> bool {
        if (*rule).year != 0 && (*rule).year != year {
            return false;
        }
        if (*rule).start_month > month {
            return false;
        }
        if (*rule).end_month < month {
            return false;
        }
        let start_day = Self::compute_rule_day(this, year, (*rule).start_month, (*rule).start_day);
        if (*rule).start_month == month && start_day > day {
            return false;
        }
        if (*rule).start_month == month && start_day == day && 2 * 3600 > time_in_day_sec {
            return false;
        }
        let end_day = Self::compute_rule_day(this, year, (*rule).end_month, (*rule).end_day);
        if (*rule).end_month == month && end_day < day {
            return false;
        }
        if (*rule).end_month == month && end_day == day && 2 * 3600 <= time_in_day_sec {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn compute_rule_day(this: *mut Self, year: i32, month: i32, mut day: i32) -> i32 {
        if day != 0 {
            return day;
        }
        let days = DateCache::days_from_year_month(this as *mut DateCache, year, month);
        // Find the first Sunday of the month.
        while DateCache::weekday(this as *mut DateCache, days.wrapping_add(day)) != 6 {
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
    type_info: std::ptr::null(),
    slots: DateCacheMockVtable {
        destroy: DateCacheMock::destroy,
        delete: |p0| unsafe {
            DateCacheMock::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_daylight_savings_offset_from_os: DateCacheMock::get_daylight_savings_offset_from_os,
        get_local_offset_from_os: DateCacheMock::get_local_offset_from_os,
    },
},));

pub unsafe fn time_from_year_month_day(date_cache: *mut DateCache, year: i32, month: i32, day: i32) -> isize {
    let result = DateCache::days_from_year_month(date_cache, year, month) as isize;
    (result + day as isize - 1) * DateCache::MS_PER_DAY
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDaylightSavingsTimeTest {
    pub base: DateTest,
}

impl DateTestDaylightSavingsTimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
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
        let date_cache = rt::operator_new(size_of::<DateCacheMock>()) as *mut DateCacheMock;
        DateCacheMock::construct(
            date_cache,
            local_offset_ms,
            &raw mut rules as *mut DateCacheMockRule,
            arraysize_2!(rules),
        );
        Isolate::set_date_cache(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut Isolate,
            date_cache as *mut DateCache,
        );
        let start_of_2010 = time_from_year_month_day(date_cache as *mut DateCache, 2010, 0, 1);
        let start_of_2011 = time_from_year_month_day(date_cache as *mut DateCache, 2011, 0, 1);
        let august_20 = time_from_year_month_day(date_cache as *mut DateCache, 2010, 7, 20);
        let september_10 = time_from_year_month_day(date_cache as *mut DateCache, 2010, 8, 10);
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add(september_10) / 2);
        DateTest::check_dst(this as *mut DateTest, september_10);
        DateTest::check_dst(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize));
        DateTest::check_dst(
            this as *mut DateTest,
            september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000),
        );
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize));
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::check_dst(this as *mut DateTest, august_20);
        // Check each day of 2010.
        let mut time = start_of_2011.wrapping_add((2i32 * 3600) as isize);
        while time >= start_of_2010 {
            DateTest::check_dst(this as *mut DateTest, time);
            DateTest::check_dst(this as *mut DateTest, time.wrapping_sub(1000));
            DateTest::check_dst(this as *mut DateTest, time.wrapping_add(1000));
            time = time.wrapping_sub(DateCache::MS_PER_DAY);
        }
        // Check one day from 2010 to 2100.
        let mut year: i32 = 2100;
        while year >= 2010 {
            DateTest::check_dst(
                this as *mut DateTest,
                time_from_year_month_day(date_cache as *mut DateCache, year, 5, 5),
            );
            year -= 1;
        }
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add(september_10) / 2);
        DateTest::check_dst(this as *mut DateTest, september_10);
        DateTest::check_dst(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize));
        DateTest::check_dst(
            this as *mut DateTest,
            september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000),
        );
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize));
        DateTest::check_dst(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::check_dst(this as *mut DateTest, august_20);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDateTestDaylightSavingsTimeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DaylightSavingsTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            get_type_id_date_test(),
            SuiteApiResolver::<DateTest>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<DateTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrDateTestDaylightSavingsTimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DateTestDaylightSavingsTimeTest>>(
                    TestFactoryImplVtable::<DateTestDaylightSavingsTimeTest>::new_date_test_daylight_savings_time_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateTestDaylightSavingsTimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DateTest::construct(this as *mut DateTest);
        *(this as *mut *const rt::Table) =
            &raw const DATE_TEST_DAYLIGHT_SAVINGS_TIME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateTest::destroy(this as *mut DateTest); }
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
    type_info: std::ptr::null(),
    slots: DateTestDaylightSavingsTimeTestVtable {
        destroy: DateTestDaylightSavingsTimeTest::destroy,
        delete: |p0| unsafe {
            DateTestDaylightSavingsTimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DateTestDaylightSavingsTimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static LEGACY_PARSE_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn date_parse_legacy_counter_callback(isolate: *mut v8_isolate::Isolate, feature: UseCounterFeature) {
    if matches!(feature, UseCounterFeature::LegacyDateParser) {
        *LEGACY_PARSE_COUNT.p() = (*LEGACY_PARSE_COUNT.p()).wrapping_add(1);
    }
}

pub unsafe fn date_parse_legacy_counter_callback_plain(p0: *mut v8_isolate::Isolate, p1: u32) {
    date_parse_legacy_counter_callback(p0, UseCounterFeature::use_counter_feature(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTestDateParseLegacyUseCounterTest {
    pub base: DateTest,
}

impl DateTestDateParseLegacyUseCounterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        v8_isolate::Isolate::set_use_counter_callback(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(date_parse_legacy_counter_callback_plain),
        );
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Date.parse('2015-02-31')".as_ptr(),
        );
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Date.parse('2015-02-31T11:22:33.444Z01:23')".as_ptr(),
        );
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Date.parse('2015-02-31T11:22:33.444')".as_ptr(),
        );
        check_eq!(0, *LEGACY_PARSE_COUNT.p(), c"0 == legacy_parse_count");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Date.parse('2000 01 01')".as_ptr(),
        );
        check_eq!(1, *LEGACY_PARSE_COUNT.p(), c"1 == legacy_parse_count");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"Date.parse('2015-02-31T11:22:33.444     ')".as_ptr(),
        );
        check_eq!(1, *LEGACY_PARSE_COUNT.p(), c"1 == legacy_parse_count");
    }
}

pub static DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_date_test_date_parse_legacy_use_counter_test_test_info() {
    *DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDateTestDateParseLegacyUseCounterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DateParseLegacyUseCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_date_test(),
            SuiteApiResolver::<DateTest>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<DateTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrDateTestDateParseLegacyUseCounterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DateTestDateParseLegacyUseCounterTest>>(TestFactoryImplVtable::<DateTestDateParseLegacyUseCounterTest>::new_date_test_date_parse_legacy_use_counter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateTestDateParseLegacyUseCounterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DateTest::construct(this as *mut DateTest);
        *(this as *mut *const rt::Table) =
            &raw const DATE_TEST_DATE_PARSE_LEGACY_USE_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DateTest::destroy(this as *mut DateTest); }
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
    type_info: std::ptr::null(),
    slots: DateTestDateParseLegacyUseCounterTestVtable {
        destroy: DateTestDateParseLegacyUseCounterTest::destroy,
        delete: |p0| unsafe {
            DateTestDateParseLegacyUseCounterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DateTestDateParseLegacyUseCounterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
