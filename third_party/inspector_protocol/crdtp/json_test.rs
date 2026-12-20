// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_test.cc

use crate::lib::array::ArrayString7;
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
    UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest, UniquePtrParserHandler, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU16Allocator, VectorU16VectorAllocator, VectorWasmType};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesString;
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_cbor_to_json_string, convert_json_to_cbor, convert_json_to_cbor_u16,
    new_json_encoder_string, parse_json, parse_json_u16,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandlerVtable};
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::{utf16_to_utf8, utf8_to_utf16};

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

pub unsafe fn write_utf8_as_utf16(writer: *mut ParserHandler, utf8: *const basic_string<i8>) {
    {
        rt::temp!(t, VectorU16Allocator);
        ((**(writer as *const *const ParserHandlerVtable)).handle_string16)(
            writer,
            span_from_vector::<u16>({
                utf8_to_utf16(t.p(), span_from_string(utf8));
                t.live()
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderOverlongEncodingsTest {
    pub base: Test,
}

impl JsonEncoderOverlongEncodingsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        // We encode 0x7f, which is the DEL ascii character, as a 4 byte UTF8
        // sequence. This is called an overlong encoding, because only 1 byte
        // is needed to represent 0x7f as UTF8.
        rt::object!(
            chars = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[
                    /* Starts 4 byte utf8 sequence */ 0xf0u8, /* continuation byte */ 0x80,
                    /* continuation byte w/ payload bit 7 set to 1. */ 0x81,
                    /* continuation byte w/ payload bits 0-6 set to 11111. */ 0xbf
                ] as *const [u8; 4] as *const u8,
                __size: 4
            })
        );
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string8)(object, span_from_vector::<u8>(chars));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 3], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderOverlongEncodingsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OverlongEncodings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                34,
            ),
            UniquePtrJsonEncoderOverlongEncodingsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderOverlongEncodingsTest>>(
                    TestFactoryImplVtable::<JsonEncoderOverlongEncodingsTest>::new_json_encoder_overlong_encodings_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderOverlongEncodingsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_OVERLONG_ENCODINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        // |world| encodes the globe as a 4 byte UTF8 sequence. So, naturally, it'll
        // have a start byte, followed by three continuation bytes.
        rt::object!(
            basic_string<i8>,
            world = <basic_string<i8>>::construct_with_s(c"🌎".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"world.size()".as_ptr(),
                &4,
                &<basic_string<i8>>::size(world),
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
                &(*<basic_string<i8>>::index_mut(world, 1) as i32 & 0xc0),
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
                &(*<basic_string<i8>>::index_mut(world, 2) as i32 & 0xc0),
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
                &(*<basic_string<i8>>::index_mut(world, 3) as i32 & 0xc0),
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
        rt::scoped!(VectorWasmType, chars = VectorWasmType::new());
        VectorWasmType::push_back_move_move_4(&raw mut chars, *<basic_string<i8>>::index_mut(world, 0) as u8);
        VectorWasmType::push_back_move_move_4(&raw mut chars, *<basic_string<i8>>::index_mut(world, 1) as u8);
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'!');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'?');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'H');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'e');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'l');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'l');
        VectorWasmType::push_back_move_move_4(&raw mut chars, b'o');
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string8)(
            object,
            span_from_vector::<u8>(&raw const chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 8], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"Hello\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"Hello\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderNotAContinuationByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NotAContinuationByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                52,
            ),
            UniquePtrJsonEncoderNotAContinuationByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderNotAContinuationByteTest>>(TestFactoryImplVtable::<JsonEncoderNotAContinuationByteTest>::new_json_encoder_not_a_continuation_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderNotAContinuationByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            chars = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'a' as u16, 0xd800, b'b' as u16, 0xdada, b'c' as u16, 0xdbff, b'd' as u16]
                    as *const [u16; 7] as *const u16,
                __size: 7
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string16)(
            object,
            span::<u16, *const u16>::from_r_vector_ref(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 25], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\ud800b\\\\udadac\\\\udbffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\\ud800b\\udadac\\udbffd\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EscapesLoneHighSurrogates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                84,
            ),
            UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderEscapesLoneHighSurrogatesTest>>(TestFactoryImplVtable::<JsonEncoderEscapesLoneHighSurrogatesTest>::new_json_encoder_escapes_lone_high_surrogates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderEscapesLoneHighSurrogatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            chars = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'a' as u16, 0xdc00, b'b' as u16, 0xdede, b'c' as u16, 0xdfff, b'd' as u16]
                    as *const [u16; 7] as *const u16,
                __size: 7
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string16)(
            object,
            span::<u16, *const u16>::from_r_vector_ref(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 25], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"a\\\\udc00b\\\\udedec\\\\udfffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\\udc00b\\udedec\\udfffd\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EscapesLoneLowSurrogates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                97,
            ),
            UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderEscapesLoneLowSurrogatesTest>>(TestFactoryImplVtable::<JsonEncoderEscapesLoneLowSurrogatesTest>::new_json_encoder_escapes_lone_low_surrogates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderEscapesLoneLowSurrogatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            chars = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'a' as u16, b'b' as u16, b'c' as u16, 0xffff, b'd' as u16] as *const [u16; 5] as *const u16,
                __size: 5
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string16)(
            object,
            span::<u16, *const u16>::from_r_vector_ref(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"abc\\\\uffffd\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"abc\\uffffd\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderEscapesFFFFTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EscapesFFFF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                110,
            ),
            UniquePtrJsonEncoderEscapesFFFFTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderEscapesFFFFTest>>(
                    TestFactoryImplVtable::<JsonEncoderEscapesFFFFTest>::new_json_encoder_escapes_ffff_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderEscapesFFFFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_ESCAPES_FFFF_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            chars = VectorWasmType::construct_from_initializer_list_initializer_list_2(initializer_list::<u8> {
                __begin: &[b'a', 0x7f, b'b'] as *const [u8; 3] as *const u8,
                __size: 3
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string8)(
            object,
            span::<u8, *const u8>::from_r_vector_ref(chars),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 6], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\x7fb\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderPasses0x7FString8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Passes0x7FString8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                121,
            ),
            UniquePtrJsonEncoderPasses0x7FString8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderPasses0x7FString8Test>>(TestFactoryImplVtable::<JsonEncoderPasses0x7FString8Test>::new_json_encoder_passes0x7_f_string8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderPasses0x7FString8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_PASSES0X7_F_STRING8_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            chars16 = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[b'a' as u16, 0x7f, b'b' as u16] as *const [u16; 3] as *const u16,
                __size: 3
            })
        );
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_string16)(
            object,
            span::<u16, *const u16>::from_r_vector_ref(chars16),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 6], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\\\"a\\x7f\" \"b\\\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"\"a\x7fb\"\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderPasses0x7FString16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Passes0x7FString16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                133,
            ),
            UniquePtrJsonEncoderPasses0x7FString16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderPasses0x7FString16Test>>(TestFactoryImplVtable::<JsonEncoderPasses0x7FString16Test>::new_json_encoder_passes0x7_f_string16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderPasses0x7FString16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_PASSES0X7_F_STRING16_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_array_begin)(object); // This emits [, which starts an array.
        {
            // 🌎 takes four bytes to encode in UTF-8. We test with the first three;
            // This means we're trying to emit a string that consists solely of an
            // incomplete UTF-8 sequence. So the string in the JSON output is empty.
            rt::object!(
                basic_string<i8>,
                world_utf8 = <basic_string<i8>>::construct_with_s(c"🌎".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"world_utf8.size()".as_ptr(),
                    &4,
                    &<basic_string<i8>>::size(world_utf8),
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
            rt::object!(
                chars = VectorWasmType::construct_with_first_first_i8(
                    <basic_string<i8>>::begin(world_utf8),
                    <basic_string<i8>>::begin(world_utf8).add(3)
                )
            );
            let object_2 = writer.arrow();
            ((**(object_2 as *const *const ParserHandlerVtable)).handle_string8)(
                object_2,
                span_from_vector::<u8>(chars),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 4], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"[\"\"\0"),
                    out,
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
            rt::object!(
                basic_string<i8>,
                msg = <basic_string<i8>>::construct_with_s(c"Hello, \xf0\x9f\x8c".as_ptr(), rt::zeroed!(allocator<i8>))
            );
            rt::object!(
                chars = VectorWasmType::construct_with_first_first_i8(
                    <basic_string<i8>>::begin(msg),
                    <basic_string<i8>>::end(msg)
                )
            );
            let object_2 = writer.arrow();
            ((**(object_2 as *const *const ParserHandlerVtable)).handle_string8)(
                object_2,
                span_from_vector::<u8>(chars),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 14], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"[\\\"\\\",\\\"Hello, \\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"[\"\",\"Hello, \"\0"),
                    out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonEncoderIncompleteUtf8SequenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonEncoder".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncompleteUtf8Sequence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                145,
            ),
            UniquePtrJsonEncoderIncompleteUtf8SequenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonEncoderIncompleteUtf8SequenceTest>>(TestFactoryImplVtable::<JsonEncoderIncompleteUtf8SequenceTest>::new_json_encoder_incomplete_utf8_sequence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonEncoderIncompleteUtf8SequenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_map_begin)(object);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"msg1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        rt::object!(
            basic_string<i8>,
            key = <basic_string<i8>>::construct_with_s(c"msg1-as-utf8".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            basic_string<i8>,
            value = <basic_string<i8>>::construct_with_s(c"Hello, 🌎.".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let object_2 = writer.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_string8)(object_2, span_from_string(key));
        let object_3 = writer.arrow();
        ((**(object_3 as *const *const ParserHandlerVtable)).handle_string8)(object_3, span_from_string(value));
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"msg2".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"\\\x08\r\n\t\x0c\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"nested".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_4 = writer.arrow();
        ((**(object_4 as *const *const ParserHandlerVtable)).handle_map_begin)(object_4);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"double".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_5 = writer.arrow();
        ((**(object_5 as *const *const ParserHandlerVtable)).handle_double)(object_5, 3.1415);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"int".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_6 = writer.arrow();
        ((**(object_6 as *const *const ParserHandlerVtable)).handle_int32)(object_6, -42);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"bool".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_7 = writer.arrow();
        ((**(object_7 as *const *const ParserHandlerVtable)).handle_bool)(object_7, false);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"null".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_8 = writer.arrow();
        ((**(object_8 as *const *const ParserHandlerVtable)).handle_null)(object_8);
        let object_9 = writer.arrow();
        ((**(object_9 as *const *const ParserHandlerVtable)).handle_map_end)(object_9);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"array".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_10 = writer.arrow();
        ((**(object_10 as *const *const ParserHandlerVtable)).handle_array_begin)(object_10);
        let object_11 = writer.arrow();
        ((**(object_11 as *const *const ParserHandlerVtable)).handle_int32)(object_11, 1);
        let object_12 = writer.arrow();
        ((**(object_12 as *const *const ParserHandlerVtable)).handle_int32)(object_12, 2);
        let object_13 = writer.arrow();
        ((**(object_13 as *const *const ParserHandlerVtable)).handle_int32)(object_13, 3);
        let object_14 = writer.arrow();
        ((**(object_14 as *const *const ParserHandlerVtable)).handle_array_end)(object_14);
        let object_15 = writer.arrow();
        ((**(object_15 as *const *const ParserHandlerVtable)).handle_map_end)(object_15);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 172], basic_string<i8>>(&raw mut gtest_ar, c"\"{\\\"msg1\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg1-as-utf8\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg2\\\":\\\"\\\\\\\\\\\\b\\\\r\\\\n\\\\t\\\\f\\\\\\\"\\\",\" \"\\\"nested\\\":{\\\"double\\\":3.1415,\\\"int\\\":-42,\" \"\\\"bool\\\":false,\\\"null\\\":null},\\\"array\\\":[1,2,3]}\"".as_ptr(), c"out".as_ptr(), rt::literal(b"{\"msg1\":\"Hello, \\ud83c\\udf0e.\",\"msg1-as-utf8\":\"Hello, \\ud83c\\udf0e.\",\"msg2\":\"\\\\\\b\\r\\n\\t\\f\\\"\",\"nested\":{\"double\":3.1415,\"int\":-42,\"bool\":false,\"null\":null},\"array\":[1,2,3]}\0"), out);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestHelloWorldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HelloWorld".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                170,
            ),
            UniquePtrJsonStdStringWriterTestHelloWorldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestHelloWorldTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestHelloWorldTest>::new_json_std_string_writer_test_hello_world_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestHelloWorldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_map_begin)(object);
        let object_2 = writer.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_string8)(
            object_2,
            span_from(c"Number.MIN_SAFE_INTEGER".as_ptr()),
        );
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
        let object_3 = writer.arrow();
        ((**(object_3 as *const *const ParserHandlerVtable)).handle_double)(object_3, -9007199254740991.0); // Note handle_double here.
        let object_4 = writer.arrow();
        ((**(object_4 as *const *const ParserHandlerVtable)).handle_string8)(
            object_4,
            span_from(c"Number.MAX_SAFE_INTEGER".as_ptr()),
        );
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
        let object_5 = writer.arrow();
        ((**(object_5 as *const *const ParserHandlerVtable)).handle_double)(object_5, 9007199254740991.0); // Note handle_double here.
        let object_6 = writer.arrow();
        ((**(object_6 as *const *const ParserHandlerVtable)).handle_map_end)(object_6);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 89], basic_string<i8>>(&raw mut gtest_ar, c"\"{\\\"Number.MIN_SAFE_INTEGER\\\":-9007199254740991,\" \"\\\"Number.MAX_SAFE_INTEGER\\\":9007199254740991}\"".as_ptr(), c"out".as_ptr(), rt::literal(b"{\"Number.MIN_SAFE_INTEGER\":-9007199254740991,\"Number.MAX_SAFE_INTEGER\":9007199254740991}\0"), out);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ScalarsAreRenderedAsInt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                211,
            ),
            UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestScalarsAreRenderedAsIntTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestScalarsAreRenderedAsIntTest>::new_json_std_string_writer_test_scalars_are_rendered_as_int_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_map_begin)(object);
        let object_2 = writer.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_string8)(object_2, span_from(c"Infinity".as_ptr()));
        let object_3 = writer.arrow();
        ((**(object_3 as *const *const ParserHandlerVtable)).handle_double)(object_3, f64::INFINITY);
        let object_4 = writer.arrow();
        ((**(object_4 as *const *const ParserHandlerVtable)).handle_string8)(
            object_4,
            span_from(c"-Infinity".as_ptr()),
        );
        let object_5 = writer.arrow();
        ((**(object_5 as *const *const ParserHandlerVtable)).handle_double)(object_5, -f64::INFINITY);
        let object_6 = writer.arrow();
        ((**(object_6 as *const *const ParserHandlerVtable)).handle_string8)(object_6, span_from(c"NaN".as_ptr()));
        let object_7 = writer.arrow();
        ((**(object_7 as *const *const ParserHandlerVtable)).handle_double)(object_7, f64::NAN);
        let object_8 = writer.arrow();
        ((**(object_8 as *const *const ParserHandlerVtable)).handle_map_end)(object_8);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 46], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"Infinity\\\":null,\\\"-Infinity\\\":null,\\\"NaN\\\":null}\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"{\"Infinity\":null,\"-Infinity\":null,\"NaN\":null}\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RepresentingNonFiniteValuesAsNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                237,
            ),
            UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest>::new_json_std_string_writer_test_representing_non_finite_values_as_null_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
            {
                let mut t = rt::room!([u8; 3]);
                rt::temp!(t_2, VectorWasmType);
                let object = writer.arrow();
                ((**(object as *const *const ParserHandlerVtable)).handle_binary)(
                    object,
                    span_from_vector::<u8>({
                        VectorWasmType::construct_from_initializer_list_initializer_list_2(
                            t_2.p(),
                            initializer_list::<u8> {
                                __begin: {
                                    t = [b'M', b'a', b'n'];
                                    &raw const t
                                } as *const u8,
                                __size: 3,
                            },
                        );
                        t_2.live()
                    }),
                );
            }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            264,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWFu\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TWFu\"\0"),
                    out,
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
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
            {
                let mut t = rt::room!([u8; 2]);
                rt::temp!(t_2, VectorWasmType);
                let object = writer.arrow();
                ((**(object as *const *const ParserHandlerVtable)).handle_binary)(
                    object,
                    span_from_vector::<u8>({
                        VectorWasmType::construct_from_initializer_list_initializer_list_2(
                            t_2.p(),
                            initializer_list::<u8> {
                                __begin: {
                                    t = [b'M', b'a'];
                                    &raw const t
                                } as *const u8,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    }),
                );
            }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            272,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"\\\"TWE=\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TWE=\"\0"),
                    out,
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
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
            {
                let mut t = rt::room!([u8; 1]);
                rt::temp!(t_2, VectorWasmType);
                let object = writer.arrow();
                ((**(object as *const *const ParserHandlerVtable)).handle_binary)(
                    object,
                    span_from_vector::<u8>({
                        VectorWasmType::construct_from_initializer_list_initializer_list_2(
                            t_2.p(),
                            initializer_list::<u8> {
                                __begin: {
                                    t = [b'M'];
                                    &raw const t
                                } as *const u8,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    }),
                );
            }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            280,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 7], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"\\\"TQ==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"TQ==\"\0"),
                    out,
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
            rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
            let mut status = Status::new();
            rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
            {
                let mut t = rt::room!([u8; 13]);
                rt::temp!(t_2, VectorWasmType);
                let object = writer.arrow();
                ((**(object as *const *const ParserHandlerVtable)).handle_binary)(
                    object,
                    span_from_vector::<u8>({
                        VectorWasmType::construct_from_initializer_list_initializer_list_2(
                            t_2.p(),
                            initializer_list::<u8> {
                                __begin: {
                                    t = [b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.'];
                                    &raw const t
                                } as *const u8,
                                __size: 13,
                            },
                        );
                        t_2.live()
                    }),
                );
            }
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            289,
                            <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 23], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"\\\"SGVsbG8sIHdvcmxkLg==\\\"\"".as_ptr(),
                    c"out".as_ptr(),
                    rt::literal(b"\"SGVsbG8sIHdvcmxkLg==\"\0"),
                    out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BinaryEncodedAsJsonString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                255,
            ),
            UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestBinaryEncodedAsJsonStringTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestBinaryEncodedAsJsonStringTest>::new_json_std_string_writer_test_binary_encoded_as_json_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_map_begin)(object);
        {
            rt::temp!(t, basic_string<i8>);
            write_utf8_as_utf16(writer.get(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"msg1".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        let object_2 = writer.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_error)(
            object_2,
            Status::with_error(Error::JSON_PARSER_VALUE_EXPECTED, 42),
        );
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
            EqHelper::compare::<[i8; 1], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"out".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestHandlesErrorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HandlesErrors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                294,
            ),
            UniquePtrJsonStdStringWriterTestHandlesErrorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestHandlesErrorsTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestHandlesErrorsTest>::new_json_std_string_writer_test_handles_errors_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestHandlesErrorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, out = <basic_string<i8>>::construct());
        let mut status = Status::new();
        rt::scoped!(UniquePtrParserHandler, writer = new_json_encoder_string(out, &raw mut status));
        let object = writer.arrow();
        ((**(object as *const *const ParserHandlerVtable)).handle_array_begin)(object);
        let object_2 = writer.arrow();
        ((**(object_2 as *const *const ParserHandlerVtable)).handle_double)(object_2, 0.1);
        let object_3 = writer.arrow();
        ((**(object_3 as *const *const ParserHandlerVtable)).handle_double)(object_3, -0.7);
        let object_4 = writer.arrow();
        ((**(object_4 as *const *const ParserHandlerVtable)).handle_array_end)(object_4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 11], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"[0.1,-0.7]\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"[0.1,-0.7]\0"),
                out,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonStdStringWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoubleToString_LeadingZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                307,
            ),
            UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonStdStringWriterTestDoubleToStringLeadingZeroTest>>(TestFactoryImplVtable::<JsonStdStringWriterTestDoubleToStringLeadingZeroTest>::new_json_std_string_writer_test_double_to_string_leading_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
    pub log: basic_ostringstream,
    pub raw_log_string16: VectorU16VectorAllocator,
    pub status: Status,
}

impl Log {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const LOG_VTABLE.0.0.slots as *const rt::Table;
        basic_ostringstream::construct(&raw mut (*this).log);
        (*this).raw_log_string16 = VectorU16VectorAllocator::new();
        (*this).status = Status::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const LOG_VTABLE.0.0.slots as *const rt::Table;
        VectorU16VectorAllocator::destroy_2(&raw mut (*this).raw_log_string16);
        basic_ostringstream::destroy(&raw mut (*this).log);
        ParserHandler::destroy(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut basic_ostream, c"map begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut basic_ostream, c"map end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut basic_ostream, c"array begin\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut basic_ostream, c"array end\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(&raw mut (*this).log as *mut basic_ostream, c"string8: ".as_ptr()), {
                    <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                        t.p(),
                        chars.begin(),
                        chars.end(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        VectorU16VectorAllocator::emplace_back_25::<
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
            __wrap_iter<*const u16>,
        >(&raw mut (*this).raw_log_string16, &mut chars.begin(), &mut chars.end());
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(&raw mut (*this).log as *mut basic_ostream, c"string16: ".as_ptr()), {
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
            basic_ostream::shl_f64(print_str(&raw mut (*this).log as *mut basic_ostream, c"double: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        print_str(
            basic_ostream::shl_i32(print_str(&raw mut (*this).log as *mut basic_ostream, c"int: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        print_str(
            basic_ostream::shl_bool(print_str(&raw mut (*this).log as *mut basic_ostream, c"bool: ".as_ptr()), value),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) {
        print_str(&raw mut (*this).log as *mut basic_ostream, c"null\n".as_ptr());
    }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, status: Status) { (*this).status = status; }

    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).status.ok() {
            basic_ostringstream::str(ret, &raw const (*this).log);
        } else {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }

    #[inline]
    pub unsafe fn raw_log_string16(ret: *mut VectorU16VectorAllocator, this: *const Self) {
        VectorU16VectorAllocator::construct_copy_vector_vector(ret, &raw const (*this).raw_log_string16);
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
        (*this).base.vptr = &raw const JSON_PARSER_TEST_VTABLE.0.0.slots as *const rt::Table;
        Log::construct(&raw mut (*this).log);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JSON_PARSER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"{\"foo\": 42}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        382,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 41], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestSimpleDictionaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                379,
            ),
            UniquePtrJsonParserTestSimpleDictionaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestSimpleDictionaryTest>>(TestFactoryImplVtable::<JsonParserTestSimpleDictionaryTest>::new_json_parser_test_simple_dictionary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestSimpleDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"{\"foo\": \"a\x7f\"}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        398,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 46], basic_string<i8>>(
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
        rt::object!(VectorU16Allocator, utf16 = utf8_to_utf16(span_from_string(json)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare_string_basic_string(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"UTF16ToUTF8(SpanFrom(utf16))".as_ptr(),
                    json,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUsAsciiDelCornerCaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UsAsciiDelCornerCase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    391,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                391,
            ),
            UniquePtrJsonParserTestUsAsciiDelCornerCaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUsAsciiDelCornerCaseTest>>(TestFactoryImplVtable::<JsonParserTestUsAsciiDelCornerCaseTest>::new_json_parser_test_us_ascii_del_corner_case_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUsAsciiDelCornerCaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"\n  {\n\"msg\"\n: \x0b\"Hello, world.\"\t\r}\t".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 57], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestWhitespaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Whitespace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                414,
            ),
            UniquePtrJsonParserTestWhitespaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestWhitespaceTest>>(
                    TestFactoryImplVtable::<JsonParserTestWhitespaceTest>::new_json_parser_test_whitespace_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestWhitespaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JSON_PARSER_TEST_WHITESPACE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"foo\": {\"bar\": {\"baz\": 1}, \"bar2\": 2}}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        429,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 126], basic_string<i8>>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: bar\\n\" \"map begin\\n\" \"string16: baz\\n\" \"int: 1\\n\" \"map end\\n\" \"string16: bar2\\n\" \"int: 2\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: bar\nmap begin\nstring16: baz\nint: 1\nmap end\nstring16: bar2\nint: 2\nmap end\nmap end\n\0"), {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestNestedDictionaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                426,
            ),
            UniquePtrJsonParserTestNestedDictionaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestNestedDictionaryTest>>(TestFactoryImplVtable::<JsonParserTestNestedDictionaryTest>::new_json_parser_test_nested_dictionary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestNestedDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"foo\": 3.1415, \"bar\": 31415e-4}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        449,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 77], basic_string<i8>>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"double: 3.1415\\n\" \"string16: bar\\n\" \"double: 3.1415\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\ndouble: 3.1415\nstring16: bar\ndouble: 3.1415\nmap end\n\0"), {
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
    *JSON_PARSER_TEST_DOUBLES_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrJsonParserTestDoublesTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Doubles".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        446,
                    );
                    t_2.live()
                },
                get_type_id_json_parser_test(),
                SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    446,
                ),
                SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    446,
                ),
                UniquePtrJsonParserTestDoublesTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestDoublesTest>>(
                        TestFactoryImplVtable::<JsonParserTestDoublesTest>::new_json_parser_test_doubles_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTestDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JSON_PARSER_TEST_DOUBLES_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"msg\": \"Hello, \\uD83C\\uDF0E.\"}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        464,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 56], basic_string<i8>>(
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
    *JSON_PARSER_TEST_UNICODE_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrJsonParserTestUnicodeTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Unicode".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        460,
                    );
                    t_2.live()
                },
                get_type_id_json_parser_test(),
                SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    460,
                ),
                SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    460,
                ),
                UniquePtrJsonParserTestUnicodeTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnicodeTest>>(
                        TestFactoryImplVtable::<JsonParserTestUnicodeTest>::new_json_parser_test_unicode_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JsonParserTestUnicodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JSON_PARSER_TEST_UNICODE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            VectorU16Allocator,
            json = utf8_to_utf16(span_from(c"{\"space\": \"🌎 \\uD83C\\uDF19.\"}".as_ptr()))
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 56], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnicodeParseUtf16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unicode_ParseUtf16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                473,
            ),
            UniquePtrJsonParserTestUnicodeParseUtf16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnicodeParseUtf16Test>>(TestFactoryImplVtable::<JsonParserTestUnicodeParseUtf16Test>::new_json_parser_test_unicode_parse_utf16_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnicodeParseUtf16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"escape\": \"\xef\xbf\xbf or \\uffff\"}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        499,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 57], basic_string<i8>>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escape\\n\" \"string16: \\xEF\\xBF\\xBF or \\xEF\\xBF\\xBF\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: escape\nstring16: \xef\xbf\xbf or \xef\xbf\xbf\nmap end\n\0"), {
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
                rt::temp!(t, VectorU16VectorAllocator);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"log_.raw_log_string16().size()".as_ptr(),
                    &2,
                    &VectorU16VectorAllocator::size({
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
        rt::object!(
            expected = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[0xffffu16, b' ' as u16, b'o' as u16, b'r' as u16, b' ' as u16, 0xffff] as *const [u16; 6]
                    as *const u16,
                __size: 6
            })
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorU16VectorAllocator);
                EqHelper::compare::<VectorU16Allocator, VectorU16Allocator>(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"log_.raw_log_string16()[1]".as_ptr(),
                    expected,
                    VectorU16VectorAllocator::index(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unicode_ParseUtf16_SingleEscapeUpToFFFF".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    491,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                491,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                491,
            ),
            UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>>(TestFactoryImplVtable::<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>::new_json_parser_test_unicode_parse_utf16_single_escape_up_to_ffff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"escapes\": \"\\uD83C\\uDF19\",\"2 byte\":\"гласность\",\"3 byte\":\"屋\",\"4 byte\":\"🌎\"}"
                    .as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 161], basic_string<i8>>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: escapes\\n\" \"string16: 🌙\\n\" \"string16: 2 byte\\n\" \"string16: гласность\\n\" \"string16: 3 byte\\n\" \"string16: 屋\\n\" \"string16: 4 byte\\n\" \"string16: 🌎\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), c"map begin\nstring16: escapes\nstring16: 🌙\nstring16: 2 byte\nstring16: гласность\nstring16: 3 byte\nstring16: 屋\nstring16: 4 byte\nstring16: 🌎\nmap end\n".as_ptr() as *const [i8; 161], {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnicodeParseUtf8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unicode_ParseUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                516,
            ),
            UniquePtrJsonParserTestUnicodeParseUtf8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnicodeParseUtf8Test>>(TestFactoryImplVtable::<JsonParserTestUnicodeParseUtf8Test>::new_json_parser_test_unicode_parse_utf8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnicodeParseUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"{\"foo\": 3.1415} junk".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let junk_idx = <basic_string<i8>>::find_str(json, c"junk".as_ptr(), 0);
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
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnprocessedInputRemainsError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                548,
            ),
            UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnprocessedInputRemainsErrorTest>>(TestFactoryImplVtable::<JsonParserTestUnprocessedInputRemainsErrorTest>::new_json_parser_test_unprocessed_input_remains_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnprocessedInputRemainsErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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

pub unsafe fn make_nested_json(ret: *mut basic_string<i8>, depth: i32) {
    <basic_string<i8>>::construct(ret);
    let _json = rt::guard(ret);
    for _ in 0..depth {
        <basic_string<i8>>::add_assign_2(ret, c"{\"foo\":".as_ptr());
    }
    <basic_string<i8>>::add_assign_2(ret, c"42".as_ptr());
    for _ in 0..depth {
        <basic_string<i8>>::add_assign_2(ret, c"}".as_ptr());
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
        rt::object!(basic_string<i8>, json_3 = make_nested_json(3));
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        574,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 105], basic_string<i8>>(&raw mut gtest_ar, c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\" \"map end\\n\" \"map end\\n\"".as_ptr(), c"log_.str()".as_ptr(), rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: foo\nmap begin\nstring16: foo\nint: 42\nmap end\nmap end\nmap end\n\0"), {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLimitExceededError_BelowLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                569,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestStackLimitExceededErrorBelowLimitTest>>(TestFactoryImplVtable::<JsonParserTestStackLimitExceededErrorBelowLimitTest>::new_json_parser_test_stack_limit_exceeded_error_below_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorBelowLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::object!(basic_string<i8>, json_limit = make_nested_json(300));
        parse_json(
            span::<u8, *const u8>::with_first(
                <basic_string<i8>>::data_mut(json_limit) as *const u8,
                <basic_string<i8>>::size(json_limit),
            ),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLimitExceededError_AtLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                589,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestStackLimitExceededErrorAtLimitTest>>(TestFactoryImplVtable::<JsonParserTestStackLimitExceededErrorAtLimitTest>::new_json_parser_test_stack_limit_exceeded_error_at_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorAtLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(basic_string<i8>, exceeded = make_nested_json(301));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLimitExceededError_AboveLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                598,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestStackLimitExceededErrorAboveLimitTest>>(TestFactoryImplVtable::<JsonParserTestStackLimitExceededErrorAboveLimitTest>::new_json_parser_test_stack_limit_exceeded_error_above_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorAboveLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::object!(basic_string<i8>, far_out = make_nested_json(320));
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackLimitExceededError_WayAboveLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    606,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                606,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                606,
            ),
            UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestStackLimitExceededErrorWayAboveLimitTest>>(TestFactoryImplVtable::<JsonParserTestStackLimitExceededErrorWayAboveLimitTest>::new_json_parser_test_stack_limit_exceeded_error_way_above_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestNoInputErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoInputError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    614,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                614,
            ),
            UniquePtrJsonParserTestNoInputErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestNoInputErrorTest>>(
                    TestFactoryImplVtable::<JsonParserTestNoInputErrorTest>::new_json_parser_test_no_input_error_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestNoInputErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr = &raw const JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"|".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestInvalidTokenErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidTokenError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    621,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                621,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                621,
            ),
            UniquePtrJsonParserTestInvalidTokenErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestInvalidTokenErrorTest>>(TestFactoryImplVtable::<JsonParserTestInvalidTokenErrorTest>::new_json_parser_test_invalid_token_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestInvalidTokenErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"1E9223372036854775807".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestInvalidNumberErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidNumberError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    628,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                628,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                628,
            ),
            UniquePtrJsonParserTestInvalidNumberErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestInvalidNumberErrorTest>>(TestFactoryImplVtable::<JsonParserTestInvalidNumberErrorTest>::new_json_parser_test_invalid_number_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestInvalidNumberErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"\"foo\\x22\"".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestInvalidStringErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidStringError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    636,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                636,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                636,
            ),
            UniquePtrJsonParserTestInvalidStringErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestInvalidStringErrorTest>>(TestFactoryImplVtable::<JsonParserTestInvalidStringErrorTest>::new_json_parser_test_invalid_string_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestInvalidStringErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"[1,2,]".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnexpectedArrayEndErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnexpectedArrayEndError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                644,
            ),
            UniquePtrJsonParserTestUnexpectedArrayEndErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnexpectedArrayEndErrorTest>>(TestFactoryImplVtable::<JsonParserTestUnexpectedArrayEndErrorTest>::new_json_parser_test_unexpected_array_end_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnexpectedArrayEndErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"[1,2 2".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CommaOrArrayEndExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                652,
            ),
            UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestCommaOrArrayEndExpectedErrorTest>>(TestFactoryImplVtable::<JsonParserTestCommaOrArrayEndExpectedErrorTest>::new_json_parser_test_comma_or_array_end_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestCommaOrArrayEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"foo\": 3.1415, \"bar: 31415e-4}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestStringLiteralExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringLiteralExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    660,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                660,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                660,
            ),
            UniquePtrJsonParserTestStringLiteralExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestStringLiteralExpectedErrorTest>>(TestFactoryImplVtable::<JsonParserTestStringLiteralExpectedErrorTest>::new_json_parser_test_string_literal_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestStringLiteralExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"{\"foo\", 42}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestColonExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ColonExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    669,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                669,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                669,
            ),
            UniquePtrJsonParserTestColonExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestColonExpectedErrorTest>>(TestFactoryImplVtable::<JsonParserTestColonExpectedErrorTest>::new_json_parser_test_colon_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestColonExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"{\"foo\": 42, }".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestUnexpectedMapEndErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnexpectedMapEndError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    676,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                676,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                676,
            ),
            UniquePtrJsonParserTestUnexpectedMapEndErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestUnexpectedMapEndErrorTest>>(TestFactoryImplVtable::<JsonParserTestUnexpectedMapEndErrorTest>::new_json_parser_test_unexpected_map_end_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestUnexpectedMapEndErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"foo\": 3.1415: \"bar\": 0}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CommaOrMapEndExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    684,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                684,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                684,
            ),
            UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestCommaOrMapEndExpectedErrorTest>>(TestFactoryImplVtable::<JsonParserTestCommaOrMapEndExpectedErrorTest>::new_json_parser_test_comma_or_map_end_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestCommaOrMapEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json), &raw mut (*this).base.log as *mut ParserHandler);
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 1], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJsonParserTestValueExpectedErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JsonParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValueExpectedError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    693,
                );
                t_2.live()
            },
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                693,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                693,
            ),
            UniquePtrJsonParserTestValueExpectedErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JsonParserTestValueExpectedErrorTest>>(TestFactoryImplVtable::<JsonParserTestValueExpectedErrorTest>::new_json_parser_test_value_expected_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JsonParserTestValueExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        JsonParserTest::construct(this as *mut JsonParserTest);
        (*this).base.base.vptr =
            &raw const JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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

impl ConvertJSONToCBORTest<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl ConvertJSONToCBORTest<VectorWasmType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTest_2<T> {
    pub destroy: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub delete: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub set_up: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub tear_down: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub test_body: unsafe fn(*mut ConvertJSONToCBORTest<T>),
    pub setup: unsafe fn(*mut ConvertJSONToCBORTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE: rt::Const<
    (rt::VTable<ConvertJSONToCBORTest_2<basic_string<i8>>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTest_2::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTest::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTest::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE: rt::Const<(rt::VTable<ConvertJSONToCBORTest_2<VectorWasmType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertJSONToCBORTest_2::<VectorWasmType> {
            destroy: ConvertJSONToCBORTest::<VectorWasmType>::destroy,
            delete: |p0| unsafe {
                ConvertJSONToCBORTest::<VectorWasmType>::destroy(p0);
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

impl ConvertJSONToCBORTestRoundTripValidJsonTest<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::construct(this as *mut ConvertJSONToCBORTest<basic_string<i8>>);
        (*this).base.base.vptr =
            &raw const CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_STRING_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(jsons, ArrayString7);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*jsons).__elems as *mut basic_string<i8>,
            c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(1),
            c"3.1415".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(2),
            c"false".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(3),
            c"true".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(4),
            c"\"Hello, world.\"".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(5),
            c"[1,2,3]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(6),
            c"[]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(ArrayString7::begin_const(jsons).__i, ArrayString7::end_const(jsons).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    717,
                    json_in
                )
            );
            rt::object!(
                basic_string<i8>,
                json = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                    <basic_string<i8>>::begin_const(json_in),
                    <basic_string<i8>>::end_const(json_in),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
            let status = convert_json_to_cbor(span_from_string(json), &raw mut cbor);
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
            rt::object!(basic_string<i8>, roundtrip_json = <basic_string<i8>>::construct());
            let status = convert_cbor_to_json_string(span_from_vector::<u8>(&raw const cbor), roundtrip_json);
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
                EqHelper::compare_string_basic_string(
                    &raw mut gtest_ar,
                    c"json".as_ptr(),
                    c"roundtrip_json".as_ptr(),
                    json,
                    roundtrip_json,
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
        ConvertJSONToCBORTest::<basic_string<i8>>::destroy(this as *mut ConvertJSONToCBORTest<basic_string<i8>>);
    }
}

impl ConvertJSONToCBORTestRoundTripValidJsonTest<VectorWasmType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<VectorWasmType>::construct(this as *mut ConvertJSONToCBORTest<VectorWasmType>);
        (*this).base.base.vptr =
            &raw const CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(jsons, ArrayString7);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*jsons).__elems as *mut basic_string<i8>,
            c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(1),
            c"3.1415".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(2),
            c"false".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(3),
            c"true".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(4),
            c"\"Hello, world.\"".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(5),
            c"[1,2,3]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut (*jsons).__elems as *mut basic_string<i8>).add(6),
            c"[]".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(ArrayString7::begin_const(jsons).__i, ArrayString7::end_const(jsons).__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                    717,
                    json_in
                )
            );
            rt::object!(
                VectorWasmType,
                json = VectorWasmType::construct_with_first_first_4::<__wrap_iter<*const i8>>(
                    <basic_string<i8>>::begin_const(json_in),
                    <basic_string<i8>>::end_const(json_in)
                )
            );
            rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
            let status = convert_json_to_cbor(span_from_vector::<u8>(json), &raw mut cbor);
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
            rt::scoped!(VectorWasmType, roundtrip_json = VectorWasmType::new());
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
                    json,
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
        ConvertJSONToCBORTest::<VectorWasmType>::destroy(this as *mut ConvertJSONToCBORTest<VectorWasmType>);
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesString>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJsonTest<VectorWasmType>,
            ConvertJSONToCBORTestRoundTripValidJsonTest<basic_string<i8>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    706,
                );
                t_2.live()
            },
            c"ConvertJSONToCBORTest".as_ptr(),
            c"RoundTripValidJson".as_ptr(),
            0,
            {
                generate_names::<VectorWasmType, basic_string<i8>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJsonTest_2<gtest_TypeParam_> {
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
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTest_2<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTest_2::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTestRoundTripValidJsonTest::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJsonTest::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJsonTest::<basic_string<i8>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTest_2<VectorWasmType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTest_2::<VectorWasmType> {
        destroy: ConvertJSONToCBORTestRoundTripValidJsonTest::<VectorWasmType>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJsonTest::<VectorWasmType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJsonTest::<VectorWasmType>::test_body,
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

impl ConvertJSONToCBORTestRoundTripValidJson16Test<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<basic_string<i8>>::construct(this as *mut ConvertJSONToCBORTest<basic_string<i8>>);
        (*this).base.base.vptr =
            &raw const CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_STRING_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            json16 = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[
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
                    0xd83cu16,
                    0xdf0eu16,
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
                ] as *const [u16; 34] as *const u16,
                __size: 34
            })
        );
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        let status = convert_json_to_cbor_u16(span::<u16, *const u16>::from_r_vector_ref(json16), &raw mut cbor);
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
        rt::object!(basic_string<i8>, roundtrip_json = <basic_string<i8>>::construct());
        let status = convert_cbor_to_json_string(span_from_vector::<u8>(&raw const cbor), roundtrip_json);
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            basic_string<i8>,
            expected_json = <basic_string<i8>>::construct_with_first_i8::<__wrap_iter<*mut i8>, ()>(
                <basic_string<i8>>::begin(json),
                <basic_string<i8>>::end(json),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_string_basic_string(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                expected_json,
                roundtrip_json,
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
        ConvertJSONToCBORTest::<basic_string<i8>>::destroy(this as *mut ConvertJSONToCBORTest<basic_string<i8>>);
    }
}

impl ConvertJSONToCBORTestRoundTripValidJson16Test<VectorWasmType> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ConvertJSONToCBORTest::<VectorWasmType>::construct(this as *mut ConvertJSONToCBORTest<VectorWasmType>);
        (*this).base.base.vptr =
            &raw const CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            json16 = VectorU16Allocator::construct_from_initializer_list(initializer_list::<u16> {
                __begin: &[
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
                    0xd83cu16,
                    0xdf0eu16,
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
                ] as *const [u16; 34] as *const u16,
                __size: 34
            })
        );
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        let status = convert_json_to_cbor_u16(span::<u16, *const u16>::from_r_vector_ref(json16), &raw mut cbor);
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
        rt::scoped!(VectorWasmType, roundtrip_json = VectorWasmType::new());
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
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            expected_json = VectorWasmType::construct_with_first_first_i8(
                <basic_string<i8>>::begin(json),
                <basic_string<i8>>::end(json)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u8_vector(
                &raw mut gtest_ar,
                c"expected_json".as_ptr(),
                c"roundtrip_json".as_ptr(),
                expected_json,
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
        ConvertJSONToCBORTest::<VectorWasmType>::destroy(this as *mut ConvertJSONToCBORTest<VectorWasmType>);
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json16_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesString>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJson16Test<VectorWasmType>,
            ConvertJSONToCBORTestRoundTripValidJson16Test<basic_string<i8>>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    733,
                );
                t_2.live()
            },
            c"ConvertJSONToCBORTest".as_ptr(),
            c"RoundTripValidJson16".as_ptr(),
            0,
            {
                generate_names::<VectorWasmType, basic_string<i8>>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJson16Test_2<gtest_TypeParam_> {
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
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16Test_2<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16Test_2::<basic_string<i8>> {
        destroy: ConvertJSONToCBORTestRoundTripValidJson16Test::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJson16Test::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJson16Test::<basic_string<i8>>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16Test_2<VectorWasmType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16Test_2::<VectorWasmType> {
        destroy: ConvertJSONToCBORTestRoundTripValidJson16Test::<VectorWasmType>::destroy,
        delete: |p0| unsafe {
            ConvertJSONToCBORTestRoundTripValidJson16Test::<VectorWasmType>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConvertJSONToCBORTestRoundTripValidJson16Test::<VectorWasmType>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));
