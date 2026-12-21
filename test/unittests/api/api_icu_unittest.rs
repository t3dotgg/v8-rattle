// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-icu-unittest.cc

use std::ptr;
use crate::imports::{construct_copy, construct_with_language, get_default, set_default};
use crate::lib::memory::{
    UniquePtrApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest,
    UniquePtrApiIcuTestLocaleConfigurationChangeNotificationTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_success};
use crate::src::base::logging::{check, check_4};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_api_icu_test;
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
pub struct ApiIcuTest {
    pub base: TestWithContext,
}

rt::derives!(ApiIcuTest, base: TestWithContext);

impl ApiIcuTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(API_ICU_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn check_locale_specific_values(&self, locale: Ptr<i8>, date: Ptr<i8>, number: Ptr<i8>) {
        check!(
            TestWithIsolate::new_string(self, locale)
                .strict_equals(TestWithIsolate::run_js(self, c"Intl.NumberFormat().resolvedOptions().locale".p())),
            c"NewString(locale)->StrictEquals( RunJS(\"Intl.NumberFormat().resolvedOptions().locale\"))"
        );
        check!(
            TestWithIsolate::new_string(self, date)
                .strict_equals(TestWithIsolate::run_js(self, c"new Date('02/14/2020 13:45').toLocaleString()".p())),
            c"NewString(date)->StrictEquals( RunJS(\"new Date('02/14/2020 13:45').toLocaleString()\"))"
        );
        check!(
            TestWithIsolate::new_string(self, number)
                .strict_equals(TestWithIsolate::run_js(self, c"Number(10000.3).toLocaleString()".p())),
            c"NewString(number)->StrictEquals( RunJS(\"Number(10000.3).toLocaleString()\"))"
        );
    }

    #[inline]
    pub unsafe fn set_icu_locale(&self, locale_name: Ptr<i8>) {
        let mut error_code = U_ZERO_ERROR;
        rt::local!(locale, Locale);
        construct_with_language(locale.raw(), locale_name.raw(), ptr::null(), ptr::null(), ptr::null());
        let _locale = rt::guard(locale);
        set_default(locale.raw(), error_code.p().raw());
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }

    #[inline]
    pub unsafe fn check_locale_case_mapping(&self, locale_name: Ptr<i8>, expression: Ptr<i8>) {
        self.set_icu_locale(locale_name);
        TestWithIsolate::isolate(self).locale_configuration_change_notification();
        check!(TestWithIsolate::run_js(self, expression).is_true(), c"RunJS(expression)->IsTrue()");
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
    type_info: ptr::null(),
    slots: ApiIcuTestVtable {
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
pub struct ApiIcuTestLocaleConfigurationChangeNotificationTest {
    pub base: ApiIcuTest,
}

rt::derives!(ApiIcuTestLocaleConfigurationChangeNotificationTest, base: ApiIcuTest);

impl ApiIcuTestLocaleConfigurationChangeNotificationTest {
    pub unsafe fn test_body(&self) {
        rt::local!(default_locale, Locale);
        construct_copy(default_locale.raw(), get_default());
        let _default_locale = rt::guard(default_locale);
        self.set_icu_locale(c"en_US".p());
        TestWithIsolate::isolate(self).locale_configuration_change_notification();
        self.check_locale_specific_values(c"en-US".p(), c"2/14/2020, 1:45:00 PM".p(), c"10,000.3".p());
        self.set_icu_locale(c"ru_RU".p());
        TestWithIsolate::isolate(self).locale_configuration_change_notification();
        self.check_locale_specific_values(c"ru-RU".p(), c"14.02.2020, 13:45:00".p(), c"10 000,3".p());
        self.set_icu_locale(c"zh_CN".p());
        TestWithIsolate::isolate(self).locale_configuration_change_notification();
        self.check_locale_specific_values(c"zh-CN".p(), c"2020/2/14 13:45:00".p(), c"10,000.3".p());
        let mut error_code = U_ZERO_ERROR;
        set_default(default_locale.raw(), error_code.p().raw());
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiIcuTest".p(), rt::zeroed!(allocator<i8>))).0), c"LocaleConfigurationChangeNotification".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-icu-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_type_id_api_icu_test(), SuiteApiResolver::<ApiIcuTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-icu-unittest.cc".p(), 42), SuiteApiResolver::<ApiIcuTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-icu-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiIcuTestLocaleConfigurationChangeNotificationTest>(TestFactoryImpl::<ApiIcuTestLocaleConfigurationChangeNotificationTest>::new_api_icu_test_locale_configuration_change_notification_test())).0).release().cast())
    };
}

impl ApiIcuTestLocaleConfigurationChangeNotificationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiIcuTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiIcuTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ApiIcuTestLocaleConfigurationChangeNotificationTestVtable {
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
pub struct ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    pub base: ApiIcuTest,
}

rt::derives!(ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest, base: ApiIcuTest);

impl ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    pub unsafe fn test_body(&self) {
        rt::local!(default_locale, Locale);
        construct_copy(default_locale.raw(), get_default());
        let _default_locale = rt::guard(default_locale);
        self.check_locale_case_mapping(
            c"en_US".p(),
            c"'i'.toLocaleUpperCase() === 'I' && 'I'.toLocaleLowerCase() === 'i'".p(),
        );
        self.check_locale_case_mapping(
            c"tr_TR".p(),
            c"'I'.toLocaleLowerCase() === '\\u0131' && 'i'.toLocaleUpperCase() === '\\u0130'".p(),
        );
        self.check_locale_case_mapping(c"az_AZ".p(), c"'i'.toLocaleUpperCase() === '\\u0130'".p());
        self.check_locale_case_mapping(
            c"el_GR".p(),
            c"'\\u03ac\\u03cc\\u03cd\\u03ce'.toLocaleUpperCase() === '\\u0391\\u039f\\u03ab\\u03a9'".p(),
        );
        self.check_locale_case_mapping(c"lt_LT".p(), c"'i\\u0307'.toLocaleUpperCase() === 'I'".p());
        self.check_locale_case_mapping(c"en_US".p(), c"'i'.toLocaleUpperCase() === 'I'".p());
        let mut error_code = U_ZERO_ERROR;
        set_default(default_locale.raw(), error_code.p().raw());
        check_4!(u_success(error_code), c"U_SUCCESS(error_code)");
    }
}

pub static API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_api_icu_test_locale_configuration_change_notification_case_mapping_test_test_info() {
    *API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ApiIcuTest".p(), rt::zeroed!(allocator<i8>))).0), c"LocaleConfigurationChangeNotificationCaseMapping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/api-icu-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_api_icu_test(), SuiteApiResolver::<ApiIcuTest>::get_set_up_case_or_suite(c"../../test/unittests/api/api-icu-unittest.cc".p(), 62), SuiteApiResolver::<ApiIcuTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/api-icu-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest>(TestFactoryImpl::<ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest>::new_api_icu_test_locale_configuration_change_notification_case_mapping_test())).0).release().cast())
    };
}

impl ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ApiIcuTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(API_ICU_TEST_LOCALE_CONFIGURATION_CHANGE_NOTIFICATION_CASE_MAPPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ApiIcuTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ApiIcuTestLocaleConfigurationChangeNotificationCaseMappingTestVtable {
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
