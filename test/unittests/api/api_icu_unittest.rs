// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-icu-unittest.cc

use crate::imports::{construct_copy, construct_with_language, get_default, set_default};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest,
    UniquePtrApiIcuTestLocaleConfigurationChangeNotificationTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_success};
use crate::src::base::logging::{check, check_4};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_api_icu_test;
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
pub struct ApiIcuTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ApiIcuTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const API_ICU_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn check_locale_specific_values(this: *mut Self, locale: *const i8, date: *const i8, number: *const i8) {
        check!(Value::strict_equals(Local::<String>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, locale)) as *const Value, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Intl.NumberFormat().resolvedOptions().locale".as_ptr())), c"NewString(locale)->StrictEquals( RunJS(\"Intl.NumberFormat().resolvedOptions().locale\"))");
        check!(Value::strict_equals(Local::<String>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, date)) as *const Value, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"new Date('02/14/2020 13:45').toLocaleString()".as_ptr())), c"NewString(date)->StrictEquals( RunJS(\"new Date('02/14/2020 13:45').toLocaleString()\"))");
        check!(Value::strict_equals(Local::<String>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, number)) as *const Value, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Number(10000.3).toLocaleString()".as_ptr())), c"NewString(number)->StrictEquals( RunJS(\"Number(10000.3).toLocaleString()\"))");
    }

    #[inline]
    pub unsafe fn set_icu_locale(this: *mut Self, locale_name: *const i8) {
        let mut error_code = U_ZERO_ERROR;
        rt::object!(
            Locale,
            locale = construct_with_language(
                locale_name,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>()
            )
        );
        set_default(locale, &raw mut error_code);
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }

    #[inline]
    pub unsafe fn check_locale_case_mapping(this: *mut Self, locale_name: *const i8, expression: *const i8) {
        Self::set_icu_locale(this, locale_name);
        Isolate::locale_configuration_change_notification(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        check!(
            Value::is_true(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                expression
            ))),
            c"RunJS(expression)->IsTrue()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTestVtable {
    pub destroy: unsafe fn(*mut ApiIcuTest),
    pub delete: unsafe fn(*mut ApiIcuTest),
    pub set_up: unsafe fn(*mut ApiIcuTest),
    pub tear_down: unsafe fn(*mut ApiIcuTest),
    pub test_body: unsafe fn(*mut ApiIcuTest),
    pub setup: unsafe fn(*mut ApiIcuTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_ICU_TEST_VTABLE: rt::Const<(rt::VTable<ApiIcuTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTestVtable {
        destroy: ApiIcuTest::destroy,
        delete: |p0| unsafe {
            ApiIcuTest::destroy(p0);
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
pub struct ApiIcuTestLocaleConfigurationChangeNotificationTest {
    pub base: ApiIcuTest,
}

impl ApiIcuTestLocaleConfigurationChangeNotificationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(Locale, default_locale = construct_copy(get_default()));
        ApiIcuTest::set_icu_locale(this as *mut ApiIcuTest, c"en_US".as_ptr());
        Isolate::locale_configuration_change_notification(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        ApiIcuTest::check_locale_specific_values(
            this as *mut ApiIcuTest,
            c"en-US".as_ptr(),
            c"2/14/2020, 1:45:00 PM".as_ptr(),
            c"10,000.3".as_ptr(),
        );
        ApiIcuTest::set_icu_locale(this as *mut ApiIcuTest, c"ru_RU".as_ptr());
        Isolate::locale_configuration_change_notification(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        ApiIcuTest::check_locale_specific_values(
            this as *mut ApiIcuTest,
            c"ru-RU".as_ptr(),
            c"14.02.2020, 13:45:00".as_ptr(),
            c"10 000,3".as_ptr(),
        );
        ApiIcuTest::set_icu_locale(this as *mut ApiIcuTest, c"zh_CN".as_ptr());
        Isolate::locale_configuration_change_notification(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        ApiIcuTest::check_locale_specific_values(
            this as *mut ApiIcuTest,
            c"zh-CN".as_ptr(),
            c"2020/2/14 13:45:00".as_ptr(),
            c"10,000.3".as_ptr(),
        );
        let mut error_code = U_ZERO_ERROR;
        set_default(default_locale, &raw mut error_code);
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiIcuTestLocaleConfigurationChangeNotificationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiIcuTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LocaleConfigurationChangeNotification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_type_id_api_icu_test(),
            SuiteApiResolver::<ApiIcuTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<ApiIcuTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrApiIcuTestLocaleConfigurationChangeNotificationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiIcuTestLocaleConfigurationChangeNotificationTest>>(TestFactoryImplVtable::<ApiIcuTestLocaleConfigurationChangeNotificationTest>::new_api_icu_test_locale_configuration_change_notification_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiIcuTestLocaleConfigurationChangeNotificationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiIcuTest::construct(this as *mut ApiIcuTest);
        *(this as *mut *const rt::Table) =
            &raw const API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiIcuTest::destroy(this as *mut ApiIcuTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTestLocaleConfigurationChangeNotificationTestVtable {
    pub destroy: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest),
    pub delete: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest),
    pub set_up: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest),
    pub tear_down: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest),
    pub test_body: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest),
    pub setup:
        unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiIcuTestLocaleConfigurationChangeNotificationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTestLocaleConfigurationChangeNotificationTestVtable {
        destroy: ApiIcuTestLocaleConfigurationChangeNotificationTest::destroy,
        delete: |p0| unsafe {
            ApiIcuTestLocaleConfigurationChangeNotificationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiIcuTestLocaleConfigurationChangeNotificationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    pub base: ApiIcuTest,
}

impl ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(Locale, default_locale = construct_copy(get_default()));
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"en_US".as_ptr(),
            c"'i'.toLocaleUpperCase() === 'I' && 'I'.toLocaleLowerCase() === 'i'".as_ptr(),
        );
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"tr_TR".as_ptr(),
            c"'I'.toLocaleLowerCase() === '\\u0131' && 'i'.toLocaleUpperCase() === '\\u0130'".as_ptr(),
        );
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"az_AZ".as_ptr(),
            c"'i'.toLocaleUpperCase() === '\\u0130'".as_ptr(),
        );
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"el_GR".as_ptr(),
            c"'\\u03ac\\u03cc\\u03cd\\u03ce'.toLocaleUpperCase() === '\\u0391\\u039f\\u03ab\\u03a9'".as_ptr(),
        );
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"lt_LT".as_ptr(),
            c"'i\\u0307'.toLocaleUpperCase() === 'I'".as_ptr(),
        );
        ApiIcuTest::check_locale_case_mapping(
            this as *mut ApiIcuTest,
            c"en_US".as_ptr(),
            c"'i'.toLocaleUpperCase() === 'I'".as_ptr(),
        );
        let mut error_code = U_ZERO_ERROR;
        set_default(default_locale, &raw mut error_code);
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }
}

pub static API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_api_icu_test_locale_configuration_change_notification_case_mapping_test_test_info() {
    *API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ApiIcuTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LocaleConfigurationChangeNotificationCaseMapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_api_icu_test(),
            SuiteApiResolver::<ApiIcuTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<ApiIcuTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest>>(TestFactoryImplVtable::<ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest>::new_api_icu_test_locale_configuration_change_notification_case_mapping_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ApiIcuTest::construct(this as *mut ApiIcuTest);
        *(this as *mut *const rt::Table) =
            &raw const API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ApiIcuTest::destroy(this as *mut ApiIcuTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTestVtable {
    pub destroy: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest),
    pub delete: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest),
    pub set_up: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest),
    pub tear_down: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest),
    pub test_body: unsafe fn(*mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest),
    pub setup: unsafe fn(
        *mut ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTestVtable {
        destroy: ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest::destroy,
        delete: |p0| unsafe {
            ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
