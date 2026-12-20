// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/api-icu-unittest.cc

use crate::imports::{ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr, getDefault, icu_78_ctor_Locale_ref_4c688, setDefault};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_4681_e3f9619b23074681, make_unique_T_712, unique_ptr_1c16};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_SUCCESS, U_ZERO_ERROR};
use crate::src::base::logging::V8_Fatal;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ApiIcuTest;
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
pub struct ApiIcuTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTest_vtable {
    pub destroy: unsafe fn(*mut ApiIcuTest),
    pub delete: unsafe fn(*mut ApiIcuTest),
    pub SetUp: unsafe fn(*mut ApiIcuTest),
    pub TearDown: unsafe fn(*mut ApiIcuTest),
    pub TestBody: unsafe fn(*mut ApiIcuTest),
    pub Setup: unsafe fn(*mut ApiIcuTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiIcuTest_VTABLE: rt::Const<(rt::VTable<ApiIcuTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTest_vtable {
        destroy: ApiIcuTest::dtor,
        delete: |p0| unsafe {
            ApiIcuTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiIcuTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ApiIcuTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn CheckLocaleSpecificValues(this: *mut Self, locale: *const i8, date: *const i8, number: *const i8) {
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    locale
                )) as *const Value,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"Intl.NumberFormat().resolvedOptions().locale".as_ptr()
                )
            ),
            V8_Fatal,
            c"NewString(locale)->StrictEquals( RunJS(\"Intl.NumberFormat().resolvedOptions().locale\"))"
        );
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    date
                )) as *const Value,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"new Date('02/14/2020 13:45').toLocaleString()".as_ptr()
                )
            ),
            V8_Fatal,
            c"NewString(date)->StrictEquals( RunJS(\"new Date('02/14/2020 13:45').toLocaleString()\"))"
        );
        rt::check!(
            Value::StrictEquals(
                Local::<String_>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    number
                )) as *const Value,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"Number(10000.3).toLocaleString()".as_ptr()
                )
            ),
            V8_Fatal,
            c"NewString(number)->StrictEquals( RunJS(\"Number(10000.3).toLocaleString()\"))"
        );
    }

    #[inline]
    pub unsafe fn SetIcuLocale(this: *mut Self, locale_name: *const i8) {
        let mut error_code = U_ZERO_ERROR;
        rt::local!(locale, Locale);
        ctor_i8_ptr_i8_ptr_i8_ptr_i8_ptr(
            locale,
            locale_name,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        let _locale = rt::guard(locale);
        setDefault(locale, &raw mut error_code);
        rt::check!(U_SUCCESS(error_code) != 0, V8_Fatal, c"U_SUCCESS(error_code)");
    }

    #[inline]
    pub unsafe fn CheckLocaleCaseMapping(this: *mut Self, locale_name: *const i8, expression: *const i8) {
        Self::SetIcuLocale(this, locale_name);
        Isolate::LocaleConfigurationChangeNotification(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::check!(
            Value::IsTrue(Local::<Value>::op_arrow(
                &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    expression
                )
            )),
            V8_Fatal,
            c"RunJS(expression)->IsTrue()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTest_LocaleConfigurationChangeNotification_Test {
    pub base: ApiIcuTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTest_LocaleConfigurationChangeNotification_Test_vtable {
    pub destroy: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotification_Test),
    pub delete: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotification_Test),
    pub SetUp: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotification_Test),
    pub TearDown: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotification_Test),
    pub TestBody: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotification_Test),
    pub Setup: unsafe fn(
        *mut ApiIcuTest_LocaleConfigurationChangeNotification_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiIcuTest_LocaleConfigurationChangeNotification_Test_VTABLE: rt::Const<(
    rt::VTable<ApiIcuTest_LocaleConfigurationChangeNotification_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTest_LocaleConfigurationChangeNotification_Test_vtable {
        destroy: ApiIcuTest_LocaleConfigurationChangeNotification_Test::dtor,
        delete: |p0| unsafe {
            ApiIcuTest_LocaleConfigurationChangeNotification_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiIcuTest_LocaleConfigurationChangeNotification_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiIcuTest_LocaleConfigurationChangeNotification_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiIcuTest::ctor(this as *mut ApiIcuTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiIcuTest_LocaleConfigurationChangeNotification_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(default_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(default_locale, getDefault());
        let _default_locale = rt::guard(default_locale);
        ApiIcuTest::SetIcuLocale(this as *mut ApiIcuTest, c"en_US".as_ptr());
        Isolate::LocaleConfigurationChangeNotification(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        ApiIcuTest::CheckLocaleSpecificValues(
            this as *mut ApiIcuTest,
            c"en-US".as_ptr(),
            c"2/14/2020, 1:45:00 PM".as_ptr(),
            c"10,000.3".as_ptr(),
        );
        ApiIcuTest::SetIcuLocale(this as *mut ApiIcuTest, c"ru_RU".as_ptr());
        Isolate::LocaleConfigurationChangeNotification(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        ApiIcuTest::CheckLocaleSpecificValues(
            this as *mut ApiIcuTest,
            c"ru-RU".as_ptr(),
            c"14.02.2020, 13:45:00".as_ptr(),
            c"10 000,3".as_ptr(),
        );
        ApiIcuTest::SetIcuLocale(this as *mut ApiIcuTest, c"zh_CN".as_ptr());
        Isolate::LocaleConfigurationChangeNotification(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        ApiIcuTest::CheckLocaleSpecificValues(
            this as *mut ApiIcuTest,
            c"zh-CN".as_ptr(),
            c"2020/2/14 13:45:00".as_ptr(),
            c"10,000.3".as_ptr(),
        );
        let mut error_code = U_ZERO_ERROR;
        setDefault(default_locale, &raw mut error_code);
        rt::check!(U_SUCCESS(error_code) != 0, V8_Fatal, c"U_SUCCESS(error_code)");
    }
}

pub static ApiIcuTest_LocaleConfigurationChangeNotification_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiIcuTest_LocaleConfigurationChangeNotification_Test_test_info_() {
    *ApiIcuTest_LocaleConfigurationChangeNotification_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4681_e3f9619b23074681);
        string::ctor_0(t_1.p(), c"ApiIcuTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocaleConfigurationChangeNotification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiIcuTest(),
            SuiteApiResolver::<ApiIcuTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<ApiIcuTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_4681_e3f9619b23074681::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ApiIcuTest_LocaleConfigurationChangeNotification_Test>>(
                    TestFactoryImpl::<ApiIcuTest_LocaleConfigurationChangeNotification_Test>::internal_new_a0846(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiIcuTest_LocaleConfigurationChangeNotification_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiIcuTest::dtor(this as *mut ApiIcuTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test {
    pub base: ApiIcuTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_vtable {
    pub destroy: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test),
    pub delete: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test),
    pub SetUp: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test),
    pub TearDown: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test),
    pub TestBody: unsafe fn(*mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test),
    pub Setup: unsafe fn(
        *mut ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_VTABLE: rt::Const<(
    rt::VTable<ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_vtable {
        destroy: ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test::dtor,
        delete: |p0| unsafe {
            ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ApiIcuTest::ctor(this as *mut ApiIcuTest);
        *(this as *mut *const rt::Table) =
            &raw const ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(default_locale, Locale);
        icu_78_ctor_Locale_ref_4c688(default_locale, getDefault());
        let _default_locale = rt::guard(default_locale);
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"en_US".as_ptr(),
            c"'i'.toLocaleUpperCase() === 'I' && 'I'.toLocaleLowerCase() === 'i'".as_ptr(),
        );
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"tr_TR".as_ptr(),
            c"'I'.toLocaleLowerCase() === '\\u0131' && 'i'.toLocaleUpperCase() === '\\u0130'".as_ptr(),
        );
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"az_AZ".as_ptr(),
            c"'i'.toLocaleUpperCase() === '\\u0130'".as_ptr(),
        );
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"el_GR".as_ptr(),
            c"'\\u03ac\\u03cc\\u03cd\\u03ce'.toLocaleUpperCase() === '\\u0391\\u039f\\u03ab\\u03a9'".as_ptr(),
        );
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"lt_LT".as_ptr(),
            c"'i\\u0307'.toLocaleUpperCase() === 'I'".as_ptr(),
        );
        ApiIcuTest::CheckLocaleCaseMapping(
            this as *mut ApiIcuTest,
            c"en_US".as_ptr(),
            c"'i'.toLocaleUpperCase() === 'I'".as_ptr(),
        );
        let mut error_code = U_ZERO_ERROR;
        setDefault(default_locale, &raw mut error_code);
        rt::check!(U_SUCCESS(error_code) != 0, V8_Fatal, c"U_SUCCESS(error_code)");
    }
}

pub static ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_test_info_() {
    *ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c16);
        string::ctor_0(t_1.p(), c"ApiIcuTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocaleConfigurationChangeNotificationCaseMapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ApiIcuTest(),
            SuiteApiResolver::<ApiIcuTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<ApiIcuTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/api-icu-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_1c16::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test>,
                >(TestFactoryImpl::<
                    ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test,
                >::internal_new_daa18());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ApiIcuTest_LocaleConfigurationChangeNotificationCaseMapping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ApiIcuTest::dtor(this as *mut ApiIcuTest); }
}
