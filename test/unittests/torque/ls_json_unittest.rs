// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-json-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrLanguageServerJsonLexerErrorTest, UniquePtrLanguageServerJsonParserErrorTest,
    UniquePtrLanguageServerJsonTestJsonArraysTest, UniquePtrLanguageServerJsonTestJsonObjectsTest,
    UniquePtrLanguageServerJsonTestJsonPrimitivesTest, UniquePtrLanguageServerJsonTestJsonStringsTest, allocator,
    make_unique,
};
use crate::lib::optional::{__optional_destruct_base, __optional_storage_base};
use crate::lib::string::string;
use crate::src::torque::ls::json::{JsonValue, JsonValueEnum};
use crate::src::torque::ls::json_parser::{JsonParserResult, parse_json};
use crate::src::torque::utils::TorqueMessage;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_true, expect_eq,
    expect_eq_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJsonTestJsonPrimitivesTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonTestJsonPrimitivesTest, base: Test);

impl LanguageServerJsonTestJsonPrimitivesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            JsonValue,
            true_result = {
                rt::scoped!(string, t = string::with_value(c"true".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            true_result.tag.p(),
            Ptr::to(&mut JsonValue::BOOL),
            JsonValueEnum,
            JsonValueEnum,
            c"true_result.tag",
            c"JsonValue::BOOL",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            19
        );
        expect_eq!(
            Ptr::to(&mut true_result.to_bool()),
            Ptr::to(&mut true),
            bool,
            bool,
            c"true_result.ToBool()",
            c"true",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            20
        );
        rt::scoped!(
            JsonValue,
            false_result = {
                rt::scoped!(string, t = string::with_value(c"false".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            false_result.tag.p(),
            Ptr::to(&mut JsonValue::BOOL),
            JsonValueEnum,
            JsonValueEnum,
            c"false_result.tag",
            c"JsonValue::BOOL",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            23
        );
        expect_eq!(
            Ptr::to(&mut false_result.to_bool()),
            Ptr::to(&mut false),
            bool,
            bool,
            c"false_result.ToBool()",
            c"false",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            24
        );
        rt::scoped!(
            JsonValue,
            null_result = {
                rt::scoped!(string, t = string::with_value(c"null".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            null_result.tag.p(),
            Ptr::to(&mut JsonValue::IS_NULL),
            JsonValueEnum,
            JsonValueEnum,
            c"null_result.tag",
            c"JsonValue::IS_NULL",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            27
        );
        rt::scoped!(
            JsonValue,
            number = {
                rt::scoped!(string, t = string::with_value(c"42".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            number.tag.p(),
            Ptr::to(&mut JsonValue::NUMBER),
            JsonValueEnum,
            JsonValueEnum,
            c"number.tag",
            c"JsonValue::NUMBER",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            30
        );
        expect_eq_2!(
            Ptr::to(&mut number.to_number()),
            Ptr::to(&mut 42),
            f64,
            i32,
            c"number.ToNumber()",
            c"42",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            31
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0), c"TestJsonPrimitives".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-json-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 17), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonTestJsonPrimitivesTest>(TestFactoryImpl::<LanguageServerJsonTestJsonPrimitivesTest>::new_language_server_json_test_json_primitives_test())).0).release().cast())
    };
}

impl LanguageServerJsonTestJsonPrimitivesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_TEST_JSON_PRIMITIVES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonTestJsonPrimitivesTestVtable {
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
pub struct LanguageServerJsonTestJsonStringsTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonTestJsonStringsTest, base: Test);

impl LanguageServerJsonTestJsonStringsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            JsonValue,
            basic = {
                rt::scoped!(string, t = string::with_value(c"\"basic\"".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            basic.tag.p(),
            Ptr::to(&mut JsonValue::STRING),
            JsonValueEnum,
            JsonValueEnum,
            c"basic.tag",
            c"JsonValue::STRING",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            36
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 6], ()>(c"basic.ToString()".p(), c"\"basic\"".p(), basic.to_string(), Ptr::new(rt::literal(b"basic\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                        37,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(
            JsonValue,
            single_quote = {
                rt::scoped!(string, t = string::with_value(c"\"'\"".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            single_quote.tag.p(),
            Ptr::to(&mut JsonValue::STRING),
            JsonValueEnum,
            JsonValueEnum,
            c"singleQuote.tag",
            c"JsonValue::STRING",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            40
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 2], ()>(c"singleQuote.ToString()".p(), c"\"'\"".p(), single_quote.to_string(), Ptr::new(rt::literal(b"'\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                    41,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_strings_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0), c"TestJsonStrings".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-json-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 34), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonTestJsonStringsTest>(TestFactoryImpl::<LanguageServerJsonTestJsonStringsTest>::new_language_server_json_test_json_strings_test())).0).release().cast())
    };
}

impl LanguageServerJsonTestJsonStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_TEST_JSON_STRINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonTestJsonStringsTestVtable {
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
pub struct LanguageServerJsonTestJsonArraysTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonTestJsonArraysTest, base: Test);

impl LanguageServerJsonTestJsonArraysTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            JsonValue,
            empty_array = {
                rt::scoped!(string, t = string::with_value(c"[]".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            empty_array.tag.p(),
            Ptr::to(&mut JsonValue::ARRAY),
            JsonValueEnum,
            JsonValueEnum,
            c"empty_array.tag",
            c"JsonValue::ARRAY",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            46
        );
        expect_eq!(
            Ptr::to(&mut empty_array.to_array().size()),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"empty_array.ToArray().size()",
            c"(size_t)0",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            47
        );
        rt::scoped!(
            JsonValue,
            number_array = {
                rt::scoped!(string, t = string::with_value(c"[1, 2, 3, 4]".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            number_array.tag.p(),
            Ptr::to(&mut JsonValue::ARRAY),
            JsonValueEnum,
            JsonValueEnum,
            c"number_array.tag",
            c"JsonValue::ARRAY",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            50
        );
        let array = number_array.to_array();
        assert_eq!(
            Ptr::to(&mut array.size()),
            Ptr::to(&mut 4),
            usize,
            usize,
            c"array.size()",
            c"(size_t)4",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            53
        );
        assert_eq!(
            array.index(1).tag.p(),
            Ptr::to(&mut JsonValue::NUMBER),
            JsonValueEnum,
            JsonValueEnum,
            c"array[1].tag",
            c"JsonValue::NUMBER",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            54
        );
        expect_eq!(
            Ptr::to(&mut array.index(1).to_number()),
            Ptr::to(&mut 2),
            f64,
            i32,
            c"array[1].ToNumber()",
            c"2",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            55
        );
        rt::scoped!(
            JsonValue,
            string_array_object = {
                rt::scoped!(string, t = string::with_value(c"[\"a\", \"b\"]".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            string_array_object.tag.p(),
            Ptr::to(&mut JsonValue::ARRAY),
            JsonValueEnum,
            JsonValueEnum,
            c"string_array_object.tag",
            c"JsonValue::ARRAY",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            58
        );
        let string_array = string_array_object.to_array();
        assert_eq!(
            Ptr::to(&mut string_array.size()),
            Ptr::to(&mut 2),
            usize,
            usize,
            c"string_array.size()",
            c"(size_t)2",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            61
        );
        assert_eq!(
            string_array.index(1).tag.p(),
            Ptr::to(&mut JsonValue::STRING),
            JsonValueEnum,
            JsonValueEnum,
            c"string_array[1].tag",
            c"JsonValue::STRING",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            62
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 2], ()>(c"string_array[1].ToString()".p(), c"\"b\"".p(), string_array.index(1).to_string(), Ptr::new(rt::literal(b"b\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                    63,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_arrays_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0), c"TestJsonArrays".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-json-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 44), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonTestJsonArraysTest>(TestFactoryImpl::<LanguageServerJsonTestJsonArraysTest>::new_language_server_json_test_json_arrays_test())).0).release().cast())
    };
}

impl LanguageServerJsonTestJsonArraysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_TEST_JSON_ARRAYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonTestJsonArraysTestVtable {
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
pub struct LanguageServerJsonTestJsonObjectsTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonTestJsonObjectsTest, base: Test);

impl LanguageServerJsonTestJsonObjectsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            JsonValue,
            empty_object = {
                rt::scoped!(string, t = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        assert_eq!(
            empty_object.tag.p(),
            Ptr::to(&mut JsonValue::OBJECT),
            JsonValueEnum,
            JsonValueEnum,
            c"empty_object.tag",
            c"JsonValue::OBJECT",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            68
        );
        expect_eq!(
            Ptr::to(&mut empty_object.to_object().size()),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"empty_object.ToObject().size()",
            c"(size_t)0",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            69
        );
        rt::scoped!(
            JsonValue,
            primitive_fields = {
                rt::scoped!(
                    string,
                    t = string::with_value(c"{ \"flag\": true, \"id\": 5}".p(), rt::zeroed!(allocator<i8>))
                );
                rt::object!(JsonParserResult, t_2 = parse_json(t.p()));
                JsonValue::new_move(t_2.value.p())
            }
        );
        expect_eq!(
            primitive_fields.tag.p(),
            Ptr::to(&mut JsonValue::OBJECT),
            JsonValueEnum,
            JsonValueEnum,
            c"primitive_fields.tag",
            c"JsonValue::OBJECT",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            73
        );
        let flag = primitive_fields.to_object().at_i8::<5>(Ptr::new(rt::literal(b"flag\0")));
        assert_eq!(
            flag.tag.p(),
            Ptr::to(&mut JsonValue::BOOL),
            JsonValueEnum,
            JsonValueEnum,
            c"flag.tag",
            c"JsonValue::BOOL",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            76
        );
        expect_true!(flag.to_bool(), c"../../test/unittests/torque/ls-json-unittest.cc", c"flag.ToBool()", 77);
        let id = primitive_fields.to_object().at_i8::<3>(Ptr::new(rt::literal(b"id\0")));
        assert_eq!(
            id.tag.p(),
            Ptr::to(&mut JsonValue::NUMBER),
            JsonValueEnum,
            JsonValueEnum,
            c"id.tag",
            c"JsonValue::NUMBER",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut id.to_number()),
            Ptr::to(&mut 5),
            f64,
            i32,
            c"id.ToNumber()",
            c"5",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            81
        );
        rt::temp!(t, JsonParserResult);
        let complex_fields: Ptr<JsonValue> = {
            rt::scoped!(
                string,
                t_2 = string::with_value(
                    c"{ \"array\": [], \"object\": { \"name\": \"torque\" } }".p(),
                    rt::zeroed!(allocator<i8>)
                )
            );
            parse_json(t.p(), t_2.p());
            t.live().value.p()
        };
        assert_eq!(
            complex_fields.tag.p(),
            Ptr::to(&mut JsonValue::OBJECT),
            JsonValueEnum,
            JsonValueEnum,
            c"complex_fields.tag",
            c"JsonValue::OBJECT",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            86
        );
        let array = complex_fields.to_object().at_i8::<6>(Ptr::new(rt::literal(b"array\0")));
        assert_eq!(
            array.tag.p(),
            Ptr::to(&mut JsonValue::ARRAY),
            JsonValueEnum,
            JsonValueEnum,
            c"array.tag",
            c"JsonValue::ARRAY",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            89
        );
        expect_eq!(
            Ptr::to(&mut array.to_array().size()),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"array.ToArray().size()",
            c"(size_t)0",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            90
        );
        let object = complex_fields.to_object().at_i8::<7>(Ptr::new(rt::literal(b"object\0")));
        assert_eq!(
            object.tag.p(),
            Ptr::to(&mut JsonValue::OBJECT),
            JsonValueEnum,
            JsonValueEnum,
            c"object.tag",
            c"JsonValue::OBJECT",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            93
        );
        assert_eq!(
            object.to_object().at_i8::<5>(Ptr::new(rt::literal(b"name\0"))).tag.p(),
            Ptr::to(&mut JsonValue::STRING),
            JsonValueEnum,
            JsonValueEnum,
            c"object.ToObject().at(\"name\").tag",
            c"JsonValue::STRING",
            c"../../test/unittests/torque/ls-json-unittest.cc",
            94
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 7], ()>(c"object.ToObject().at(\"name\").ToString()".p(), c"\"torque\"".p(), object.to_object().at_i8::<5>(Ptr::new(rt::literal(b"name\0"))).to_string(), Ptr::new(rt::literal(b"torque\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t_2 = Message::construct());
            rt::object!(
                t_3 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                    95,
                    gtest_ar.failure_message()
                )
            );
            t_3.assign(t_2);
        }
    }
}

pub static LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_test_json_objects_test_test_info() {
    *LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0), c"TestJsonObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-json-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 66), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-json-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonTestJsonObjectsTest>(TestFactoryImpl::<LanguageServerJsonTestJsonObjectsTest>::new_language_server_json_test_json_objects_test())).0).release().cast())
    };
}

impl LanguageServerJsonTestJsonObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_TEST_JSON_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonTestJsonObjectsTestVtable {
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
pub struct LanguageServerJsonParserErrorTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonParserErrorTest, base: Test);

impl LanguageServerJsonParserErrorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            JsonParserResult,
            result = parse_json(Ptr::to(&mut rt::scoped(string::with_value(c"{]".p(), rt::zeroed!(allocator<i8>))).0))
        );
        assert_true!(
            __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::has_value(
                &result.error.base
            ),
            c"../../test/unittests/torque/ls-json-unittest.cc",
            c"result.error.has_value()",
            109
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t = has_substr::<31>(Ptr::new(rt::literal(b"Parser Error: unexpected token\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"result.error->message".p(), result.error.arrow_mut().message.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                    111,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_parser_error_test_test_info() {
    *LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0),
            c"ParserError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    107,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                107,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonParserErrorTest>(
                    TestFactoryImpl::<LanguageServerJsonParserErrorTest>::new_language_server_json_parser_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LanguageServerJsonParserErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_PARSER_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonParserErrorTestVtable {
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
pub struct LanguageServerJsonLexerErrorTest {
    pub base: Test,
}

rt::derives!(LanguageServerJsonLexerErrorTest, base: Test);

impl LanguageServerJsonLexerErrorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            JsonParserResult,
            result = parse_json(Ptr::to(
                &mut rt::scoped(string::with_value(c"{ noquoteskey: null }".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        assert_true!(
            __optional_storage_base::<TorqueMessage, __optional_destruct_base<TorqueMessage>>::has_value(
                &result.error.base
            ),
            c"../../test/unittests/torque/ls-json-unittest.cc",
            c"result.error.has_value()",
            116
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t = has_substr::<27>(Ptr::new(rt::literal(b"Lexer Error: unknown token\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"result.error->message".p(), result.error.arrow_mut().message.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                    117,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_json_lexer_error_test_test_info() {
    *LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerJson".p(), rt::zeroed!(allocator<i8>))).0),
            c"LexerError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    114,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-json-unittest.cc".p(),
                114,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLanguageServerJsonLexerErrorTest>(
                    TestFactoryImpl::<LanguageServerJsonLexerErrorTest>::new_language_server_json_lexer_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LanguageServerJsonLexerErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_JSON_LEXER_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerJsonLexerErrorTestVtable {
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
