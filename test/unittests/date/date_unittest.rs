// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-unittest.cc

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5c65_c5c65, make_unique_T_712, unique_ptr_ec64};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::date::date::{DateCache, DateCache_vtable};
use crate::src::execution::isolate::Isolate;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DateTest;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest_vtable {
    pub destroy: unsafe fn(*mut DateTest),
    pub delete: unsafe fn(*mut DateTest),
    pub SetUp: unsafe fn(*mut DateTest),
    pub TearDown: unsafe fn(*mut DateTest),
    pub TestBody: unsafe fn(*mut DateTest),
    pub Setup: unsafe fn(*mut DateTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DateTest_VTABLE: rt::Const<(rt::VTable<DateTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DateTest_vtable {
        destroy: DateTest::dtor,
        delete: |p0| unsafe {
            DateTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DateTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const DateTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn CheckDST(this: *mut Self, time: isize) {
        let date_cache = Isolate::date_cache(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let actual = DateCache::ToLocal(date_cache, time);
        let expected = time.wrapping_add(((**(date_cache as *const *const DateCache_vtable)).GetLocalOffsetFromOS)(
            date_cache, time, true,
        ) as isize);
        let _cmp = CmpEQImpl_isize_isize(actual, expected);
        rt::check!(_cmp, V8_Fatal, c"actual == expected");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheMock {
    pub base: DateCache,
    pub local_offset_: i32,
    pub rules_: *mut DateCacheMock_Rule,
    pub rules_count_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheMock_vtable {
    pub destroy: unsafe fn(*mut DateCacheMock),
    pub delete: unsafe fn(*mut DateCacheMock),
    pub GetDaylightSavingsOffsetFromOS: unsafe fn(*mut DateCacheMock, isize) -> i32,
    pub GetLocalOffsetFromOS: unsafe fn(*mut DateCacheMock, isize, bool) -> i32,
}

pub static DateCacheMock_VTABLE: rt::Const<(rt::VTable<DateCacheMock_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DateCacheMock_vtable {
        destroy: DateCacheMock::dtor,
        delete: |p0| unsafe {
            DateCacheMock::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetDaylightSavingsOffsetFromOS: DateCacheMock::GetDaylightSavingsOffsetFromOS,
        GetLocalOffsetFromOS: DateCacheMock::GetLocalOffsetFromOS,
    },
},));

impl DateCacheMock {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateCache::dtor(this as *mut DateCache); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheMock_Rule {
    pub year: i32,
    pub start_month: i32,
    pub start_day: i32,
    pub end_month: i32,
    pub end_day: i32,
    pub offset_sec: i32,
}

impl DateCacheMock {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, local_offset: i32, rules: *mut DateCacheMock_Rule, rules_count: i32) {
        DateCache::ctor(this as *mut DateCache);
        (*this).base.vptr = &raw const DateCacheMock_VTABLE.0.0.slots as *const rt::Table;
        (*this).local_offset_ = local_offset;
        (*this).rules_ = rules;
        (*this).rules_count_ = rules_count;
    }

    #[inline]
    pub unsafe fn GetDaylightSavingsOffsetFromOS(this: *mut Self, time_sec: isize) -> i32 {
        let days = DateCache::DaysFromTime(time_sec.wrapping_mul(1000));
        let time_in_day_sec = DateCache::TimeInDay(time_sec.wrapping_mul(1000), days) / 1000;
        let mut year: i32 = 0;
        let mut month: i32 = 0;
        let mut day: i32 = 0;
        DateCache::YearMonthDayFromDays(this as *mut DateCache, days, &raw mut year, &raw mut month, &raw mut day);
        let rule = Self::FindRuleFor(this, year, month, day, time_in_day_sec);
        if rule.is_null() { 0 } else { (*rule).offset_sec.wrapping_mul(1000) }
    }

    #[inline]
    pub unsafe fn GetLocalOffsetFromOS(this: *mut Self, time_ms: isize, is_utc: bool) -> i32 {
        (*this).local_offset_.wrapping_add(Self::GetDaylightSavingsOffsetFromOS(this, time_ms / 1000))
    }

    #[inline]
    pub unsafe fn FindRuleFor(
        this: *mut Self,
        year: i32,
        month: i32,
        day: i32,
        time_in_day_sec: i32,
    ) -> *mut DateCacheMock_Rule {
        let mut result: *mut DateCacheMock_Rule = std::ptr::null_mut::<DateCacheMock_Rule>();
        let mut i: i32 = 0;
        while i < (*this).rules_count_ {
            if Self::Match(this, (*this).rules_.offset(i as isize), year, month, day, time_in_day_sec) {
                result = (*this).rules_.offset(i as isize);
            }
            i = i.wrapping_add(1);
        }
        result
    }

    #[inline]
    pub unsafe fn Match(
        this: *mut Self,
        rule: *mut DateCacheMock_Rule,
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
        let start_day = Self::ComputeRuleDay(this, year, (*rule).start_month, (*rule).start_day);
        if (*rule).start_month == month && start_day > day {
            return false;
        }
        if (*rule).start_month == month && start_day == day && 2 * 3600 > time_in_day_sec {
            return false;
        }
        let end_day = Self::ComputeRuleDay(this, year, (*rule).end_month, (*rule).end_day);
        if (*rule).end_month == month && end_day < day {
            return false;
        }
        if (*rule).end_month == month && end_day == day && 2 * 3600 <= time_in_day_sec {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn ComputeRuleDay(this: *mut Self, year: i32, month: i32, mut day: i32) -> i32 {
        if day != 0 {
            return day;
        }
        let days = DateCache::DaysFromYearMonth(this as *mut DateCache, year, month);
        // Find the first Sunday of the month.
        while DateCache::Weekday(this as *mut DateCache, days.wrapping_add(day)) != 6 {
            day = day.wrapping_add(1);
        }
        day.wrapping_add(1)
    }
}

pub unsafe fn TimeFromYearMonthDay(date_cache: *mut DateCache, year: i32, month: i32, day: i32) -> isize {
    let result = DateCache::DaysFromYearMonth(date_cache, year, month) as isize;
    result.wrapping_add(day as isize).wrapping_sub(1).wrapping_mul(DateCache::kMsPerDay)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest_DaylightSavingsTime_Test {
    pub base: DateTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest_DaylightSavingsTime_Test_vtable {
    pub destroy: unsafe fn(*mut DateTest_DaylightSavingsTime_Test),
    pub delete: unsafe fn(*mut DateTest_DaylightSavingsTime_Test),
    pub SetUp: unsafe fn(*mut DateTest_DaylightSavingsTime_Test),
    pub TearDown: unsafe fn(*mut DateTest_DaylightSavingsTime_Test),
    pub TestBody: unsafe fn(*mut DateTest_DaylightSavingsTime_Test),
    pub Setup: unsafe fn(*mut DateTest_DaylightSavingsTime_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DateTest_DaylightSavingsTime_Test_VTABLE: rt::Const<
    (rt::VTable<DateTest_DaylightSavingsTime_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DateTest_DaylightSavingsTime_Test_vtable {
        destroy: DateTest_DaylightSavingsTime_Test::dtor,
        delete: |p0| unsafe {
            DateTest_DaylightSavingsTime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DateTest_DaylightSavingsTime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DateTest_DaylightSavingsTime_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DateTest::ctor(this as *mut DateTest);
        *(this as *mut *const rt::Table) =
            &raw const DateTest_DaylightSavingsTime_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let mut rules: [DateCacheMock_Rule; 4] = [
            /* DST from March to November in any year. */
            DateCacheMock_Rule { year: 0, start_month: 2, start_day: 0, end_month: 10, end_day: 0, offset_sec: 3600 },
            /* DST from March to August 20 in 2010. */
            DateCacheMock_Rule {
                year: 2010,
                start_month: 2,
                start_day: 0,
                end_month: 7,
                end_day: 20,
                offset_sec: 3600,
            },
            /* No DST from August 20 to September 10 in 2010. */
            DateCacheMock_Rule { year: 2010, start_month: 7, start_day: 20, end_month: 8, end_day: 10, offset_sec: 0 },
            /* DST from September 10 to November in 2010. */
            DateCacheMock_Rule {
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
        DateCacheMock::ctor(
            date_cache,
            local_offset_ms,
            &raw mut rules as *mut DateCacheMock_Rule,
            rt::len(&raw const rules) as i32,
        );
        Isolate::set_date_cache(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ) as *mut Isolate,
            date_cache as *mut DateCache,
        );
        let start_of_2010 = TimeFromYearMonthDay(date_cache as *mut DateCache, 2010, 0, 1);
        let start_of_2011 = TimeFromYearMonthDay(date_cache as *mut DateCache, 2011, 0, 1);
        let august_20 = TimeFromYearMonthDay(date_cache as *mut DateCache, 2010, 7, 20);
        let september_10 = TimeFromYearMonthDay(date_cache as *mut DateCache, 2010, 8, 10);
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add(september_10) / 2);
        DateTest::CheckDST(this as *mut DateTest, september_10);
        DateTest::CheckDST(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize));
        DateTest::CheckDST(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize));
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::CheckDST(this as *mut DateTest, august_20);
        // Check each day of 2010.
        let mut time = start_of_2011.wrapping_add((2i32 * 3600) as isize);
        while time >= start_of_2010 {
            DateTest::CheckDST(this as *mut DateTest, time);
            DateTest::CheckDST(this as *mut DateTest, time.wrapping_sub(1000));
            DateTest::CheckDST(this as *mut DateTest, time.wrapping_add(1000));
            time = time.wrapping_sub(DateCache::kMsPerDay);
        }
        // Check one day from 2010 to 2100.
        let mut year: i32 = 2100;
        while year >= 2010 {
            DateTest::CheckDST(this as *mut DateTest, TimeFromYearMonthDay(date_cache as *mut DateCache, year, 5, 5));
            year = year.wrapping_sub(1);
        }
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add(september_10) / 2);
        DateTest::CheckDST(this as *mut DateTest, september_10);
        DateTest::CheckDST(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize));
        DateTest::CheckDST(this as *mut DateTest, september_10.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize));
        DateTest::CheckDST(this as *mut DateTest, august_20.wrapping_add((2i32 * 3600) as isize).wrapping_sub(1000));
        DateTest::CheckDST(this as *mut DateTest, august_20);
    }
}

pub static DateTest_DaylightSavingsTime_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DateTest_DaylightSavingsTime_Test_test_info_() {
    *DateTest_DaylightSavingsTime_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c65_c5c65);
        string::ctor_0(t_1.p(), c"DateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DaylightSavingsTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_DateTest(),
            SuiteApiResolver::<DateTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<DateTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                99,
            ),
            __Cr_unique_ptr_5c65_c5c65::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DateTest_DaylightSavingsTime_Test>>(TestFactoryImpl::<
                    DateTest_DaylightSavingsTime_Test,
                >::internal_new_2439c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateTest_DaylightSavingsTime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateTest::dtor(this as *mut DateTest); }
}

pub static legacy_parse_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn DateParseLegacyCounterCallback(
    isolate: *mut crate::include::v8_isolate::Isolate,
    feature: Isolate_UseCounterFeature,
) {
    if feature == crate::include::v8_isolate::Isolate::kLegacyDateParser {
        *legacy_parse_count.p() = (*legacy_parse_count.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest_DateParseLegacyUseCounter_Test {
    pub base: DateTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTest_DateParseLegacyUseCounter_Test_vtable {
    pub destroy: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test),
    pub delete: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test),
    pub SetUp: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test),
    pub TearDown: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test),
    pub TestBody: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test),
    pub Setup: unsafe fn(*mut DateTest_DateParseLegacyUseCounter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DateTest_DateParseLegacyUseCounter_Test_VTABLE: rt::Const<(
    rt::VTable<DateTest_DateParseLegacyUseCounter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DateTest_DateParseLegacyUseCounter_Test_vtable {
        destroy: DateTest_DateParseLegacyUseCounter_Test::dtor,
        delete: |p0| unsafe {
            DateTest_DateParseLegacyUseCounter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DateTest_DateParseLegacyUseCounter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DateTest_DateParseLegacyUseCounter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DateTest::ctor(this as *mut DateTest);
        *(this as *mut *const rt::Table) =
            &raw const DateTest_DateParseLegacyUseCounter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        crate::include::v8_isolate::Isolate::SetUseCounterCallback(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(DateParseLegacyCounterCallback),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == legacy_parse_count");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Date.parse('2015-02-31')".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == legacy_parse_count");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Date.parse('2015-02-31T11:22:33.444Z01:23')".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == legacy_parse_count");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Date.parse('2015-02-31T11:22:33.444')".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"0 == legacy_parse_count");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Date.parse('2000 01 01')".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == legacy_parse_count");
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"Date.parse('2015-02-31T11:22:33.444     ')".as_ptr(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *legacy_parse_count.p());
        rt::check!(_cmp, V8_Fatal, c"1 == legacy_parse_count");
    }
}

pub static DateTest_DateParseLegacyUseCounter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DateTest_DateParseLegacyUseCounter_Test_test_info_() {
    *DateTest_DateParseLegacyUseCounter_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ec64);
            string::ctor_0(t_1.p(), c"DateTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DateParseLegacyUseCounter".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_DateTest(),
                SuiteApiResolver::<DateTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                    155,
                ),
                SuiteApiResolver::<DateTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/date/date-unittest.cc".as_ptr(),
                    155,
                ),
                unique_ptr_ec64::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DateTest_DateParseLegacyUseCounter_Test>>(
                        TestFactoryImpl::<DateTest_DateParseLegacyUseCounter_Test>::internal_new_1f7e6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DateTest_DateParseLegacyUseCounter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DateTest::dtor(this as *mut DateTest); }
}
