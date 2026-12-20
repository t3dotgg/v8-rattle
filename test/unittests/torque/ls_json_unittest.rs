// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-json-unittest.cc

use crate::lib::map::MapJsonValue;
use crate::lib::memory::{
    UniquePtrLanguageServerJsonLexerErrorTest, UniquePtrLanguageServerJsonParserErrorTest,
    UniquePtrLanguageServerJsonTestJsonArraysTest, UniquePtrLanguageServerJsonTestJsonObjectsTest,
    UniquePtrLanguageServerJsonTestJsonPrimitivesTest, UniquePtrLanguageServerJsonTestJsonStringsTest, allocator,
    make_unique,
};
use crate::lib::optional::{OptionalMoveBaseTorqueMessage, OptionalStorageBaseTorqueMessage, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorJsonValue_2;
use crate::src::torque::ls::json::{JsonValue, JsonValueEnum};
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::utils::TorqueMessage;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonPrimitivesTest {
    pub base: Test,
}

impl LanguageServerJsonTestJsonPrimitivesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(true_result, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"true".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(true_result, &raw mut (*t_2.live()).value);
        }
        let _true_result = rt::guard(true_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"true_result.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*true_result).tag,
                &JsonValue::BOOL,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"true_result.ToBool()".as_ptr(),
                c"true".as_ptr(),
                &JsonValue::to_bool(true_result),
                &true,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(false_result, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(false_result, &raw mut (*t_2.live()).value);
        }
        let _false_result = rt::guard(false_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"false_result.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*false_result).tag,
                &JsonValue::BOOL,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"false_result.ToBool()".as_ptr(),
                c"false".as_ptr(),
                &JsonValue::to_bool(false_result),
                &false,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(null_result, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"null".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(null_result, &raw mut (*t_2.live()).value);
        }
        let _null_result = rt::guard(null_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"null_result.tag".as_ptr(),
                c"JsonValue::IS_NULL".as_ptr(),
                &raw const (*null_result).tag,
                &JsonValue::IS_NULL,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::local!(number, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"42".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(number, &raw mut (*t_2.live()).value);
        }
        let _number = rt::guard(number);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"number.tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*number).tag,
                &JsonValue::NUMBER,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"number.ToNumber()".as_ptr(),
                c"42".as_ptr(),
                &JsonValue::to_number(number),
                &42,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        31,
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
        rt::temp!(t_4, UniquePtrLanguageServerJsonTestJsonPrimitivesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJsonPrimitives".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrLanguageServerJsonTestJsonPrimitivesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonTestJsonPrimitivesTest>>(TestFactoryImplVtable::<LanguageServerJsonTestJsonPrimitivesTest>::new_language_server_json_test_json_primitives_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonTestJsonPrimitivesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LANGUAGE_SERVER_JSON_TEST_JSON_PRIMITIVES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonPrimitivesTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest),
    pub delete: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest),
    pub setup: unsafe fn(*mut LanguageServerJsonTestJsonPrimitivesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_PRIMITIVES_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonTestJsonPrimitivesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonTestJsonPrimitivesTestVtable {
        destroy: LanguageServerJsonTestJsonPrimitivesTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonTestJsonPrimitivesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonTestJsonPrimitivesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonStringsTest {
    pub base: Test,
}

impl LanguageServerJsonTestJsonStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(basic, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"\"basic\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(basic, &raw mut (*t_2.live()).value);
        }
        let _basic = rt::guard(basic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"basic.tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*basic).tag,
                &JsonValue::STRING,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 6]>(
                &raw mut gtest_ar,
                c"basic.ToString()".as_ptr(),
                c"\"basic\"".as_ptr(),
                JsonValue::to_string(basic),
                rt::literal(b"basic\0"),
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(single_quote, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"\"'\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(single_quote, &raw mut (*t_2.live()).value);
        }
        let _single_quote = rt::guard(single_quote);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"singleQuote.tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*single_quote).tag,
                &JsonValue::STRING,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 2]>(
                &raw mut gtest_ar,
                c"singleQuote.ToString()".as_ptr(),
                c"\"'\"".as_ptr(),
                JsonValue::to_string(single_quote),
                rt::literal(b"'\0"),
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_strings_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerJsonTestJsonStringsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJsonStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrLanguageServerJsonTestJsonStringsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonTestJsonStringsTest>>(TestFactoryImplVtable::<LanguageServerJsonTestJsonStringsTest>::new_language_server_json_test_json_strings_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonTestJsonStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonStringsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest),
    pub delete: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest),
    pub setup: unsafe fn(*mut LanguageServerJsonTestJsonStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonTestJsonStringsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonTestJsonStringsTestVtable {
        destroy: LanguageServerJsonTestJsonStringsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonTestJsonStringsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonTestJsonStringsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonArraysTest {
    pub base: Test,
}

impl LanguageServerJsonTestJsonArraysTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(empty_array, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"[]".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(empty_array, &raw mut (*t_2.live()).value);
        }
        let _empty_array = rt::guard(empty_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"empty_array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*empty_array).tag,
                &JsonValue::ARRAY,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"empty_array.ToArray().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &VectorJsonValue_2::size(JsonValue::to_array(empty_array)),
                &0,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(number_array, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"[1, 2, 3, 4]".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(number_array, &raw mut (*t_2.live()).value);
        }
        let _number_array = rt::guard(number_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"number_array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*number_array).tag,
                &JsonValue::ARRAY,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let array = JsonValue::to_array(number_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"array.size()".as_ptr(),
                c"(size_t)4".as_ptr(),
                &VectorJsonValue_2::size(array),
                &4,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"array[1].tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*VectorJsonValue_2::index_const(array, 1)).tag,
                &JsonValue::NUMBER,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"array[1].ToNumber()".as_ptr(),
                c"2".as_ptr(),
                &JsonValue::to_number(VectorJsonValue_2::index_const(array, 1)),
                &2,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(string_array_object, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"[\"a\", \"b\"]".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(string_array_object, &raw mut (*t_2.live()).value);
        }
        let _string_array_object = rt::guard(string_array_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"string_array_object.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*string_array_object).tag,
                &JsonValue::ARRAY,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let string_array = JsonValue::to_array(string_array_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"string_array.size()".as_ptr(),
                c"(size_t)2".as_ptr(),
                &VectorJsonValue_2::size(string_array),
                &2,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"string_array[1].tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*VectorJsonValue_2::index_const(string_array, 1)).tag,
                &JsonValue::STRING,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 2]>(
                &raw mut gtest_ar,
                c"string_array[1].ToString()".as_ptr(),
                c"\"b\"".as_ptr(),
                JsonValue::to_string(VectorJsonValue_2::index_const(string_array, 1)),
                rt::literal(b"b\0"),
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_arrays_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerJsonTestJsonArraysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJsonArrays".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrLanguageServerJsonTestJsonArraysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonTestJsonArraysTest>>(TestFactoryImplVtable::<LanguageServerJsonTestJsonArraysTest>::new_language_server_json_test_json_arrays_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonTestJsonArraysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonArraysTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest),
    pub delete: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest),
    pub setup: unsafe fn(*mut LanguageServerJsonTestJsonArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonTestJsonArraysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonTestJsonArraysTestVtable {
        destroy: LanguageServerJsonTestJsonArraysTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonTestJsonArraysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonTestJsonArraysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonObjectsTest {
    pub base: Test,
}

impl LanguageServerJsonTestJsonObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(empty_object, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            JsonValue::construct_move(empty_object, &raw mut (*t_2.live()).value);
        }
        let _empty_object = rt::guard(empty_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"empty_object.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*empty_object).tag,
                &JsonValue::OBJECT,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"empty_object.ToObject().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &MapJsonValue::size(JsonValue::to_object(empty_object)),
                &0,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(primitive_fields, JsonValue);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, JsonParserResult);
            parse_json(t_2.p(), {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"{ \"flag\": true, \"id\": 5}".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
            JsonValue::construct_move(primitive_fields, &raw mut (*t_2.live()).value);
        }
        let _primitive_fields = rt::guard(primitive_fields);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"primitive_fields.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*primitive_fields).tag,
                &JsonValue::OBJECT,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let flag = MapJsonValue::at_i8::<5>(JsonValue::to_object(primitive_fields), rt::literal(b"flag\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"flag.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*flag).tag,
                &JsonValue::BOOL,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JsonValue::to_bool(flag)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flag.ToBool()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let id = MapJsonValue::at_i8::<3>(JsonValue::to_object(primitive_fields), rt::literal(b"id\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"id.tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*id).tag,
                &JsonValue::NUMBER,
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, i32>(
                &raw mut gtest_ar,
                c"id.ToNumber()".as_ptr(),
                c"5".as_ptr(),
                &JsonValue::to_number(id),
                &5,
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::temp!(t, JsonParserResult);
        let complex_fields: *const JsonValue = {
            rt::temp!(t_2, basic_string<i8>);
            parse_json(t.p(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"{ \"array\": [], \"object\": { \"name\": \"torque\" } }".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            });
            &raw const (*t.live()).value
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"complex_fields.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*complex_fields).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let array = MapJsonValue::at_i8::<6>(JsonValue::to_object(complex_fields), rt::literal(b"array\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*array).tag,
                &JsonValue::ARRAY,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"array.ToArray().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &VectorJsonValue_2::size(JsonValue::to_array(array)),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let object = MapJsonValue::at_i8::<7>(JsonValue::to_object(complex_fields), rt::literal(b"object\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"object.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*object).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<JsonValueEnum, JsonValueEnum>(
                &raw mut gtest_ar,
                c"object.ToObject().at(\"name\").tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*MapJsonValue::at_i8::<5>(JsonValue::to_object(object), rt::literal(b"name\0"))).tag,
                &JsonValue::STRING,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 7]>(
                &raw mut gtest_ar,
                c"object.ToObject().at(\"name\").ToString()".as_ptr(),
                c"\"torque\"".as_ptr(),
                JsonValue::to_string(MapJsonValue::at_i8::<5>(JsonValue::to_object(object), rt::literal(b"name\0"))),
                rt::literal(b"torque\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_objects_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerJsonTestJsonObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJsonObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrLanguageServerJsonTestJsonObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonTestJsonObjectsTest>>(TestFactoryImplVtable::<LanguageServerJsonTestJsonObjectsTest>::new_language_server_json_test_json_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonTestJsonObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonObjectsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest),
    pub delete: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest),
    pub setup: unsafe fn(*mut LanguageServerJsonTestJsonObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonTestJsonObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonTestJsonObjectsTestVtable {
        destroy: LanguageServerJsonTestJsonObjectsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonTestJsonObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonTestJsonObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonParserErrorTest {
    pub base: Test,
}

impl LanguageServerJsonParserErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(result, JsonParserResult);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"{]".as_ptr(), rt::zeroed!(allocator<i8>));
            parse_json(result, t.live());
        }
        let _result = rt::guard(result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseTorqueMessage::has_value_2(
                        &raw const (*result).error.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.error.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<31>(t.p(), rt::literal(b"Parser Error: unexpected token\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.error->message".as_ptr(),
                    &raw const (*optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::arrow_mut(
                        &raw mut (*result).error,
                    ))
                    .message,
                );
            }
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_parser_error_test_test_info() {
    *LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerJsonParserErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParserError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrLanguageServerJsonParserErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonParserErrorTest>>(TestFactoryImplVtable::<LanguageServerJsonParserErrorTest>::new_language_server_json_parser_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonParserErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonParserErrorTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonParserErrorTest),
    pub delete: unsafe fn(*mut LanguageServerJsonParserErrorTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonParserErrorTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonParserErrorTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonParserErrorTest),
    pub setup: unsafe fn(*mut LanguageServerJsonParserErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonParserErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonParserErrorTestVtable {
        destroy: LanguageServerJsonParserErrorTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonParserErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonParserErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonLexerErrorTest {
    pub base: Test,
}

impl LanguageServerJsonLexerErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(result, JsonParserResult);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"{ noquoteskey: null }".as_ptr(), rt::zeroed!(allocator<i8>));
            parse_json(result, t.live());
        }
        let _result = rt::guard(result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OptionalStorageBaseTorqueMessage::has_value_2(
                        &raw const (*result).error.base.base.base.base.base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.error.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<27>(t.p(), rt::literal(b"Lexer Error: unknown token\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.error->message".as_ptr(),
                    &raw const (*optional_2::<TorqueMessage, OptionalMoveBaseTorqueMessage>::arrow_mut(
                        &raw mut (*result).error,
                    ))
                    .message,
                );
            }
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
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_lexer_error_test_test_info() {
    *LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLanguageServerJsonLexerErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LexerError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrLanguageServerJsonLexerErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LanguageServerJsonLexerErrorTest>>(TestFactoryImplVtable::<LanguageServerJsonLexerErrorTest>::new_language_server_json_lexer_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJsonLexerErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonLexerErrorTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerJsonLexerErrorTest),
    pub delete: unsafe fn(*mut LanguageServerJsonLexerErrorTest),
    pub set_up: unsafe fn(*mut LanguageServerJsonLexerErrorTest),
    pub tear_down: unsafe fn(*mut LanguageServerJsonLexerErrorTest),
    pub test_body: unsafe fn(*mut LanguageServerJsonLexerErrorTest),
    pub setup: unsafe fn(*mut LanguageServerJsonLexerErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJsonLexerErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJsonLexerErrorTestVtable {
        destroy: LanguageServerJsonLexerErrorTest::destroy,
        delete: |p0| unsafe {
            LanguageServerJsonLexerErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerJsonLexerErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
