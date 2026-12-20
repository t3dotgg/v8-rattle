// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_test.cc

use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrJsonEncoderEscapesFFFFTest, UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest,
    UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest, UniquePtrJsonEncoderIncompleteUtf8SequenceTest,
    UniquePtrJsonEncoderNotAContinuationByteTest, UniquePtrJsonEncoderOverlongEncodingsTest,
    UniquePtrJsonEncoderPasses0x7FString16Test, UniquePtrJsonEncoderPasses0x7FString8Test,
    UniquePtrJsonParserTestColonExpectedErrorTest, UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest,
    UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest, UniquePtrJsonParserTestDoublesTest,
    UniquePtrJsonParserTestInvalidNumberErrorTest, UniquePtrJsonParserTestInvalidStringErrorTest,
    UniquePtrJsonParserTestInvalidTokenErrorTest, UniquePtrJsonParserTestNestedDictionaryTest,
    UniquePtrJsonParserTestNoInputErrorTest, UniquePtrJsonParserTestSimpleDictionaryTest,
    UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest,
    UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest,
    UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest,
    UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest,
    UniquePtrJsonParserTestStringLiteralExpectedErrorTest, UniquePtrJsonParserTestUnexpectedArrayEndErrorTest,
    UniquePtrJsonParserTestUnexpectedMapEndErrorTest, UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest,
    UniquePtrJsonParserTestUnicodeParseUtf16Test, UniquePtrJsonParserTestUnicodeParseUtf8Test,
    UniquePtrJsonParserTestUnicodeTest, UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest,
    UniquePtrJsonParserTestUsAsciiDelCornerCaseTest, UniquePtrJsonParserTestValueExpectedErrorTest,
    UniquePtrJsonParserTestWhitespaceTest, UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest,
    UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest, UniquePtrJsonStdStringWriterTestHandlesErrorsTest,
    UniquePtrJsonStdStringWriterTestHelloWorldTest,
    UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest,
    UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorU16Vector, vector};
use crate::src::base::logging::check;
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_json_parser_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesI8CharTraits;
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_cbor_to_json_string, convert_json_to_cbor, convert_json_to_cbor_u16,
    new_json_encoder_string, parse_json, parse_json_u16,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::{utf16_to_utf8, utf8_to_utf16};

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

pub unsafe fn write_utf8_as_utf16(writer: *mut ParserHandler, utf8: *const string) {
    {
        rt::temp!(t, vector<u16, allocator<u16>>);
        utf8_to_utf16(t.p(), span_from_string(utf8));
        ParserHandler::handle_string16(writer, span_from_vector::<u16>(t.live()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderOverlongEncodingsTest {
    pub base: Test,
}

impl JsonEncoderOverlongEncodingsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        // We encode 0x7f, which is the DEL ascii character, as a 4 byte UTF8
        // sequence. This is called an overlong encoding, because only 1 byte
        // is needed to represent 0x7f as UTF8.
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(&[/* Starts 4 byte utf8 sequence */ 0xf0, /* continuation byte */ 0x80, /* continuation byte w/ payload bit 7 set to 1. */ 0x81, /* continuation byte w/ payload bits 0-6 set to 11111. */ 0xbf])));
        ParserHandler::handle_string8(writer.arrow(), span_from_vector::<u8>(&raw const chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 3], string>(
                &raw mut gtest_ar,
                c"\"\\\"\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"\"\0"),
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        49,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"OverlongEncodings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                34,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            UniquePtrJsonEncoderOverlongEncodingsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonEncoderOverlongEncodingsTest>,
                    UniquePtrJsonEncoderOverlongEncodingsTest,
                >(
                    TestFactoryImpl::<JsonEncoderOverlongEncodingsTest>::new_json_encoder_overlong_encodings_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderOverlongEncodingsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_OVERLONG_ENCODINGS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderOverlongEncodingsTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderOverlongEncodingsTest),
    pub delete: unsafe fn(*mut JsonEncoderOverlongEncodingsTest),
    pub set_up: unsafe fn(*mut JsonEncoderOverlongEncodingsTest),
    pub tear_down: unsafe fn(*mut JsonEncoderOverlongEncodingsTest),
    pub test_body: unsafe fn(*mut JsonEncoderOverlongEncodingsTest),
    pub setup: unsafe fn(*mut JsonEncoderOverlongEncodingsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_OVERLONG_ENCODINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderOverlongEncodingsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderOverlongEncodingsTestVtable {
        destroy: JsonEncoderOverlongEncodingsTest::destroy,
        delete: |p0| unsafe {
            JsonEncoderOverlongEncodingsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderOverlongEncodingsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderNotAContinuationByteTest {
    pub base: Test,
}

impl JsonEncoderNotAContinuationByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        // |world| encodes the globe as a 4 byte UTF8 sequence. So, naturally, it'll
        // have a start byte, followed by three continuation bytes.
        rt::scoped!(string, world = string::with_s(c"🌎".as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"world.size()".as_ptr(),
                &4,
                &string::size(&raw const world),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"world[1] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*string::index_mut(&raw mut world, 1) as i32 & 0xc0),
                &0x80,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"world[2] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*string::index_mut(&raw mut world, 2) as i32 & 0xc0),
                &0x80,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"world[3] & 0xc0".as_ptr(),
                c"0x80".as_ptr(),
                &(*string::index_mut(&raw mut world, 3) as i32 & 0xc0),
                &0x80,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Now create a corrupted UTF8 string, starting with the first two bytes from
        // |world|, followed by an ASCII message. Upon encountering '!', our decoder
        // will realize that it's not a continuation byte; it'll skip to the end of
        // this UTF8 sequence and continue with the next character. In this case, the
        // 'H', of "Hello".
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::new());
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, *string::index_mut(&raw mut world, 0) as u8);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, *string::index_mut(&raw mut world, 1) as u8);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'!');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'?');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'H');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'e');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'l');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'l');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut chars, b'o');
        ParserHandler::handle_string8(writer.arrow(), span_from_vector::<u8>(&raw const chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 8], string>(
                &raw mut gtest_ar,
                c"\"\\\"Hello\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"Hello\"\0"),
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_not_a_continuation_byte_test_test_info() {
    *JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NotAContinuationByte".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 52)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 52), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 52), UniquePtrJsonEncoderNotAContinuationByteTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonEncoderNotAContinuationByteTest>, UniquePtrJsonEncoderNotAContinuationByteTest>(TestFactoryImpl::<JsonEncoderNotAContinuationByteTest>::new_json_encoder_not_a_continuation_byte_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonEncoderNotAContinuationByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderNotAContinuationByteTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderNotAContinuationByteTest),
    pub delete: unsafe fn(*mut JsonEncoderNotAContinuationByteTest),
    pub set_up: unsafe fn(*mut JsonEncoderNotAContinuationByteTest),
    pub tear_down: unsafe fn(*mut JsonEncoderNotAContinuationByteTest),
    pub test_body: unsafe fn(*mut JsonEncoderNotAContinuationByteTest),
    pub setup: unsafe fn(*mut JsonEncoderNotAContinuationByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderNotAContinuationByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderNotAContinuationByteTestVtable {
        destroy: JsonEncoderNotAContinuationByteTest::destroy,
        delete: |p0| unsafe {
            JsonEncoderNotAContinuationByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderNotAContinuationByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesLoneHighSurrogatesTest {
    pub base: Test,
}

impl JsonEncoderEscapesLoneHighSurrogatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tests that the JSON encoder escapes lone high surrogates, i.e.
        // invalid code points in the range from 0xD800 to 0xDBFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[b'a' as u16, 0xd800, b'b' as u16, 0xdada, b'c' as u16, 0xdbff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_string16(writer.arrow(), span::<u16, *const u16>::from_r_vector(&raw mut chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 25], string>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\ud800b\\\\udadac\\\\udbffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\\ud800b\\udadac\\udbffd\"\0"),
                &raw const out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_lone_high_surrogates_test_test_info() {
    *JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EscapesLoneHighSurrogates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 84)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 84), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 84), UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonEncoderEscapesLoneHighSurrogatesTest>, UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest>(TestFactoryImpl::<JsonEncoderEscapesLoneHighSurrogatesTest>::new_json_encoder_escapes_lone_high_surrogates_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonEncoderEscapesLoneHighSurrogatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesLoneHighSurrogatesTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest),
    pub delete: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest),
    pub set_up: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest),
    pub tear_down: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest),
    pub test_body: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest),
    pub setup: unsafe fn(*mut JsonEncoderEscapesLoneHighSurrogatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderEscapesLoneHighSurrogatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderEscapesLoneHighSurrogatesTestVtable {
        destroy: JsonEncoderEscapesLoneHighSurrogatesTest::destroy,
        delete: |p0| unsafe {
            JsonEncoderEscapesLoneHighSurrogatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderEscapesLoneHighSurrogatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesLoneLowSurrogatesTest {
    pub base: Test,
}

impl JsonEncoderEscapesLoneLowSurrogatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tests that the JSON encoder escapes lone low surrogates, i.e.
        // invalid code points in the range from 0xDC00 to 0xDFFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[b'a' as u16, 0xdc00, b'b' as u16, 0xdede, b'c' as u16, 0xdfff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_string16(writer.arrow(), span::<u16, *const u16>::from_r_vector(&raw mut chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 25], string>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\udc00b\\\\udedec\\\\udfffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\\udc00b\\udedec\\udfffd\"\0"),
                &raw const out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_lone_low_surrogates_test_test_info() {
    *JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EscapesLoneLowSurrogates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 97), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 97), UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonEncoderEscapesLoneLowSurrogatesTest>, UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest>(TestFactoryImpl::<JsonEncoderEscapesLoneLowSurrogatesTest>::new_json_encoder_escapes_lone_low_surrogates_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonEncoderEscapesLoneLowSurrogatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesLoneLowSurrogatesTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest),
    pub delete: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest),
    pub set_up: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest),
    pub tear_down: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest),
    pub test_body: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest),
    pub setup: unsafe fn(*mut JsonEncoderEscapesLoneLowSurrogatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderEscapesLoneLowSurrogatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderEscapesLoneLowSurrogatesTestVtable {
        destroy: JsonEncoderEscapesLoneLowSurrogatesTest::destroy,
        delete: |p0| unsafe {
            JsonEncoderEscapesLoneLowSurrogatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderEscapesLoneLowSurrogatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesFFFFTest {
    pub base: Test,
}

impl JsonEncoderEscapesFFFFTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tests that the JSON encoder will escape the UTF16 input 0xffff as
        // \uffff; useful to check this since it's an edge case.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[b'a' as u16, b'b' as u16, b'c' as u16, 0xffff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_string16(writer.arrow(), span::<u16, *const u16>::from_r_vector(&raw mut chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], string>(
                &raw mut gtest_ar,
                c"\"\\\"abc\\\\uffffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"abc\\uffffd\"\0"),
                &raw const out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static JSON_ENCODER_ESCAPES_FFFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_ffff_test_test_info() {
    *JSON_ENCODER_ESCAPES_FFFF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EscapesFFFF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                110,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            UniquePtrJsonEncoderEscapesFFFFTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonEncoderEscapesFFFFTest>,
                    UniquePtrJsonEncoderEscapesFFFFTest,
                >(
                    TestFactoryImpl::<JsonEncoderEscapesFFFFTest>::new_json_encoder_escapes_ffff_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderEscapesFFFFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_ESCAPES_FFFF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderEscapesFFFFTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderEscapesFFFFTest),
    pub delete: unsafe fn(*mut JsonEncoderEscapesFFFFTest),
    pub set_up: unsafe fn(*mut JsonEncoderEscapesFFFFTest),
    pub tear_down: unsafe fn(*mut JsonEncoderEscapesFFFFTest),
    pub test_body: unsafe fn(*mut JsonEncoderEscapesFFFFTest),
    pub setup: unsafe fn(*mut JsonEncoderEscapesFFFFTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_ESCAPES_FFFF_TEST_VTABLE: rt::Const<(rt::VTable<JsonEncoderEscapesFFFFTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonEncoderEscapesFFFFTestVtable {
            destroy: JsonEncoderEscapesFFFFTest::destroy,
            delete: |p0| unsafe {
                JsonEncoderEscapesFFFFTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JsonEncoderEscapesFFFFTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderPasses0x7FString8Test {
    pub base: Test,
}

impl JsonEncoderPasses0x7FString8Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(&[b'a', 0x7f, b'b'])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_string8(writer.arrow(), span::<u8, *const u8>::from_r_vector(&raw mut chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 6], string>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\x7fb\"\0"),
                &raw const out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static JSON_ENCODER_PASSES0X7_F_STRING8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_passes0x7_f_string8_test_test_info() {
    *JSON_ENCODER_PASSES0X7_F_STRING8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Passes0x7FString8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                121,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            UniquePtrJsonEncoderPasses0x7FString8Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonEncoderPasses0x7FString8Test>,
                    UniquePtrJsonEncoderPasses0x7FString8Test,
                >(
                    TestFactoryImpl::<JsonEncoderPasses0x7FString8Test>::new_json_encoder_passes0x7_f_string8_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderPasses0x7FString8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_PASSES0X7_F_STRING8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderPasses0x7FString8TestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderPasses0x7FString8Test),
    pub delete: unsafe fn(*mut JsonEncoderPasses0x7FString8Test),
    pub set_up: unsafe fn(*mut JsonEncoderPasses0x7FString8Test),
    pub tear_down: unsafe fn(*mut JsonEncoderPasses0x7FString8Test),
    pub test_body: unsafe fn(*mut JsonEncoderPasses0x7FString8Test),
    pub setup: unsafe fn(*mut JsonEncoderPasses0x7FString8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_PASSES0X7_F_STRING8_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderPasses0x7FString8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderPasses0x7FString8TestVtable {
        destroy: JsonEncoderPasses0x7FString8Test::destroy,
        delete: |p0| unsafe {
            JsonEncoderPasses0x7FString8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderPasses0x7FString8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderPasses0x7FString16Test {
    pub base: Test,
}

impl JsonEncoderPasses0x7FString16Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u16, allocator<u16>>, chars16 = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[b'a' as u16, 0x7f, b'b' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_string16(writer.arrow(), span::<u16, *const u16>::from_r_vector(&raw mut chars16));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 6], string>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\x7fb\"\0"),
                &raw const out,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static JSON_ENCODER_PASSES0X7_F_STRING16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_passes0x7_f_string16_test_test_info() {
    *JSON_ENCODER_PASSES0X7_F_STRING16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Passes0x7FString16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                133,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            UniquePtrJsonEncoderPasses0x7FString16Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonEncoderPasses0x7FString16Test>,
                    UniquePtrJsonEncoderPasses0x7FString16Test,
                >(
                    TestFactoryImpl::<JsonEncoderPasses0x7FString16Test>::new_json_encoder_passes0x7_f_string16_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderPasses0x7FString16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_PASSES0X7_F_STRING16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderPasses0x7FString16TestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderPasses0x7FString16Test),
    pub delete: unsafe fn(*mut JsonEncoderPasses0x7FString16Test),
    pub set_up: unsafe fn(*mut JsonEncoderPasses0x7FString16Test),
    pub tear_down: unsafe fn(*mut JsonEncoderPasses0x7FString16Test),
    pub test_body: unsafe fn(*mut JsonEncoderPasses0x7FString16Test),
    pub setup: unsafe fn(*mut JsonEncoderPasses0x7FString16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_PASSES0X7_F_STRING16_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderPasses0x7FString16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderPasses0x7FString16TestVtable {
        destroy: JsonEncoderPasses0x7FString16Test::destroy,
        delete: |p0| unsafe {
            JsonEncoderPasses0x7FString16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderPasses0x7FString16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderIncompleteUtf8SequenceTest {
    pub base: Test,
}

impl JsonEncoderIncompleteUtf8SequenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_array_begin(writer.arrow()); // This emits [, which starts an array.
        {
            // 🌎 takes four bytes to encode in UTF-8. We test with the first three;
            // This means we're trying to emit a string that consists solely of an
            // incomplete UTF-8 sequence. So the string in the JSON output is empty.
            rt::scoped!(string, world_utf8 = string::with_s(c"🌎".as_ptr(), rt::zeroed!(allocator<i8>)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"world_utf8.size()".as_ptr(),
                    &4,
                    &string::size(&raw const world_utf8),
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            156,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::with_first_first_i8(string::begin_mut(&raw mut world_utf8), string::begin_mut(&raw mut world_utf8).add(3)));
            ParserHandler::handle_string8(writer.arrow(), span_from_vector::<u8>(&raw const chars));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 4], string>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"[\"\"\0"),
                    &raw const out,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            // This time, the incomplete sequence is at the end of the string.
            rt::scoped!(string, msg = string::with_s(c"Hello, \xf0\x9f\x8c".as_ptr(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::with_first_first_i8(string::begin_mut(&raw mut msg), string::end_mut(&raw mut msg)));
            ParserHandler::handle_string8(writer.arrow(), span_from_vector::<u8>(&raw const chars));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 14], string>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\",\\\"Hello, \\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"[\"\",\"Hello, \"\0"),
                    &raw const out,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            166,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_incomplete_utf8_sequence_test_test_info() {
    *JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IncompleteUtf8Sequence".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 145)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 145), UniquePtrJsonEncoderIncompleteUtf8SequenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonEncoderIncompleteUtf8SequenceTest>, UniquePtrJsonEncoderIncompleteUtf8SequenceTest>(TestFactoryImpl::<JsonEncoderIncompleteUtf8SequenceTest>::new_json_encoder_incomplete_utf8_sequence_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonEncoderIncompleteUtf8SequenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderIncompleteUtf8SequenceTestVtable {
    pub destroy: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest),
    pub delete: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest),
    pub set_up: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest),
    pub tear_down: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest),
    pub test_body: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest),
    pub setup: unsafe fn(*mut JsonEncoderIncompleteUtf8SequenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonEncoderIncompleteUtf8SequenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonEncoderIncompleteUtf8SequenceTestVtable {
        destroy: JsonEncoderIncompleteUtf8SequenceTest::destroy,
        delete: |p0| unsafe {
            JsonEncoderIncompleteUtf8SequenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonEncoderIncompleteUtf8SequenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestHelloWorldTest {
    pub base: Test,
}

impl JsonStdStringWriterTestHelloWorldTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_map_begin(writer.arrow());
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"msg1".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        write_utf8_as_utf16(
            writer.get(),
            &rt::scoped(string::with_s(c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        rt::scoped!(string, key = string::with_s(c"msg1-as-utf8".as_ptr(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, value = string::with_s(c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>)));
        ParserHandler::handle_string8(writer.arrow(), span_from_string(&raw const key));
        ParserHandler::handle_string8(writer.arrow(), span_from_string(&raw const value));
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"msg2".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        write_utf8_as_utf16(
            writer.get(),
            &rt::scoped(string::with_s(c"\\\x08\r\n\t\x0c\"".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        write_utf8_as_utf16(
            writer.get(),
            &rt::scoped(string::with_s(c"nested".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        ParserHandler::handle_map_begin(writer.arrow());
        write_utf8_as_utf16(
            writer.get(),
            &rt::scoped(string::with_s(c"double".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        ParserHandler::handle_double(writer.arrow(), 3.1415);
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"int".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        ParserHandler::handle_int32(writer.arrow(), -42);
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"bool".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        ParserHandler::handle_bool(writer.arrow(), false);
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"null".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        ParserHandler::handle_null(writer.arrow());
        ParserHandler::handle_map_end(writer.arrow());
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"array".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        ParserHandler::handle_array_begin(writer.arrow());
        ParserHandler::handle_int32(writer.arrow(), 1);
        ParserHandler::handle_int32(writer.arrow(), 2);
        ParserHandler::handle_int32(writer.arrow(), 3);
        ParserHandler::handle_array_end(writer.arrow());
        ParserHandler::handle_map_end(writer.arrow());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        201,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 172], string>(&raw mut gtest_ar, c"\"{\\\"msg1\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg1-as-utf8\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg2\\\":\\\"\\\\\\\\\\\\b\\\\r\\\\n\\\\t\\\\f\\\\\\\"\\\",\" \"\\\"nested\\\":{\\\"double\\\":3.1415,\\\"int\\\":-42,\" \"\\\"bool\\\":false,\\\"null\\\":null},\\\"array\\\":[1,2,3]}\"".as_ptr(), c"out".as_ptr(), rt::literal(b"{\"msg1\":\"Hello, \\ud83c\\udf0e.\",\"msg1-as-utf8\":\"Hello, \\ud83c\\udf0e.\",\"msg2\":\"\\\\\\b\\r\\n\\t\\f\\\"\",\"nested\":{\"double\":3.1415,\"int\":-42,\"bool\":false,\"null\":null},\"array\":[1,2,3]}\0"), &raw const out);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_hello_world_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HelloWorld".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 170)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 170), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 170), UniquePtrJsonStdStringWriterTestHelloWorldTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonStdStringWriterTestHelloWorldTest>, UniquePtrJsonStdStringWriterTestHelloWorldTest>(TestFactoryImpl::<JsonStdStringWriterTestHelloWorldTest>::new_json_std_string_writer_test_hello_world_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonStdStringWriterTestHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestHelloWorldTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest),
    pub setup: unsafe fn(*mut JsonStdStringWriterTestHelloWorldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestHelloWorldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestHelloWorldTestVtable {
        destroy: JsonStdStringWriterTestHelloWorldTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestHelloWorldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestHelloWorldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    pub base: Test,
}

impl JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that Number.MIN_SAFE_INTEGER / Number.MAX_SAFE_INTEGER from Javascript
        // are rendered as integers (no decimal point / rounding), even when we
        // encode them from double. Javascript's Number is an IEE754 double, so
        // it has 53 bits to represent integers.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_map_begin(writer.arrow());
        ParserHandler::handle_string8(writer.arrow(), span_from(c"Number.MIN_SAFE_INTEGER".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"-0x1fffffffffffff".as_ptr(),
                c"-9007199254740991".as_ptr(),
                -0x1fffffffffffff,
                -9007199254740991,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ParserHandler::handle_double(writer.arrow(), -9007199254740991.0); // Note handle_double here.
        ParserHandler::handle_string8(writer.arrow(), span_from(c"Number.MAX_SAFE_INTEGER".as_ptr()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"0x1fffffffffffff".as_ptr(),
                c"9007199254740991".as_ptr(),
                0x1fffffffffffff,
                9007199254740991,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ParserHandler::handle_double(writer.arrow(), 9007199254740991.0); // Note handle_double here.
        ParserHandler::handle_map_end(writer.arrow());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        230,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 89], string>(&raw mut gtest_ar, c"\"{\\\"Number.MIN_SAFE_INTEGER\\\":-9007199254740991,\" \"\\\"Number.MAX_SAFE_INTEGER\\\":9007199254740991}\"".as_ptr(), c"out".as_ptr(), rt::literal(b"{\"Number.MIN_SAFE_INTEGER\":-9007199254740991,\"Number.MAX_SAFE_INTEGER\":9007199254740991}\0"), &raw const out);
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_scalars_are_rendered_as_int_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ScalarsAreRenderedAsInt".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 211)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 211), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 211), UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonStdStringWriterTestScalarsAreRenderedAsIntTest>, UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest>(TestFactoryImpl::<JsonStdStringWriterTestScalarsAreRenderedAsIntTest>::new_json_std_string_writer_test_scalars_are_rendered_as_int_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestScalarsAreRenderedAsIntTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest),
    pub setup: unsafe fn(*mut JsonStdStringWriterTestScalarsAreRenderedAsIntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestScalarsAreRenderedAsIntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestScalarsAreRenderedAsIntTestVtable {
        destroy: JsonStdStringWriterTestScalarsAreRenderedAsIntTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestScalarsAreRenderedAsIntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestScalarsAreRenderedAsIntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    pub base: Test,
}

impl JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    pub unsafe fn test_body(this: *mut Self) {
        // JSON can't represent +Infinity, -Infinity, or NaN.
        // So in practice it's mapped to null.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_map_begin(writer.arrow());
        ParserHandler::handle_string8(writer.arrow(), span_from(c"Infinity".as_ptr()));
        ParserHandler::handle_double(writer.arrow(), f64::INFINITY);
        ParserHandler::handle_string8(writer.arrow(), span_from(c"-Infinity".as_ptr()));
        ParserHandler::handle_double(writer.arrow(), -f64::INFINITY);
        ParserHandler::handle_string8(writer.arrow(), span_from(c"NaN".as_ptr()));
        ParserHandler::handle_double(writer.arrow(), f64::NAN);
        ParserHandler::handle_map_end(writer.arrow());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        251,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 46], string>(
                &raw mut gtest_ar,
                c"\"{\\\"Infinity\\\":null,\\\"-Infinity\\\":null,\\\"NaN\\\":null}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"Infinity\":null,\"-Infinity\":null,\"NaN\":null}\0"),
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_representing_non_finite_values_as_null_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RepresentingNonFiniteValuesAsNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                237,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest>,
                        UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest,
                    >(TestFactoryImpl::<
                        JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest,
                    >::new_json_std_string_writer_test_representing_non_finite_values_as_null_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest),
    pub setup: unsafe fn(
        *mut JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTestVtable {
        destroy: JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    pub base: Test,
}

impl JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The encoder emits binary submitted to ParserHandler::handle_binary
        // as base64. The following three examples are taken from
        // https://en.wikipedia.org/wiki/Base64.
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
            ParserHandler::handle_binary(
                writer.arrow(),
                span_from_vector::<u8>(
                    &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&[b'M', b'a', b'n']),
                    ))
                    .0,
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(status.ok()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                            264,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 7], string>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWFu\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TWFu\"\0"),
                    &raw const out,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            265,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
            ParserHandler::handle_binary(
                writer.arrow(),
                span_from_vector::<u8>(
                    &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&[b'M', b'a']),
                    ))
                    .0,
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(status.ok()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                            272,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 7], string>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWE=\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TWE=\"\0"),
                    &raw const out,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            273,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
            ParserHandler::handle_binary(
                writer.arrow(),
                span_from_vector::<u8>(
                    &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&[b'M']),
                    ))
                    .0,
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(status.ok()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                            280,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 7], string>(
                    &raw mut gtest_ar,
                    c"\"\\\"TQ==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TQ==\"\0"),
                    &raw const out,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            281,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
        {
            // "Hello, world.", verified with base64decode.org.
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
            ParserHandler::handle_binary(
                writer.arrow(),
                span_from_vector::<u8>(
                    &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(
                        initializer_list::<u8>::of(&[
                            b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.',
                        ]),
                    ))
                    .0,
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(status.ok()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                            289,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"status.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 23], string>(
                    &raw mut gtest_ar,
                    c"\"\\\"SGVsbG8sIHdvcmxkLg==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"SGVsbG8sIHdvcmxkLg==\"\0"),
                    &raw const out,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            290,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_binary_encoded_as_json_string_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BinaryEncodedAsJsonString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                255,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonStdStringWriterTestBinaryEncodedAsJsonStringTest>,
                    UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest,
                >(TestFactoryImpl::<
                    JsonStdStringWriterTestBinaryEncodedAsJsonStringTest,
                >::new_json_std_string_writer_test_binary_encoded_as_json_string_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestBinaryEncodedAsJsonStringTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest),
    pub setup:
        unsafe fn(*mut JsonStdStringWriterTestBinaryEncodedAsJsonStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestBinaryEncodedAsJsonStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestBinaryEncodedAsJsonStringTestVtable {
        destroy: JsonStdStringWriterTestBinaryEncodedAsJsonStringTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestBinaryEncodedAsJsonStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestBinaryEncodedAsJsonStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestHandlesErrorsTest {
    pub base: Test,
}

impl JsonStdStringWriterTestHandlesErrorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // When an error is sent via handle_error, it saves it in the provided
        // status and clears the output.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_map_begin(writer.arrow());
        write_utf8_as_utf16(writer.get(), &rt::scoped(string::with_s(c"msg1".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        ParserHandler::handle_error(writer.arrow(), Status::with_error(Error::JSON_PARSER_VALUE_EXPECTED, 42));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_VALUE_EXPECTED, 42);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"status".as_ptr(),
                    &raw const status,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 1], string>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        304,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_handles_errors_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HandlesErrors".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 294)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 294), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 294), UniquePtrJsonStdStringWriterTestHandlesErrorsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonStdStringWriterTestHandlesErrorsTest>, UniquePtrJsonStdStringWriterTestHandlesErrorsTest>(TestFactoryImpl::<JsonStdStringWriterTestHandlesErrorsTest>::new_json_std_string_writer_test_handles_errors_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonStdStringWriterTestHandlesErrorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestHandlesErrorsTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest),
    pub setup: unsafe fn(*mut JsonStdStringWriterTestHandlesErrorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestHandlesErrorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestHandlesErrorsTestVtable {
        destroy: JsonStdStringWriterTestHandlesErrorsTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestHandlesErrorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestHandlesErrorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    pub base: Test,
}

impl JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        // In JSON, .1 must be rendered as 0.1, and -.7 must be rendered as -0.7.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(&raw mut out, &raw mut status));
        ParserHandler::handle_array_begin(writer.arrow());
        ParserHandler::handle_double(writer.arrow(), 0.1);
        ParserHandler::handle_double(writer.arrow(), -0.7);
        ParserHandler::handle_array_end(writer.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 11], string>(
                &raw mut gtest_ar,
                c"\"[0.1,-0.7]\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"[0.1,-0.7]\0"),
                &raw const out,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_double_to_string_leading_zero_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DoubleToString_LeadingZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                307,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonStdStringWriterTestDoubleToStringLeadingZeroTest>,
                    UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest,
                >(TestFactoryImpl::<
                    JsonStdStringWriterTestDoubleToStringLeadingZeroTest,
                >::new_json_std_string_writer_test_double_to_string_leading_zero_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStdStringWriterTestDoubleToStringLeadingZeroTestVtable {
    pub destroy: unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest),
    pub delete: unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest),
    pub set_up: unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest),
    pub tear_down: unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest),
    pub test_body: unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest),
    pub setup:
        unsafe fn(*mut JsonStdStringWriterTestDoubleToStringLeadingZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonStdStringWriterTestDoubleToStringLeadingZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonStdStringWriterTestDoubleToStringLeadingZeroTestVtable {
        destroy: JsonStdStringWriterTestDoubleToStringLeadingZeroTest::destroy,
        delete: |p0| unsafe {
            JsonStdStringWriterTestDoubleToStringLeadingZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonStdStringWriterTestDoubleToStringLeadingZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// =============================================================================
// json::parse_json - for receiving streaming parser events for JSON
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Log {
    pub base: ParserHandler,
    pub log: ostringstream,
    pub raw_log_string16: VectorU16Vector,
    pub status: Status,
}

impl Log {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = rt::table!(LOG_VTABLE);
        ostringstream::construct(&raw mut (*this).log);
        (*this).raw_log_string16 = VectorU16Vector::new();
        (*this).status = Status::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(LOG_VTABLE);
        VectorU16Vector::destroy_2(&raw mut (*this).raw_log_string16);
        ostringstream::destroy(&raw mut (*this).log);
        ParserHandler::destroy(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut ostream, c"map begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut ostream, c"map end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut ostream, c"array begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut ostream, c"array end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        print_str(
            print_string(
                print_str(&raw mut (*this).log as *mut ostream, c"string8: ".as_ptr()),
                &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                    chars.begin(),
                    chars.end(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        VectorU16Vector::emplace_back_9::<
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
        >(&raw mut (*this).raw_log_string16, &mut chars.begin(), &mut chars.end());
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(&raw mut (*this).log as *mut ostream, c"string16: ".as_ptr()), {
                    utf16_to_utf8(t.p(), chars);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        // JSON doesn't have native support for arbitrary bytes, so our parser will
        // never call this.
        check!(false, c"false");
    }

    #[inline]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        print_str(
            ostream::shl_f64(print_str(&raw mut (*this).log as *mut ostream, c"double: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        print_str(
            ostream::shl_i32(print_str(&raw mut (*this).log as *mut ostream, c"int: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        print_str(
            ostream::shl_bool(print_str(&raw mut (*this).log as *mut ostream, c"bool: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) { print_str(&raw mut (*this).log as *mut ostream, c"null\n".as_ptr()); }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, status: Status) { (*this).status = status; }

    #[inline]
    pub unsafe fn str(ret: *mut string, this: *const Self) {
        if (*this).status.ok() {
            ostringstream::str(ret, &raw const (*this).log);
        } else {
            *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }

    #[inline]
    pub unsafe fn raw_log_string16(ret: *mut VectorU16Vector, this: *const Self) {
        *ret = VectorU16Vector::new_copy_vector_vector(&raw const (*this).raw_log_string16);
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> Status { (*this).status }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogVtable {
    pub destroy: unsafe fn(*mut Log),
    pub delete: unsafe fn(*mut Log),
    pub handle_map_begin: unsafe fn(*mut Log),
    pub handle_map_end: unsafe fn(*mut Log),
    pub handle_array_begin: unsafe fn(*mut Log),
    pub handle_array_end: unsafe fn(*mut Log),
    pub handle_string8: unsafe fn(*mut Log, span<u8, *const u8>),
    pub handle_string16: unsafe fn(*mut Log, span<u16, *const u16>),
    pub handle_binary: unsafe fn(*mut Log, span<u8, *const u8>),
    pub handle_double: unsafe fn(*mut Log, f64),
    pub handle_int32: unsafe fn(*mut Log, i32),
    pub handle_bool: unsafe fn(*mut Log, bool),
    pub handle_null: unsafe fn(*mut Log),
    pub handle_error: unsafe fn(*mut Log, Status),
}

pub static LOG_VTABLE: rt::Const<(rt::VTable<LogVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogVtable {
        destroy: Log::destroy,
        delete: |p0| unsafe {
            Log::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        handle_map_begin: Log::handle_map_begin,
        handle_map_end: Log::handle_map_end,
        handle_array_begin: Log::handle_array_begin,
        handle_array_end: Log::handle_array_end,
        handle_string8: Log::handle_string8,
        handle_string16: Log::handle_string16,
        handle_binary: Log::handle_binary,
        handle_double: Log::handle_double,
        handle_int32: Log::handle_int32,
        handle_bool: Log::handle_bool,
        handle_null: Log::handle_null,
        handle_error: Log::handle_error,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest {
    pub base: Test,
    pub log: Log,
}

impl JsonParserTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(JSON_PARSER_TEST_VTABLE);
        Log::construct(&raw mut (*this).log);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(JSON_PARSER_TEST_VTABLE);
        Log::destroy(&raw mut (*this).log);
        Test::destroy(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTest),
    pub delete: unsafe fn(*mut JsonParserTest),
    pub set_up: unsafe fn(*mut JsonParserTest),
    pub tear_down: unsafe fn(*mut JsonParserTest),
    pub test_body: unsafe fn(*mut JsonParserTest),
    pub setup: unsafe fn(*mut JsonParserTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_VTABLE: rt::Const<(rt::VTable<JsonParserTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestVtable {
        destroy: JsonParserTest::destroy,
        delete: |p0| unsafe {
            JsonParserTest::destroy(p0);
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
pub struct JsonParserTestSimpleDictionaryTest {
    pub base: JsonParserTest,
}

impl JsonParserTestSimpleDictionaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"{\"foo\": 42}".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        382,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 41], string>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::literal(b"map begin\nstring16: foo\nint: 42\nmap end\n\0"),
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_simple_dictionary_test_test_info() {
    *JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                379,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            UniquePtrJsonParserTestSimpleDictionaryTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestSimpleDictionaryTest>,
                    UniquePtrJsonParserTestSimpleDictionaryTest,
                >(
                    TestFactoryImpl::<JsonParserTestSimpleDictionaryTest>::new_json_parser_test_simple_dictionary_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestSimpleDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestSimpleDictionaryTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestSimpleDictionaryTest),
    pub delete: unsafe fn(*mut JsonParserTestSimpleDictionaryTest),
    pub set_up: unsafe fn(*mut JsonParserTestSimpleDictionaryTest),
    pub tear_down: unsafe fn(*mut JsonParserTestSimpleDictionaryTest),
    pub test_body: unsafe fn(*mut JsonParserTestSimpleDictionaryTest),
    pub setup: unsafe fn(*mut JsonParserTestSimpleDictionaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestSimpleDictionaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestSimpleDictionaryTestVtable {
        destroy: JsonParserTestSimpleDictionaryTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestSimpleDictionaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestSimpleDictionaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUsAsciiDelCornerCaseTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUsAsciiDelCornerCaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        // DEL (0x7f) is a 7 bit US-ASCII character, and while it is a control
        // character according to Unicode, it's not considered a control
        // character in https://tools.ietf.org/html/rfc7159#section-7, so
        // it can be placed directly into the JSON string, without JSON escaping.
        rt::scoped!(string, json = string::with_s(c"{\"foo\": \"a\x7f\"}".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        398,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 46], string>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: foo\\n\" \"string16: a\\x7f\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::literal(b"map begin\nstring16: foo\nstring16: a\x7f\nmap end\n\0"),
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // We've seen an implementation of utf16_to_utf8 which would replace the DEL
        // character with ' ', so this simple roundtrip tests the routines in
        // encoding_test_helper.h, to make test failures of the above easier to
        // diagnose.
        rt::object!(vector<u16, allocator<u16>>, utf16 = utf8_to_utf16(span_from_string(&raw const json)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"UTF16ToUTF8(SpanFrom(utf16))".as_ptr(),
                    &raw const json,
                    {
                        utf16_to_utf8(t.p(), span_from_vector::<u16>(utf16));
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_us_ascii_del_corner_case_test_test_info() {
    *JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UsAsciiDelCornerCase".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 391), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 391), UniquePtrJsonParserTestUsAsciiDelCornerCaseTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUsAsciiDelCornerCaseTest>, UniquePtrJsonParserTestUsAsciiDelCornerCaseTest>(TestFactoryImpl::<JsonParserTestUsAsciiDelCornerCaseTest>::new_json_parser_test_us_ascii_del_corner_case_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUsAsciiDelCornerCaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUsAsciiDelCornerCaseTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest),
    pub delete: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest),
    pub set_up: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest),
    pub test_body: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest),
    pub setup: unsafe fn(*mut JsonParserTestUsAsciiDelCornerCaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUsAsciiDelCornerCaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUsAsciiDelCornerCaseTestVtable {
        destroy: JsonParserTestUsAsciiDelCornerCaseTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestUsAsciiDelCornerCaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUsAsciiDelCornerCaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestWhitespaceTest {
    pub base: JsonParserTest,
}

impl JsonParserTestWhitespaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            string,
            json =
                string::with_s(c"\n  {\n\"msg\"\n: \x0b\"Hello, world.\"\t\r}\t".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        417,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 57], string>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, world.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::literal(b"map begin\nstring16: msg\nstring16: Hello, world.\nmap end\n\0"),
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_WHITESPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_whitespace_test_test_info() {
    *JSON_PARSER_TEST_WHITESPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Whitespace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                414,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            UniquePtrJsonParserTestWhitespaceTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestWhitespaceTest>,
                    UniquePtrJsonParserTestWhitespaceTest,
                >(
                    TestFactoryImpl::<JsonParserTestWhitespaceTest>::new_json_parser_test_whitespace_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestWhitespaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_WHITESPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestWhitespaceTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestWhitespaceTest),
    pub delete: unsafe fn(*mut JsonParserTestWhitespaceTest),
    pub set_up: unsafe fn(*mut JsonParserTestWhitespaceTest),
    pub tear_down: unsafe fn(*mut JsonParserTestWhitespaceTest),
    pub test_body: unsafe fn(*mut JsonParserTestWhitespaceTest),
    pub setup: unsafe fn(*mut JsonParserTestWhitespaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_WHITESPACE_TEST_VTABLE: rt::Const<(rt::VTable<JsonParserTestWhitespaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTestWhitespaceTestVtable {
            destroy: JsonParserTestWhitespaceTest::destroy,
            delete: |p0| unsafe {
                JsonParserTestWhitespaceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JsonParserTestWhitespaceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestNestedDictionaryTest {
    pub base: JsonParserTest,
}

impl JsonParserTestNestedDictionaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            string,
            json =
                string::with_s(c"{\"foo\": {\"bar\": {\"baz\": 1}, \"bar2\": 2}}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        429,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 126], string>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: bar\\n\" \"map begin\\n\" \"string16: baz\\n\" \"int: 1\\n\" \"map end\\n\" \"string16: bar2\\n\" \"int: 2\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: bar\nmap begin\nstring16: baz\nint: 1\nmap end\nstring16: bar2\nint: 2\nmap end\nmap end\n\0"), {
                    Log::str(t.p(), &raw const (*this).base.log);
                    t.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_nested_dictionary_test_test_info() {
    *JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NestedDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                426,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            UniquePtrJsonParserTestNestedDictionaryTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestNestedDictionaryTest>,
                    UniquePtrJsonParserTestNestedDictionaryTest,
                >(
                    TestFactoryImpl::<JsonParserTestNestedDictionaryTest>::new_json_parser_test_nested_dictionary_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestNestedDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestNestedDictionaryTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestNestedDictionaryTest),
    pub delete: unsafe fn(*mut JsonParserTestNestedDictionaryTest),
    pub set_up: unsafe fn(*mut JsonParserTestNestedDictionaryTest),
    pub tear_down: unsafe fn(*mut JsonParserTestNestedDictionaryTest),
    pub test_body: unsafe fn(*mut JsonParserTestNestedDictionaryTest),
    pub setup: unsafe fn(*mut JsonParserTestNestedDictionaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestNestedDictionaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestNestedDictionaryTestVtable {
        destroy: JsonParserTestNestedDictionaryTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestNestedDictionaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestNestedDictionaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestDoublesTest {
    pub base: JsonParserTest,
}

impl JsonParserTestDoublesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            string,
            json = string::with_s(c"{\"foo\": 3.1415, \"bar\": 31415e-4}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        449,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 77], string>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"double: 3.1415\\n\" \"string16: bar\\n\" \"double: 3.1415\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\ndouble: 3.1415\nstring16: bar\ndouble: 3.1415\nmap end\n\0"), {
                    Log::str(t.p(), &raw const (*this).base.log);
                    t.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        457,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_DOUBLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_doubles_test_test_info() {
    *JSON_PARSER_TEST_DOUBLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Doubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                446,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                446,
            ),
            UniquePtrJsonParserTestDoublesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestDoublesTest>,
                    UniquePtrJsonParserTestDoublesTest,
                >(
                    TestFactoryImpl::<JsonParserTestDoublesTest>::new_json_parser_test_doubles_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_DOUBLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestDoublesTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestDoublesTest),
    pub delete: unsafe fn(*mut JsonParserTestDoublesTest),
    pub set_up: unsafe fn(*mut JsonParserTestDoublesTest),
    pub tear_down: unsafe fn(*mut JsonParserTestDoublesTest),
    pub test_body: unsafe fn(*mut JsonParserTestDoublesTest),
    pub setup: unsafe fn(*mut JsonParserTestDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_DOUBLES_TEST_VTABLE: rt::Const<(rt::VTable<JsonParserTestDoublesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTestDoublesTestVtable {
            destroy: JsonParserTestDoublesTest::destroy,
            delete: |p0| unsafe {
                JsonParserTestDoublesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JsonParserTestDoublesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUnicodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Globe character. 0xF0 0x9F 0x8C 0x8E in utf8, 0xD83C 0xDF0E in utf16.
        rt::scoped!(
            string,
            json = string::with_s(c"{\"msg\": \"Hello, \\uD83C\\uDF0E.\"}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        464,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 56], string>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, 🌎.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: msg\nstring16: Hello, 🌎.\nmap end\n".as_ptr() as *const [i8; 56],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        470,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Unicode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                460,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                460,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                460,
            ),
            UniquePtrJsonParserTestUnicodeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestUnicodeTest>,
                    UniquePtrJsonParserTestUnicodeTest,
                >(
                    TestFactoryImpl::<JsonParserTestUnicodeTest>::new_json_parser_test_unicode_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnicodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNICODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnicodeTest),
    pub delete: unsafe fn(*mut JsonParserTestUnicodeTest),
    pub set_up: unsafe fn(*mut JsonParserTestUnicodeTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUnicodeTest),
    pub test_body: unsafe fn(*mut JsonParserTestUnicodeTest),
    pub setup: unsafe fn(*mut JsonParserTestUnicodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNICODE_TEST_VTABLE: rt::Const<(rt::VTable<JsonParserTestUnicodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTestUnicodeTestVtable {
            destroy: JsonParserTestUnicodeTest::destroy,
            delete: |p0| unsafe {
                JsonParserTestUnicodeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JsonParserTestUnicodeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf16Test {
    pub base: JsonParserTest,
}

impl JsonParserTestUnicodeParseUtf16Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Globe character. utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // Crescent moon character. utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf16 input.
        // Either way they arrive as utf8 (after decoding in log.str()).
        rt::object!(vector<u16, allocator<u16>>, json = utf8_to_utf16(span_from(c"{\"space\": \"🌎 \\uD83C\\uDF19.\"}".as_ptr())));
        parse_json_u16(span_from_vector::<u16>(json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        482,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 56], string>(
                    &raw mut gtest_ar,
                    c"\"map begin\\n\" \"string16: space\\n\" \"string16: 🌎 🌙.\\n\" \"map end\\n\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    c"map begin\nstring16: space\nstring16: 🌎 🌙.\nmap end\n".as_ptr() as *const [i8; 56],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf16_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Unicode_ParseUtf16".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 473)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 473), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 473), UniquePtrJsonParserTestUnicodeParseUtf16Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUnicodeParseUtf16Test>, UniquePtrJsonParserTestUnicodeParseUtf16Test>(TestFactoryImpl::<JsonParserTestUnicodeParseUtf16Test>::new_json_parser_test_unicode_parse_utf16_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUnicodeParseUtf16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf16TestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test),
    pub delete: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test),
    pub set_up: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test),
    pub tear_down: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test),
    pub test_body: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test),
    pub setup: unsafe fn(*mut JsonParserTestUnicodeParseUtf16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnicodeParseUtf16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnicodeParseUtf16TestVtable {
        destroy: JsonParserTestUnicodeParseUtf16Test::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnicodeParseUtf16Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnicodeParseUtf16Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    pub unsafe fn test_body(this: *mut Self) {
        // 0xFFFF is the max codepoint that can be represented as a single \u escape.
        // One way to write this is \uffff, another way is to encode it as a 3 byte
        // UTF-8 sequence (0xef 0xbf 0xbf). Both are equivalent.

        // Example with both ways of encoding code point 0xFFFF in a JSON string.
        rt::scoped!(
            string,
            json = string::with_s(c"{\"escape\": \"\xef\xbf\xbf or \\uffff\"}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        499,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        // Shows both inputs result in equivalent output once converted to UTF-8.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 57], string>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escape\\n\" \"string16: \\xEF\\xBF\\xBF or \\xEF\\xBF\\xBF\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: escape\nstring16: \xef\xbf\xbf or \xef\xbf\xbf\nmap end\n\0"), {
                    Log::str(t.p(), &raw const (*this).base.log);
                    t.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Make an even stronger assertion: The parser represents \xffff as a single
        // UTF-16 char.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorU16Vector);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"log_.raw_log_string16().size()".as_ptr(),
                    &2,
                    &VectorU16Vector::size({
                        Log::raw_log_string16(t.p(), &raw const (*this).base.log);
                        t.live()
                    }),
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
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::scoped!(vector<u16, allocator<u16>>, expected = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[0xffff, b' ' as u16, b'o' as u16, b'r' as u16, b' ' as u16, 0xffff])));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorU16Vector);
                EqHelper::compare::<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"log_.raw_log_string16()[1]".as_ptr(),
                    &raw const expected,
                    VectorU16Vector::index_mut(
                        {
                            Log::raw_log_string16(t.p(), &raw const (*this).base.log);
                            t.live()
                        },
                        1,
                    ),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        513,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf16_single_escape_up_to_ffff_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Unicode_ParseUtf16_SingleEscapeUpToFFFF".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 491)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 491), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 491), UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>, UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>(TestFactoryImpl::<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>::new_json_parser_test_unicode_parse_utf16_single_escape_up_to_ffff_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest),
    pub delete: unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest),
    pub set_up: unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest),
    pub test_body: unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest),
    pub setup:
        unsafe fn(*mut JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTestVtable {
        destroy: JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf8Test {
    pub base: JsonParserTest,
}

impl JsonParserTestUnicodeParseUtf8Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Used below:
        // гласность - example for 2 byte utf8, Russian word "glasnost"
        // 屋 - example for 3 byte utf8, Chinese word for "house"
        // 🌎 - example for 4 byte utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // 🌙 - example for escapes: utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf8 input.
        // Either way they arrive as utf8 (after decoding in log.str()).
        rt::scoped!(
            string,
            json = string::with_s(
                c"{\"escapes\": \"\\uD83C\\uDF19\",\"2 byte\":\"гласность\",\"3 byte\":\"屋\",\"4 byte\":\"🌎\"}"
                    .as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        533,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 161], string>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escapes\\n\" \"string16: 🌙\\n\" \"string16: 2 byte\\n\" \"string16: гласность\\n\" \"string16: 3 byte\\n\" \"string16: 屋\\n\" \"string16: 4 byte\\n\" \"string16: 🌎\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: escapes\nstring16: 🌙\nstring16: 2 byte\nstring16: гласность\nstring16: 3 byte\nstring16: 屋\nstring16: 4 byte\nstring16: 🌎\nmap end\n".as_ptr() as *const [i8; 161], {
                    Log::str(t.p(), &raw const (*this).base.log);
                    t.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf8_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Unicode_ParseUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                516,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            UniquePtrJsonParserTestUnicodeParseUtf8Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestUnicodeParseUtf8Test>,
                    UniquePtrJsonParserTestUnicodeParseUtf8Test,
                >(
                    TestFactoryImpl::<JsonParserTestUnicodeParseUtf8Test>::new_json_parser_test_unicode_parse_utf8_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnicodeParseUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnicodeParseUtf8TestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test),
    pub delete: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test),
    pub set_up: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test),
    pub tear_down: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test),
    pub test_body: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test),
    pub setup: unsafe fn(*mut JsonParserTestUnicodeParseUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnicodeParseUtf8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnicodeParseUtf8TestVtable {
        destroy: JsonParserTestUnicodeParseUtf8Test::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnicodeParseUtf8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnicodeParseUtf8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnprocessedInputRemainsErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUnprocessedInputRemainsErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trailing junk after the valid JSON.
        rt::scoped!(string, json = string::with_s(c"{\"foo\": 3.1415} junk".as_ptr(), rt::zeroed!(allocator<i8>)));
        let junk_idx = string::find_str(&raw const json, c"junk".as_ptr(), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"junk_idx".as_ptr(),
                c"std::string::npos".as_ptr(),
                &raw const junk_idx,
                NPOS_STATIC.p(),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, junk_idx);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unprocessed_input_remains_error_test_test_info() {
    *JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnprocessedInputRemainsError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 548), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 548), UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUnprocessedInputRemainsErrorTest>, UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest>(TestFactoryImpl::<JsonParserTestUnprocessedInputRemainsErrorTest>::new_json_parser_test_unprocessed_input_remains_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUnprocessedInputRemainsErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnprocessedInputRemainsErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestUnprocessedInputRemainsErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnprocessedInputRemainsErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnprocessedInputRemainsErrorTestVtable {
        destroy: JsonParserTestUnprocessedInputRemainsErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnprocessedInputRemainsErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnprocessedInputRemainsErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn make_nested_json(ret: *mut string, depth: i32) {
    *ret = string::new();
    let _json = rt::guard(ret);
    for _ in 0..depth {
        string::add_assign_2(ret, c"{\"foo\":".as_ptr());
    }
    string::add_assign_2(ret, c"42".as_ptr());
    for _ in 0..depth {
        string::add_assign_2(ret, c"}".as_ptr());
    }
    core::mem::forget(_json);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorBelowLimitTest {
    pub base: JsonParserTest,
}

impl JsonParserTestStackLimitExceededErrorBelowLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        // STACK_LIMIT is 300 (see json_parser.cc). First let's
        // try with a small nested example.
        rt::object!(string, json_3 = make_nested_json(3));
        parse_json(span_from_string(json_3), &raw mut (*this).base.log as *mut ParserHandler);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Log::status(&raw const (*this).base.log).ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/json_test.cc"),
                        574,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"log_.status().ok()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 105], string>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: foo\nmap begin\nstring16: foo\nint: 42\nmap end\nmap end\nmap end\n\0"), {
                    Log::str(t.p(), &raw const (*this).base.log);
                    t.live()
                });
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        586,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_below_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"StackLimitExceededError_BelowLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                569,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestStackLimitExceededErrorBelowLimitTest>,
                    UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest,
                >(TestFactoryImpl::<
                    JsonParserTestStackLimitExceededErrorBelowLimitTest,
                >::new_json_parser_test_stack_limit_exceeded_error_below_limit_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorBelowLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorBelowLimitTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest),
    pub delete: unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest),
    pub set_up: unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest),
    pub tear_down: unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest),
    pub test_body: unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest),
    pub setup:
        unsafe fn(*mut JsonParserTestStackLimitExceededErrorBelowLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestStackLimitExceededErrorBelowLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorBelowLimitTestVtable {
        destroy: JsonParserTestStackLimitExceededErrorBelowLimitTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestStackLimitExceededErrorBelowLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestStackLimitExceededErrorBelowLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorAtLimitTest {
    pub base: JsonParserTest,
}

impl JsonParserTestStackLimitExceededErrorAtLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Now with STACK_LIMIT (300).
        rt::object!(string, json_limit = make_nested_json(300));
        parse_json(
            span::<u8, *const u8>::with_first(string::data_mut(json_limit) as *const u8, string::size(json_limit)),
            &raw mut (*this).base.log as *mut ParserHandler,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is_ok(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_at_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StackLimitExceededError_AtLimit".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 589)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 589), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 589), UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestStackLimitExceededErrorAtLimitTest>, UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorAtLimitTest>::new_json_parser_test_stack_limit_exceeded_error_at_limit_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestStackLimitExceededErrorAtLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorAtLimitTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest),
    pub delete: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest),
    pub set_up: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest),
    pub tear_down: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest),
    pub test_body: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest),
    pub setup: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAtLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestStackLimitExceededErrorAtLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorAtLimitTestVtable {
        destroy: JsonParserTestStackLimitExceededErrorAtLimitTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestStackLimitExceededErrorAtLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestStackLimitExceededErrorAtLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorAboveLimitTest {
    pub base: JsonParserTest,
}

impl JsonParserTestStackLimitExceededErrorAboveLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Now with STACK_LIMIT + 1 (301) - it exceeds in the innermost instance.
        rt::object!(string, exceeded = make_nested_json(301));
        parse_json(span_from_string(exceeded), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301));
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_above_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"StackLimitExceededError_AboveLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                598,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestStackLimitExceededErrorAboveLimitTest>,
                    UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest,
                >(TestFactoryImpl::<
                    JsonParserTestStackLimitExceededErrorAboveLimitTest,
                >::new_json_parser_test_stack_limit_exceeded_error_above_limit_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorAboveLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorAboveLimitTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest),
    pub delete: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest),
    pub set_up: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest),
    pub tear_down: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest),
    pub test_body: unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest),
    pub setup:
        unsafe fn(*mut JsonParserTestStackLimitExceededErrorAboveLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestStackLimitExceededErrorAboveLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorAboveLimitTestVtable {
        destroy: JsonParserTestStackLimitExceededErrorAboveLimitTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestStackLimitExceededErrorAboveLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestStackLimitExceededErrorAboveLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    pub base: JsonParserTest,
}

impl JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Now way past the limit. Still, the point of exceeding is 301.
        rt::object!(string, far_out = make_nested_json(320));
        parse_json(span_from_string(far_out), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301));
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_way_above_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StackLimitExceededError_WayAboveLimit".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 606)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 606), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 606), UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestStackLimitExceededErrorWayAboveLimitTest>, UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorWayAboveLimitTest>::new_json_parser_test_stack_limit_exceeded_error_way_above_limit_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorWayAboveLimitTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest),
    pub delete: unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest),
    pub set_up: unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest),
    pub tear_down: unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest),
    pub test_body: unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest),
    pub setup:
        unsafe fn(*mut JsonParserTestStackLimitExceededErrorWayAboveLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestStackLimitExceededErrorWayAboveLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorWayAboveLimitTestVtable {
        destroy: JsonParserTestStackLimitExceededErrorWayAboveLimitTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestStackLimitExceededErrorWayAboveLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestStackLimitExceededErrorWayAboveLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestNoInputErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestNoInputErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_NO_INPUT, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        617,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        618,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_no_input_error_test_test_info() {
    *JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NoInputError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                614,
            ))
            .0,
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            UniquePtrJsonParserTestNoInputErrorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JsonParserTestNoInputErrorTest>,
                    UniquePtrJsonParserTestNoInputErrorTest,
                >(
                    TestFactoryImpl::<JsonParserTestNoInputErrorTest>::new_json_parser_test_no_input_error_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestNoInputErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestNoInputErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestNoInputErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestNoInputErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestNoInputErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestNoInputErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestNoInputErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestNoInputErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_VTABLE: rt::Const<(rt::VTable<JsonParserTestNoInputErrorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsonParserTestNoInputErrorTestVtable {
            destroy: JsonParserTestNoInputErrorTest::destroy,
            delete: |p0| unsafe {
                JsonParserTestNoInputErrorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JsonParserTestNoInputErrorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidTokenErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestInvalidTokenErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"|".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_INVALID_TOKEN, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_token_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InvalidTokenError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 621)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 621), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 621), UniquePtrJsonParserTestInvalidTokenErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestInvalidTokenErrorTest>, UniquePtrJsonParserTestInvalidTokenErrorTest>(TestFactoryImpl::<JsonParserTestInvalidTokenErrorTest>::new_json_parser_test_invalid_token_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestInvalidTokenErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidTokenErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestInvalidTokenErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestInvalidTokenErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestInvalidTokenErrorTestVtable {
        destroy: JsonParserTestInvalidTokenErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestInvalidTokenErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestInvalidTokenErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidNumberErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestInvalidNumberErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Mantissa exceeds max (the constant used here is int64_t max).
        rt::scoped!(string, json = string::with_s(c"1E9223372036854775807".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_INVALID_NUMBER, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        633,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_number_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InvalidNumberError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 628)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 628), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 628), UniquePtrJsonParserTestInvalidNumberErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestInvalidNumberErrorTest>, UniquePtrJsonParserTestInvalidNumberErrorTest>(TestFactoryImpl::<JsonParserTestInvalidNumberErrorTest>::new_json_parser_test_invalid_number_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestInvalidNumberErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidNumberErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestInvalidNumberErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestInvalidNumberErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestInvalidNumberErrorTestVtable {
        destroy: JsonParserTestInvalidNumberErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestInvalidNumberErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestInvalidNumberErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidStringErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestInvalidStringErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // \x22 is an unsupported escape sequence
        rt::scoped!(string, json = string::with_s(c"\"foo\\x22\"".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_INVALID_STRING, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_string_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InvalidStringError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 636)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 636), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 636), UniquePtrJsonParserTestInvalidStringErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestInvalidStringErrorTest>, UniquePtrJsonParserTestInvalidStringErrorTest>(TestFactoryImpl::<JsonParserTestInvalidStringErrorTest>::new_json_parser_test_invalid_string_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestInvalidStringErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestInvalidStringErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestInvalidStringErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestInvalidStringErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestInvalidStringErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestInvalidStringErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestInvalidStringErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestInvalidStringErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestInvalidStringErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestInvalidStringErrorTestVtable {
        destroy: JsonParserTestInvalidStringErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestInvalidStringErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestInvalidStringErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnexpectedArrayEndErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUnexpectedArrayEndErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"[1,2,]".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_UNEXPECTED_ARRAY_END, 5);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unexpected_array_end_error_test_test_info() {
    *JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnexpectedArrayEndError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 644)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 644), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 644), UniquePtrJsonParserTestUnexpectedArrayEndErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUnexpectedArrayEndErrorTest>, UniquePtrJsonParserTestUnexpectedArrayEndErrorTest>(TestFactoryImpl::<JsonParserTestUnexpectedArrayEndErrorTest>::new_json_parser_test_unexpected_array_end_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUnexpectedArrayEndErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnexpectedArrayEndErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestUnexpectedArrayEndErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnexpectedArrayEndErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnexpectedArrayEndErrorTestVtable {
        destroy: JsonParserTestUnexpectedArrayEndErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnexpectedArrayEndErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnexpectedArrayEndErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestCommaOrArrayEndExpectedErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestCommaOrArrayEndExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"[1,2 2".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, 5);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        656,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        657,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_comma_or_array_end_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CommaOrArrayEndExpectedError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 652)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 652), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 652), UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestCommaOrArrayEndExpectedErrorTest>, UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest>(TestFactoryImpl::<JsonParserTestCommaOrArrayEndExpectedErrorTest>::new_json_parser_test_comma_or_array_end_expected_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestCommaOrArrayEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestCommaOrArrayEndExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestCommaOrArrayEndExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestCommaOrArrayEndExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestCommaOrArrayEndExpectedErrorTestVtable {
        destroy: JsonParserTestCommaOrArrayEndExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestCommaOrArrayEndExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestCommaOrArrayEndExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStringLiteralExpectedErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestStringLiteralExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // There's an error because the key bar, a string, is not terminated.
        rt::scoped!(
            string,
            json = string::with_s(c"{\"foo\": 3.1415, \"bar: 31415e-4}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_STRING_LITERAL_EXPECTED, 16);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_string_literal_expected_error_test_test_info() {
    *JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StringLiteralExpectedError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 660)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 660), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 660), UniquePtrJsonParserTestStringLiteralExpectedErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestStringLiteralExpectedErrorTest>, UniquePtrJsonParserTestStringLiteralExpectedErrorTest>(TestFactoryImpl::<JsonParserTestStringLiteralExpectedErrorTest>::new_json_parser_test_string_literal_expected_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestStringLiteralExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStringLiteralExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestStringLiteralExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestStringLiteralExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestStringLiteralExpectedErrorTestVtable {
        destroy: JsonParserTestStringLiteralExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestStringLiteralExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestStringLiteralExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestColonExpectedErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestColonExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"{\"foo\", 42}".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_COLON_EXPECTED, 6);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        672,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_colon_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ColonExpectedError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 669)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 669), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 669), UniquePtrJsonParserTestColonExpectedErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestColonExpectedErrorTest>, UniquePtrJsonParserTestColonExpectedErrorTest>(TestFactoryImpl::<JsonParserTestColonExpectedErrorTest>::new_json_parser_test_colon_expected_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestColonExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestColonExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestColonExpectedErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestColonExpectedErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestColonExpectedErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestColonExpectedErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestColonExpectedErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestColonExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestColonExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestColonExpectedErrorTestVtable {
        destroy: JsonParserTestColonExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestColonExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestColonExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnexpectedMapEndErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestUnexpectedMapEndErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"{\"foo\": 42, }".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_UNEXPECTED_MAP_END, 12);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        681,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unexpected_map_end_error_test_test_info() {
    *JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnexpectedMapEndError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 676)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 676), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 676), UniquePtrJsonParserTestUnexpectedMapEndErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestUnexpectedMapEndErrorTest>, UniquePtrJsonParserTestUnexpectedMapEndErrorTest>(TestFactoryImpl::<JsonParserTestUnexpectedMapEndErrorTest>::new_json_parser_test_unexpected_map_end_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestUnexpectedMapEndErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestUnexpectedMapEndErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestUnexpectedMapEndErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestUnexpectedMapEndErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestUnexpectedMapEndErrorTestVtable {
        destroy: JsonParserTestUnexpectedMapEndErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestUnexpectedMapEndErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestUnexpectedMapEndErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestCommaOrMapEndExpectedErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestCommaOrMapEndExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The second separator should be a comma.
        rt::scoped!(
            string,
            json = string::with_s(c"{\"foo\": 3.1415: \"bar\": 0}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, 14);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_comma_or_map_end_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CommaOrMapEndExpectedError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 684)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 684), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 684), UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestCommaOrMapEndExpectedErrorTest>, UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest>(TestFactoryImpl::<JsonParserTestCommaOrMapEndExpectedErrorTest>::new_json_parser_test_comma_or_map_end_expected_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestCommaOrMapEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestCommaOrMapEndExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestCommaOrMapEndExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestCommaOrMapEndExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestCommaOrMapEndExpectedErrorTestVtable {
        destroy: JsonParserTestCommaOrMapEndExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestCommaOrMapEndExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestCommaOrMapEndExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestValueExpectedErrorTest {
    pub base: JsonParserTest,
}

impl JsonParserTestValueExpectedErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(string, json = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(&raw const json), &raw mut (*this).base.log as *mut ParserHandler);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_VALUE_EXPECTED, 0);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"log_.status()".as_ptr(),
                    &Log::status(&raw const (*this).base.log),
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 1], string>(
                    &raw mut gtest_ar,
                    c"\"\"".as_ptr(),
                    c"log_.str()".as_ptr(),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                    {
                        Log::str(t.p(), &raw const (*this).base.log);
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        697,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_value_expected_error_test_test_info() {
    *JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ValueExpectedError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 693)).0, get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 693), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(), 693), UniquePtrJsonParserTestValueExpectedErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JsonParserTestValueExpectedErrorTest>, UniquePtrJsonParserTestValueExpectedErrorTest>(TestFactoryImpl::<JsonParserTestValueExpectedErrorTest>::new_json_parser_test_value_expected_error_test())).0) as *mut TestFactoryBase)
    };
}

impl JsonParserTestValueExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = rt::table!(JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JsonParserTest::destroy(this as *mut JsonParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestValueExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut JsonParserTestValueExpectedErrorTest),
    pub delete: unsafe fn(*mut JsonParserTestValueExpectedErrorTest),
    pub set_up: unsafe fn(*mut JsonParserTestValueExpectedErrorTest),
    pub tear_down: unsafe fn(*mut JsonParserTestValueExpectedErrorTest),
    pub test_body: unsafe fn(*mut JsonParserTestValueExpectedErrorTest),
    pub setup: unsafe fn(*mut JsonParserTestValueExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonParserTestValueExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonParserTestValueExpectedErrorTestVtable {
        destroy: JsonParserTestValueExpectedErrorTest::destroy,
        delete: |p0| unsafe {
            JsonParserTestValueExpectedErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JsonParserTestValueExpectedErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest<T> {
    pub base: Test,
    pub _of: std::marker::PhantomData<T>,
}

impl ConvertJSONToCBORTest<string> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl ConvertJSONToCBORTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestVtable<T> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub set_up: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub tear_down: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub test_body: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub setup: unsafe fn(*mut ConvertJSONToCBORTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE: rt::Const<(rt::VTable<ConvertJSONToCBORTestVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertJSONToCBORTestVtable::<string> {
            destroy: ConvertJSONToCBORTest::<string>::destroy,
            delete: |p0| unsafe {
                ConvertJSONToCBORTest::<string>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestVtable::<vector<u8, allocator<u8>>> {
        destroy: ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl ConvertJSONToCBORTestRoundTripValidJsonTest<string> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<string>::construct(this as *mut ConvertJSONToCBORTest<string>);
        (*this).base.base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_STRING_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(jsons, array<string, 7>);
        *(&raw mut (*jsons).__elems as *mut string) =
            string::with_s(c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(1) =
            string::with_s(c"3.1415".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(2) =
            string::with_s(c"false".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(3) =
            string::with_s(c"true".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(4) =
            string::with_s(c"\"Hello, world.\"".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(5) =
            string::with_s(c"[1,2,3]".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(6) = string::with_s(c"[]".as_ptr(), rt::zeroed!(allocator<i8>));
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(array::<string, 7>::begin(jsons).__i, array::<string, 7>::end(jsons).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    717,
                    json_in
                )
            );
            rt::scoped!(
                string,
                json = string::with_first::<__wrap_iter<*const i8>, ()>(
                    string::begin(json_in),
                    string::end(json_in),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            let status = convert_json_to_cbor(span_from_string(&raw const json), &raw mut cbor);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is_ok(t.p());
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"status".as_ptr(),
                        &raw const status,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            722,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::scoped!(string, roundtrip_json = string::new());
            let status = convert_cbor_to_json_string(span_from_vector::<u8>(&raw const cbor), &raw mut roundtrip_json);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is_ok(t.p());
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"status".as_ptr(),
                        &raw const status,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            727,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"roundtrip_json".as_ptr(),
                    &raw const json,
                    &raw const roundtrip_json,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            729,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConvertJSONToCBORTest::<string>::destroy(this as *mut ConvertJSONToCBORTest<string>);
    }
}

impl ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::construct(
            this as *mut ConvertJSONToCBORTest<vector<u8, allocator<u8>>>,
        );
        (*this).base.base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(jsons, array<string, 7>);
        *(&raw mut (*jsons).__elems as *mut string) =
            string::with_s(c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(1) =
            string::with_s(c"3.1415".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(2) =
            string::with_s(c"false".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(3) =
            string::with_s(c"true".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(4) =
            string::with_s(c"\"Hello, world.\"".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(5) =
            string::with_s(c"[1,2,3]".as_ptr(), rt::zeroed!(allocator<i8>));
        *(&raw mut (*jsons).__elems as *mut string).add(6) = string::with_s(c"[]".as_ptr(), rt::zeroed!(allocator<i8>));
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(array::<string, 7>::begin(jsons).__i, array::<string, 7>::end(jsons).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    717,
                    json_in
                )
            );
            rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::with_first_first_5::<__wrap_iter<*const i8>>(string::begin(json_in), string::end(json_in)));
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            let status = convert_json_to_cbor(span_from_vector::<u8>(&raw const json), &raw mut cbor);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is_ok(t.p());
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"status".as_ptr(),
                        &raw const status,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            722,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            rt::scoped!(vector<u8, allocator<u8>>, roundtrip_json = vector::<u8, allocator<u8>>::new());
            let status = convert_cbor_to_json(span_from_vector::<u8>(&raw const cbor), &raw mut roundtrip_json);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<Status>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                    make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                        status_is_ok(t.p());
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"status".as_ptr(),
                        &raw const status,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            727,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_vector(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"roundtrip_json".as_ptr(),
                    &raw const json,
                    &raw const roundtrip_json,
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
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            729,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::destroy(
            this as *mut ConvertJSONToCBORTest<vector<u8, allocator<u8>>>,
        );
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesI8CharTraits>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>>,
            ConvertJSONToCBORTestRoundTripValidJsonTest<string>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 706);
                t_2.live()
            },
            c"ConvertJSONToCBORTest".as_ptr(),
            c"RoundTripValidJson".as_ptr(),
            0,
            {
                generate_names::<vector<u8, allocator<u8>>, string>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJsonTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTestVtable::<string> {
        destroy: ConvertJSONToCBORTestRoundTripValidJsonTest::<string>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJsonTest::<string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJsonTest::<string>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTestVtable::<vector<u8, allocator<u8>>> {
        destroy: ConvertJSONToCBORTestRoundTripValidJsonTest::<vector<u8, allocator<u8>>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJsonTest::<vector<u8, allocator<u8>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJsonTest::<vector<u8, allocator<u8>>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl ConvertJSONToCBORTestRoundTripValidJson16Test<string> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<string>::construct(this as *mut ConvertJSONToCBORTest<string>);
        (*this).base.base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_STRING_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u16, allocator<u16>>, json16 = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[
            b'{' as u16,
            b'"' as u16,
            b'm' as u16,
            b's' as u16,
            b'g' as u16,
            b'"' as u16,
            b':' as u16,
            b'"' as u16,
            b'H' as u16,
            b'e' as u16,
            b'l' as u16,
            b'l' as u16,
            b'o' as u16,
            b',' as u16,
            b' ' as u16,
            0xd83c,
            0xdf0e,
            b'.' as u16,
            b'"' as u16,
            b',' as u16,
            b'"' as u16,
            b'l' as u16,
            b's' as u16,
            b't' as u16,
            b'"' as u16,
            b':' as u16,
            b'[' as u16,
            b'1' as u16,
            b',' as u16,
            b'2' as u16,
            b',' as u16,
            b'3' as u16,
            b']' as u16,
            b'}' as u16,
        ])));
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let status = convert_json_to_cbor_u16(span::<u16, *const u16>::from_r_vector(&raw mut json16), &raw mut cbor);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_3.p(), {
                    status_is_ok(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t_3.p());
                    let a = t_3.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(string, roundtrip_json = string::new());
        let status = convert_cbor_to_json_string(span_from_vector::<u8>(&raw const cbor), &raw mut roundtrip_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_3.p(), {
                    status_is_ok(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::scoped!(
            string,
            json = string::with_s(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            expected_json = string::with_first_i8::<__wrap_iter<*mut i8>, ()>(
                string::begin_mut(&raw mut json),
                string::end_mut(&raw mut json),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_3::<string, i8, CharTraitsI8, ()>(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                &raw const expected_json,
                &raw const roundtrip_json,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConvertJSONToCBORTest::<string>::destroy(this as *mut ConvertJSONToCBORTest<string>);
    }
}

impl ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::construct(
            this as *mut ConvertJSONToCBORTest<vector<u8, allocator<u8>>>,
        );
        (*this).base.base.vptr = rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u16, allocator<u16>>, json16 = vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[
            b'{' as u16,
            b'"' as u16,
            b'm' as u16,
            b's' as u16,
            b'g' as u16,
            b'"' as u16,
            b':' as u16,
            b'"' as u16,
            b'H' as u16,
            b'e' as u16,
            b'l' as u16,
            b'l' as u16,
            b'o' as u16,
            b',' as u16,
            b' ' as u16,
            0xd83c,
            0xdf0e,
            b'.' as u16,
            b'"' as u16,
            b',' as u16,
            b'"' as u16,
            b'l' as u16,
            b's' as u16,
            b't' as u16,
            b'"' as u16,
            b':' as u16,
            b'[' as u16,
            b'1' as u16,
            b',' as u16,
            b'2' as u16,
            b',' as u16,
            b'3' as u16,
            b']' as u16,
            b'}' as u16,
        ])));
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let status = convert_json_to_cbor_u16(span::<u16, *const u16>::from_r_vector(&raw mut json16), &raw mut cbor);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_3.p(), {
                    status_is_ok(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t_3.p());
                    let a = t_3.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(vector<u8, allocator<u8>>, roundtrip_json = vector::<u8, allocator<u8>>::new());
        let status = convert_cbor_to_json(span_from_vector::<u8>(&raw const cbor), &raw mut roundtrip_json);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, Matcher<Status>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_3.p(), {
                    status_is_ok(t_2.p());
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"status".as_ptr(),
                    &raw const status,
                );
            }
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::scoped!(
            string,
            json = string::with_s(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(vector<u8, allocator<u8>>, expected_json = vector::<u8, allocator<u8>>::with_first_first_i8(string::begin_mut(&raw mut json), string::end_mut(&raw mut json)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_vector(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                &raw const expected_json,
                &raw const roundtrip_json,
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
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::destroy(
            this as *mut ConvertJSONToCBORTest<vector<u8, allocator<u8>>>,
        );
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json16_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesI8CharTraits>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>>,
            ConvertJSONToCBORTestRoundTripValidJson16Test<string>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 733);
                t_2.live()
            },
            c"ConvertJSONToCBORTest".as_ptr(),
            c"RoundTripValidJson16".as_ptr(),
            0,
            {
                generate_names::<vector<u8, allocator<u8>>, string>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJson16TestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16TestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16TestVtable::<string> {
        destroy: ConvertJSONToCBORTestRoundTripValidJson16Test::<string>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJson16Test::<string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJson16Test::<string>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16TestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16TestVtable::<vector<u8, allocator<u8>>> {
        destroy: ConvertJSONToCBORTestRoundTripValidJson16Test::<vector<u8, allocator<u8>>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJson16Test::<vector<u8, allocator<u8>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJson16Test::<vector<u8, allocator<u8>>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));
