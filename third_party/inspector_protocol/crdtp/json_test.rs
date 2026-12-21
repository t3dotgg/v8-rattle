// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json_test.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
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
use crate::lib::ostream::{print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::vector::{VectorU16Vector, vector};
use crate::src::base::logging::check;
use crate::test_::unittests::copies::lib::string::NPOS_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_json_parser_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, expect_eq_2,
    expect_eq_3, expect_ne_3, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_31, Construct_32, SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesI8CharTraits;
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_cbor_to_json_string, convert_json_to_cbor, convert_json_to_cbor_u16,
    new_json_encoder_string, parse_json, parse_json_u16,
};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::{utf16_to_utf8, utf8_to_utf16};
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

pub unsafe fn write_utf8_as_utf16(writer: Ptr<ParserHandler>, utf8: Ptr<string>) {
    rt::object!(vector<u16, allocator<u16>>, t = utf8_to_utf16(span_from_string(utf8)));
    writer.handle_string16(span_from_vector(t));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonEncoderOverlongEncodingsTest {
    pub base: Test,
}

rt::derives!(JsonEncoderOverlongEncodingsTest, base: Test);

impl JsonEncoderOverlongEncodingsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        // We encode 0x7f, which is the DEL ascii character, as a 4 byte UTF8
        // sequence. This is called an overlong encoding, because only 1 byte
        // is needed to represent 0x7f as UTF8.
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::from_initializer_list(initializer_list::<u8>::of(&[/* Starts 4 byte utf8 sequence */ 0xf0, /* continuation byte */ 0x80, /* continuation byte w/ payload bit 7 set to 1. */ 0x81, /* continuation byte w/ payload bits 0-6 set to 11111. */ 0xbf])));
        writer.handle_string8(span_from_vector(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 3], string, ()>(c"\"\\\"\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    49,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0),
            c"OverlongEncodings".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderOverlongEncodingsTest>(
                    TestFactoryImpl::<JsonEncoderOverlongEncodingsTest>::new_json_encoder_overlong_encodings_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonEncoderOverlongEncodingsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_OVERLONG_ENCODINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderOverlongEncodingsTestVtable {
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
pub struct JsonEncoderNotAContinuationByteTest {
    pub base: Test,
}

rt::derives!(JsonEncoderNotAContinuationByteTest, base: Test);

impl JsonEncoderNotAContinuationByteTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        // |world| encodes the globe as a 4 byte UTF8 sequence. So, naturally, it'll
        // have a start byte, followed by three continuation bytes.
        rt::scoped!(string, world = string::with_value(c"🌎".p(), rt::zeroed!(allocator<i8>)));
        assert_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut world.size()),
            u32,
            usize,
            c"4u",
            c"world.size()",
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            60
        );
        assert_eq!(
            Ptr::to(&mut (*world.index_mut(1) as i32 & 0xc0)),
            Ptr::to(&mut 0x80),
            i32,
            i32,
            c"world[1] & 0xc0",
            c"0x80",
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            61
        );
        assert_eq!(
            Ptr::to(&mut (*world.index_mut(2) as i32 & 0xc0)),
            Ptr::to(&mut 0x80),
            i32,
            i32,
            c"world[2] & 0xc0",
            c"0x80",
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            62
        );
        assert_eq!(
            Ptr::to(&mut (*world.index_mut(3) as i32 & 0xc0)),
            Ptr::to(&mut 0x80),
            i32,
            i32,
            c"world[3] & 0xc0",
            c"0x80",
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            63
        );
        // Now create a corrupted UTF8 string, starting with the first two bytes from
        // |world|, followed by an ASCII message. Upon encountering '!', our decoder
        // will realize that it's not a continuation byte; it'll skip to the end of
        // this UTF8 sequence and continue with the next character. In this case, the
        // 'H', of "Hello".
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::new());
        chars.push_back_move(*world.index_mut(0) as u8);
        chars.push_back_move(*world.index_mut(1) as u8);
        chars.push_back_move(b'!');
        chars.push_back_move(b'?');
        chars.push_back_move(b'H');
        chars.push_back_move(b'e');
        chars.push_back_move(b'l');
        chars.push_back_move(b'l');
        chars.push_back_move(b'o');
        writer.handle_string8(span_from_vector(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 8], string, ()>(c"\"\\\"Hello\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"Hello\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    81,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_not_a_continuation_byte_test_test_info() {
    *JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0), c"NotAContinuationByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 52)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 52), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 52), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderNotAContinuationByteTest>(TestFactoryImpl::<JsonEncoderNotAContinuationByteTest>::new_json_encoder_not_a_continuation_byte_test())).0).release().cast())
    };
}

impl JsonEncoderNotAContinuationByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_NOT_A_CONTINUATION_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderNotAContinuationByteTestVtable {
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
pub struct JsonEncoderEscapesLoneHighSurrogatesTest {
    pub base: Test,
}

rt::derives!(JsonEncoderEscapesLoneHighSurrogatesTest, base: Test);

impl JsonEncoderEscapesLoneHighSurrogatesTest {
    pub unsafe fn test_body(&self) {
        // This tests that the JSON encoder escapes lone high surrogates, i.e.
        // invalid code points in the range from 0xD800 to 0xDBFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::from_initializer_list(initializer_list::of(&[b'a' as u16, 0xd800, b'b' as u16, 0xdada, b'c' as u16, 0xdbff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_string16(span::from_value_vector_ref(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 25], string, ()>(c"\"\\\"a\\\\ud800b\\\\udadac\\\\udbffd\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"a\\ud800b\\udadac\\udbffd\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    94,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_lone_high_surrogates_test_test_info() {
    *JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0), c"EscapesLoneHighSurrogates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 84), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderEscapesLoneHighSurrogatesTest>(TestFactoryImpl::<JsonEncoderEscapesLoneHighSurrogatesTest>::new_json_encoder_escapes_lone_high_surrogates_test())).0).release().cast())
    };
}

impl JsonEncoderEscapesLoneHighSurrogatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_ESCAPES_LONE_HIGH_SURROGATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderEscapesLoneHighSurrogatesTestVtable {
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
pub struct JsonEncoderEscapesLoneLowSurrogatesTest {
    pub base: Test,
}

rt::derives!(JsonEncoderEscapesLoneLowSurrogatesTest, base: Test);

impl JsonEncoderEscapesLoneLowSurrogatesTest {
    pub unsafe fn test_body(&self) {
        // This tests that the JSON encoder escapes lone low surrogates, i.e.
        // invalid code points in the range from 0xDC00 to 0xDFFF. In
        // unescaped form, these cannot be represented in well-formed UTF-8 or
        // UTF-16.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::from_initializer_list(initializer_list::of(&[b'a' as u16, 0xdc00, b'b' as u16, 0xdede, b'c' as u16, 0xdfff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_string16(span::from_value_vector_ref(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 25], string, ()>(c"\"\\\"a\\\\udc00b\\\\udedec\\\\udfffd\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"a\\udc00b\\udedec\\udfffd\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    107,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_lone_low_surrogates_test_test_info() {
    *JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0), c"EscapesLoneLowSurrogates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 97), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderEscapesLoneLowSurrogatesTest>(TestFactoryImpl::<JsonEncoderEscapesLoneLowSurrogatesTest>::new_json_encoder_escapes_lone_low_surrogates_test())).0).release().cast())
    };
}

impl JsonEncoderEscapesLoneLowSurrogatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_ESCAPES_LONE_LOW_SURROGATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderEscapesLoneLowSurrogatesTestVtable {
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
pub struct JsonEncoderEscapesFFFFTest {
    pub base: Test,
}

rt::derives!(JsonEncoderEscapesFFFFTest, base: Test);

impl JsonEncoderEscapesFFFFTest {
    pub unsafe fn test_body(&self) {
        // This tests that the JSON encoder will escape the UTF16 input 0xffff as
        // \uffff; useful to check this since it's an edge case.
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::from_initializer_list(initializer_list::of(&[b'a' as u16, b'b' as u16, b'c' as u16, 0xffff, b'd' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_string16(span::from_value_vector_ref(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"\\\"abc\\\\uffffd\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"abc\\uffffd\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    118,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_ESCAPES_FFFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_escapes_ffff_test_test_info() {
    *JSON_ENCODER_ESCAPES_FFFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0),
            c"EscapesFFFF".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    110,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                110,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderEscapesFFFFTest>(
                    TestFactoryImpl::<JsonEncoderEscapesFFFFTest>::new_json_encoder_escapes_ffff_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonEncoderEscapesFFFFTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_ESCAPES_FFFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: JsonEncoderEscapesFFFFTestVtable {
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
pub struct JsonEncoderPasses0x7FString8Test {
    pub base: Test,
}

rt::derives!(JsonEncoderPasses0x7FString8Test, base: Test);

impl JsonEncoderPasses0x7FString8Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::from_initializer_list(initializer_list::<u8>::of(&[b'a', 0x7f, b'b'])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_string8(span::from_value_vector_ref(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 6], string, ()>(c"\"\\\"a\\x7f\" \"b\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"a\x7fb\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    130,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_PASSES0X7_F_STRING8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_passes0x7_f_string8_test_test_info() {
    *JSON_ENCODER_PASSES0X7_F_STRING8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0),
            c"Passes0x7FString8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                121,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderPasses0x7FString8Test>(
                    TestFactoryImpl::<JsonEncoderPasses0x7FString8Test>::new_json_encoder_passes0x7_f_string8_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonEncoderPasses0x7FString8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_PASSES0X7_F_STRING8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderPasses0x7FString8TestVtable {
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
pub struct JsonEncoderPasses0x7FString16Test {
    pub base: Test,
}

rt::derives!(JsonEncoderPasses0x7FString16Test, base: Test);

impl JsonEncoderPasses0x7FString16Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u16, allocator<u16>>, chars16 = vector::from_initializer_list(initializer_list::of(&[b'a' as u16, 0x7f, b'b' as u16])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_string16(span::from_value_vector_ref(chars16.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 6], string, ()>(c"\"\\\"a\\x7f\" \"b\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"a\x7fb\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    142,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_PASSES0X7_F_STRING16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_passes0x7_f_string16_test_test_info() {
    *JSON_ENCODER_PASSES0X7_F_STRING16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0),
            c"Passes0x7FString16".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    133,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                133,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                133,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderPasses0x7FString16Test>(
                    TestFactoryImpl::<JsonEncoderPasses0x7FString16Test>::new_json_encoder_passes0x7_f_string16_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonEncoderPasses0x7FString16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_PASSES0X7_F_STRING16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderPasses0x7FString16TestVtable {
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
pub struct JsonEncoderIncompleteUtf8SequenceTest {
    pub base: Test,
}

rt::derives!(JsonEncoderIncompleteUtf8SequenceTest, base: Test);

impl JsonEncoderIncompleteUtf8SequenceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_array_begin(); // This emits [, which starts an array.
        {
            // 🌎 takes four bytes to encode in UTF-8. We test with the first three;
            // This means we're trying to emit a string that consists solely of an
            // incomplete UTF-8 sequence. So the string in the JSON output is empty.
            rt::scoped!(string, world_utf8 = string::with_value(c"🌎".p(), rt::zeroed!(allocator<i8>)));
            assert_eq!(
                Ptr::to(&mut 4),
                Ptr::to(&mut world_utf8.size()),
                u32,
                usize,
                c"4u",
                c"world_utf8.size()",
                c"../../third_party/inspector_protocol/crdtp/json_test.cc",
                156
            );
            rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::with_first_first_3(world_utf8.begin_mut(), world_utf8.begin_mut().add(3)));
            writer.handle_string8(span_from_vector(chars.p()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 4], string, ()>(c"\"[\\\"\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"[\"\"\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        159,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // This time, the incomplete sequence is at the end of the string.
        rt::scoped!(string, msg = string::with_value(c"Hello, \xf0\x9f\x8c".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(vector<u8, allocator<u8>>, chars = vector::<u8, allocator<u8>>::with_first_first_3(msg.begin_mut(), msg.end_mut()));
        writer.handle_string8(span_from_vector(chars.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 14], string, ()>(c"\"[\\\"\\\",\\\"Hello, \\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"[\"\",\"Hello, \"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    166,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_encoder_incomplete_utf8_sequence_test_test_info() {
    *JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonEncoder".p(), rt::zeroed!(allocator<i8>))).0), c"IncompleteUtf8Sequence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonEncoderIncompleteUtf8SequenceTest>(TestFactoryImpl::<JsonEncoderIncompleteUtf8SequenceTest>::new_json_encoder_incomplete_utf8_sequence_test())).0).release().cast())
    };
}

impl JsonEncoderIncompleteUtf8SequenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_INCOMPLETE_UTF8_SEQUENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonEncoderIncompleteUtf8SequenceTestVtable {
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
pub struct JsonStdStringWriterTestHelloWorldTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestHelloWorldTest, base: Test);

impl JsonStdStringWriterTestHelloWorldTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_map_begin();
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"msg1".p(), rt::zeroed!(allocator<i8>))).0),
        );
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"Hello, 🌎.".p(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::scoped!(string, key = string::with_value(c"msg1-as-utf8".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, value = string::with_value(c"Hello, 🌎.".p(), rt::zeroed!(allocator<i8>)));
        writer.handle_string8(span_from_string(key.p()));
        writer.handle_string8(span_from_string(value.p()));
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"msg2".p(), rt::zeroed!(allocator<i8>))).0),
        );
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"\\\x08\r\n\t\x0c\"".p(), rt::zeroed!(allocator<i8>))).0),
        );
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"nested".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_map_begin();
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"double".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_double(3.1415);
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"int".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_int32(-42);
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"bool".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_bool(false);
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"null".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_null();
        writer.handle_map_end();
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"array".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_array_begin();
        writer.handle_int32(1);
        writer.handle_int32(2);
        writer.handle_int32(3);
        writer.handle_array_end();
        writer.handle_map_end();
        expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 201);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 172], string, ()>(c"\"{\\\"msg1\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg1-as-utf8\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\",\" \"\\\"msg2\\\":\\\"\\\\\\\\\\\\b\\\\r\\\\n\\\\t\\\\f\\\\\\\"\\\",\" \"\\\"nested\\\":{\\\"double\\\":3.1415,\\\"int\\\":-42,\" \"\\\"bool\\\":false,\\\"null\\\":null},\\\"array\\\":[1,2,3]}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"msg1\":\"Hello, \\ud83c\\udf0e.\",\"msg1-as-utf8\":\"Hello, \\ud83c\\udf0e.\",\"msg2\":\"\\\\\\b\\r\\n\\t\\f\\\"\",\"nested\":{\"double\":3.1415,\"int\":-42,\"bool\":false,\"null\":null},\"array\":[1,2,3]}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    208,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_hello_world_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"HelloWorld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 170)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 170), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 170), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestHelloWorldTest>(TestFactoryImpl::<JsonStdStringWriterTestHelloWorldTest>::new_json_std_string_writer_test_hello_world_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestHelloWorldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_HELLO_WORLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestHelloWorldTestVtable {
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
pub struct JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestScalarsAreRenderedAsIntTest, base: Test);

impl JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    pub unsafe fn test_body(&self) {
        // Test that Number.MIN_SAFE_INTEGER / Number.MAX_SAFE_INTEGER from Javascript
        // are rendered as integers (no decimal point / rounding), even when we
        // encode them from double. Javascript's Number is an IEE754 double, so
        // it has 53 bits to represent integers.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_map_begin();
        writer.handle_string8(span_from(c"Number.MIN_SAFE_INTEGER".p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"-0x1fffffffffffff".p(), c"-9007199254740991".p(), -0x1fffffffffffff, -9007199254740991));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        222,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        writer.handle_double(-9007199254740991.0); // Note handle_double here.
        writer.handle_string8(span_from(c"Number.MAX_SAFE_INTEGER".p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"0x1fffffffffffff".p(), c"9007199254740991".p(), 0x1fffffffffffff, 9007199254740991));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        226,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        writer.handle_double(9007199254740991.0); // Note handle_double here.
        writer.handle_map_end();
        expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 230);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 89], string, ()>(c"\"{\\\"Number.MIN_SAFE_INTEGER\\\":-9007199254740991,\" \"\\\"Number.MAX_SAFE_INTEGER\\\":9007199254740991}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"Number.MIN_SAFE_INTEGER\":-9007199254740991,\"Number.MAX_SAFE_INTEGER\":9007199254740991}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    234,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_scalars_are_rendered_as_int_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScalarsAreRenderedAsInt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 211), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestScalarsAreRenderedAsIntTest>(TestFactoryImpl::<JsonStdStringWriterTestScalarsAreRenderedAsIntTest>::new_json_std_string_writer_test_scalars_are_rendered_as_int_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestScalarsAreRenderedAsIntTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_SCALARS_ARE_RENDERED_AS_INT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestScalarsAreRenderedAsIntTestVtable {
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
pub struct JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest, base: Test);

impl JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    pub unsafe fn test_body(&self) {
        // JSON can't represent +Infinity, -Infinity, or NaN.
        // So in practice it's mapped to null.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_map_begin();
        writer.handle_string8(span_from(c"Infinity".p()));
        writer.handle_double(f64::INFINITY);
        writer.handle_string8(span_from(c"-Infinity".p()));
        writer.handle_double(-f64::INFINITY);
        writer.handle_string8(span_from(c"NaN".p()));
        writer.handle_double(f64::NAN);
        writer.handle_map_end();
        expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 251);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 46], string, ()>(c"\"{\\\"Infinity\\\":null,\\\"-Infinity\\\":null,\\\"NaN\\\":null}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"Infinity\":null,\"-Infinity\":null,\"NaN\":null}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    252,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_representing_non_finite_values_as_null_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"RepresentingNonFiniteValuesAsNull".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 237), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest>(TestFactoryImpl::<JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest>::new_json_std_string_writer_test_representing_non_finite_values_as_null_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_REPRESENTING_NON_FINITE_VALUES_AS_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestRepresentingNonFiniteValuesAsNullTestVtable {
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
pub struct JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestBinaryEncodedAsJsonStringTest, base: Test);

impl JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    pub unsafe fn test_body(&self) {
        // The encoder emits binary submitted to ParserHandler::handle_binary
        // as base64. The following three examples are taken from
        // https://en.wikipedia.org/wiki/Base64.
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
            writer.handle_binary(span_from_vector(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[b'M', b'a', b'n']))).0,
            )));
            expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 264);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"\\\"TWFu\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"TWFu\"\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        265,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
            writer.handle_binary(span_from_vector(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[b'M', b'a']))).0,
            )));
            expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 272);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"\\\"TWE=\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"TWE=\"\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        273,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
            writer.handle_binary(span_from_vector(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[b'M']))).0,
            )));
            expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 280);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"\\\"TQ==\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"TQ==\"\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        281,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // "Hello, world.", verified with base64decode.org.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_binary(span_from_vector(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.',
            ])))
            .0,
        )));
        expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/json_test.cc", c"status.ok()", 289);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 23], string, ()>(c"\"\\\"SGVsbG8sIHdvcmxkLg==\\\"\"".p(), c"out".p(), Ptr::new(rt::literal(b"\"SGVsbG8sIHdvcmxkLg==\"\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    290,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_binary_encoded_as_json_string_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"BinaryEncodedAsJsonString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 255)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 255), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 255), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestBinaryEncodedAsJsonStringTest>(TestFactoryImpl::<JsonStdStringWriterTestBinaryEncodedAsJsonStringTest>::new_json_std_string_writer_test_binary_encoded_as_json_string_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestBinaryEncodedAsJsonStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_BINARY_ENCODED_AS_JSON_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestBinaryEncodedAsJsonStringTestVtable {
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
pub struct JsonStdStringWriterTestHandlesErrorsTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestHandlesErrorsTest, base: Test);

impl JsonStdStringWriterTestHandlesErrorsTest {
    pub unsafe fn test_body(&self) {
        // When an error is sent via handle_error, it saves it in the provided
        // status and clears the output.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_map_begin();
        write_utf8_as_utf16(
            writer.get(),
            Ptr::to(&mut rt::scoped(string::with_value(c"msg1".p(), rt::zeroed!(allocator<i8>))).0),
        );
        writer.handle_error(Status::with_error(Error::JSON_PARSER_VALUE_EXPECTED, 42));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_VALUE_EXPECTED, 42));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"status".p(), status.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        303,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            304
        );
    }
}

pub static JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_handles_errors_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesErrors".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 294), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestHandlesErrorsTest>(TestFactoryImpl::<JsonStdStringWriterTestHandlesErrorsTest>::new_json_std_string_writer_test_handles_errors_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestHandlesErrorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_HANDLES_ERRORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestHandlesErrorsTestVtable {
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
pub struct JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    pub base: Test,
}

rt::derives!(JsonStdStringWriterTestDoubleToStringLeadingZeroTest, base: Test);

impl JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    pub unsafe fn test_body(&self) {
        // In JSON, .1 must be rendered as 0.1, and -.7 must be rendered as -0.7.
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, writer = new_json_encoder_string(out.p(), status.p()));
        writer.handle_array_begin();
        writer.handle_double(0.1);
        writer.handle_double(-0.7);
        writer.handle_array_end();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 11], string, ()>(c"\"[0.1,-0.7]\"".p(), c"out".p(), Ptr::new(rt::literal(b"[0.1,-0.7]\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    316,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_std_string_writer_test_double_to_string_leading_zero_test_test_info() {
    *JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonStdStringWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoubleToString_LeadingZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 307)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 307), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 307), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonStdStringWriterTestDoubleToStringLeadingZeroTest>(TestFactoryImpl::<JsonStdStringWriterTestDoubleToStringLeadingZeroTest>::new_json_std_string_writer_test_double_to_string_leading_zero_test())).0).release().cast())
    };
}

impl JsonStdStringWriterTestDoubleToStringLeadingZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_STD_STRING_WRITER_TEST_DOUBLE_TO_STRING_LEADING_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonStdStringWriterTestDoubleToStringLeadingZeroTestVtable {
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

rt::derives!(Log, base: ParserHandler);

impl Log {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ParserHandler>().m() = ParserHandler::new();
        self.m().vptr = Ptr::new(rt::table!(LOG_VTABLE));
        self.log.construct();
        self.m().raw_log_string16 = VectorU16Vector::new();
        self.m().status = Status::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOG_VTABLE));
        self.raw_log_string16.destroy_2();
        self.log.destroy();
        ParserHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn handle_map_begin(&self) { print_str(self.log.p().cast(), c"map begin\n".p()); }

    #[inline]
    pub unsafe fn handle_map_end(&self) { print_str(self.log.p().cast(), c"map end\n".p()); }

    #[inline]
    pub unsafe fn handle_array_begin(&self) { print_str(self.log.p().cast(), c"array begin\n".p()); }

    #[inline]
    pub unsafe fn handle_array_end(&self) { print_str(self.log.p().cast(), c"array end\n".p()); }

    #[inline]
    pub unsafe fn handle_string8(&self, chars: span<u8>) {
        print_str(
            print_string(
                print_str(self.log.p().cast(), c"string8: ".p()),
                Ptr::to(&mut rt::scoped(string::with_first(chars.begin(), chars.end(), rt::zeroed!(allocator<i8>))).0),
            ),
            c"\n".p(),
        );
    }

    #[inline]
    pub unsafe fn handle_string16(&self, chars: span<u16>) {
        self.raw_log_string16.emplace_back_5(Ptr::to(&mut chars.begin()), Ptr::to(&mut chars.end()));
        let a = print_str(self.log.p().cast(), c"string16: ".p());
        rt::object!(string, t = utf16_to_utf8(chars));
        print_str(print_string(a, t), c"\n".p());
    }

    #[inline]
    pub unsafe fn handle_binary(&self, bytes: span<u8>) {
        // JSON doesn't have native support for arbitrary bytes, so our parser will
        // never call this.
        check!(false, c"false");
    }

    #[inline]
    pub unsafe fn handle_double(&self, value: f64) {
        print_str(print_str(self.log.p().cast(), c"double: ".p()).shl_f64(value), c"\n".p());
    }

    #[inline]
    pub unsafe fn handle_int32(&self, value: i32) {
        print_str(print_str(self.log.p().cast(), c"int: ".p()).shl_i32(value), c"\n".p());
    }

    #[inline]
    pub unsafe fn handle_bool(&self, value: bool) {
        print_str(print_str(self.log.p().cast(), c"bool: ".p()).shl_bool(value), c"\n".p());
    }

    #[inline]
    pub unsafe fn handle_null(&self) { print_str(self.log.p().cast(), c"null\n".p()); }

    #[inline]
    pub unsafe fn handle_error(&self, status: Status) { self.m().status = status; }

    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) {
        if self.status.ok() {
            self.log.str(ret);
        } else {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        }
    }

    #[inline]
    pub unsafe fn raw_log_string16(&self, ret: Ptr<VectorU16Vector>) {
        *ret.m() = VectorU16Vector::new_copy_vector(self.raw_log_string16.p());
    }

    #[inline]
    pub unsafe fn status(&self) -> Status { self.status }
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
    pub handle_string8: unsafe fn(*mut Log, span<u8>),
    pub handle_string16: unsafe fn(*mut Log, span<u16>),
    pub handle_binary: unsafe fn(*mut Log, span<u8>),
    pub handle_double: unsafe fn(*mut Log, f64),
    pub handle_int32: unsafe fn(*mut Log, i32),
    pub handle_bool: unsafe fn(*mut Log, bool),
    pub handle_null: unsafe fn(*mut Log),
    pub handle_error: unsafe fn(*mut Log, Status),
}

pub static LOG_VTABLE: rt::Const<(rt::VTable<LogVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LogVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        handle_map_begin: |p0| unsafe { (*p0).handle_map_begin() },
        handle_map_end: |p0| unsafe { (*p0).handle_map_end() },
        handle_array_begin: |p0| unsafe { (*p0).handle_array_begin() },
        handle_array_end: |p0| unsafe { (*p0).handle_array_end() },
        handle_string8: |p0, p1| unsafe { (*p0).handle_string8(p1) },
        handle_string16: |p0, p1| unsafe { (*p0).handle_string16(p1) },
        handle_binary: |p0, p1| unsafe { (*p0).handle_binary(p1) },
        handle_double: |p0, p1| unsafe { (*p0).handle_double(p1) },
        handle_int32: |p0, p1| unsafe { (*p0).handle_int32(p1) },
        handle_bool: |p0, p1| unsafe { (*p0).handle_bool(p1) },
        handle_null: |p0| unsafe { (*p0).handle_null() },
        handle_error: |p0, p1| unsafe { (*p0).handle_error(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTest {
    pub base: Test,
    pub log: Log,
}

rt::derives!(JsonParserTest, base: Test);

impl JsonParserTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_VTABLE));
        self.log.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_VTABLE));
        self.log.destroy();
        Test::destroy(self);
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
    type_info: ptr::null(),
    slots: JsonParserTestVtable {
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
pub struct JsonParserTestSimpleDictionaryTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestSimpleDictionaryTest, base: JsonParserTest);

impl JsonParserTestSimpleDictionaryTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"{\"foo\": 42}".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            382
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 41], string, ()>(
                gtest_ar.p(),
                c"\"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\"".p(),
                c"log_.str()".p(),
                Ptr::new(rt::literal(b"map begin\nstring16: foo\nint: 42\nmap end\n\0")),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    388,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_simple_dictionary_test_test_info() {
    *JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleDictionary".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    379,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                379,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                379,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestSimpleDictionaryTest>(
                    TestFactoryImpl::<JsonParserTestSimpleDictionaryTest>::new_json_parser_test_simple_dictionary_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestSimpleDictionaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_SIMPLE_DICTIONARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestSimpleDictionaryTestVtable {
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
pub struct JsonParserTestUsAsciiDelCornerCaseTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUsAsciiDelCornerCaseTest, base: JsonParserTest);

impl JsonParserTestUsAsciiDelCornerCaseTest {
    pub unsafe fn test_body(&self) {
        // DEL (0x7f) is a 7 bit US-ASCII character, and while it is a control
        // character according to Unicode, it's not considered a control
        // character in https://tools.ietf.org/html/rfc7159#section-7, so
        // it can be placed directly into the JSON string, without JSON escaping.
        rt::scoped!(string, json = string::with_value(c"{\"foo\": \"a\x7f\"}".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            398
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.log.str(t.p());
                EqHelper::compare::<[i8; 46], string, ()>(
                    gtest_ar.p(),
                    c"\"map begin\\n\" \"string16: foo\\n\" \"string16: a\\x7f\\n\" \"map end\\n\"".p(),
                    c"log_.str()".p(),
                    Ptr::new(rt::literal(b"map begin\nstring16: foo\nstring16: a\x7f\nmap end\n\0")),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        404,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // We've seen an implementation of utf16_to_utf8 which would replace the DEL
        // character with ' ', so this simple roundtrip tests the routines in
        // encoding_test_helper.h, to make test failures of the above easier to
        // diagnose.
        rt::object!(vector<u16, allocator<u16>>, utf16 = utf8_to_utf16(span_from_string(json.p())));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            utf16_to_utf8(t.p(), span_from_vector(utf16));
            EqHelper::compare_string(
                gtest_ar.p(),
                c"json".p(),
                c"UTF16ToUTF8(SpanFrom(utf16))".p(),
                json.p(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    411,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_us_ascii_del_corner_case_test_test_info() {
    *JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"UsAsciiDelCornerCase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 391)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 391), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 391), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUsAsciiDelCornerCaseTest>(TestFactoryImpl::<JsonParserTestUsAsciiDelCornerCaseTest>::new_json_parser_test_us_ascii_del_corner_case_test())).0).release().cast())
    };
}

impl JsonParserTestUsAsciiDelCornerCaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_US_ASCII_DEL_CORNER_CASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUsAsciiDelCornerCaseTestVtable {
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
pub struct JsonParserTestWhitespaceTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestWhitespaceTest, base: JsonParserTest);

impl JsonParserTestWhitespaceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            json =
                string::with_value(c"\n  {\n\"msg\"\n: \x0b\"Hello, world.\"\t\r}\t".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            417
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 57], string, ()>(
                gtest_ar.p(),
                c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, world.\\n\" \"map end\\n\"".p(),
                c"log_.str()".p(),
                Ptr::new(rt::literal(b"map begin\nstring16: msg\nstring16: Hello, world.\nmap end\n\0")),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    423,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_WHITESPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_whitespace_test_test_info() {
    *JSON_PARSER_TEST_WHITESPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Whitespace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    414,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                414,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                414,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestWhitespaceTest>(
                    TestFactoryImpl::<JsonParserTestWhitespaceTest>::new_json_parser_test_whitespace_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestWhitespaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_WHITESPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: JsonParserTestWhitespaceTestVtable {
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
pub struct JsonParserTestNestedDictionaryTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestNestedDictionaryTest, base: JsonParserTest);

impl JsonParserTestNestedDictionaryTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            json =
                string::with_value(c"{\"foo\": {\"bar\": {\"baz\": 1}, \"bar2\": 2}}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            429
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 126], string, ()>(gtest_ar.p(), c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: bar\\n\" \"map begin\\n\" \"string16: baz\\n\" \"int: 1\\n\" \"map end\\n\" \"string16: bar2\\n\" \"int: 2\\n\" \"map end\\n\" \"map end\\n\"".p(), c"log_.str()".p(), Ptr::new(rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: bar\nmap begin\nstring16: baz\nint: 1\nmap end\nstring16: bar2\nint: 2\nmap end\nmap end\n\0")), t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    443,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_nested_dictionary_test_test_info() {
    *JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NestedDictionary".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    426,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                426,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                426,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestNestedDictionaryTest>(
                    TestFactoryImpl::<JsonParserTestNestedDictionaryTest>::new_json_parser_test_nested_dictionary_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestNestedDictionaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_NESTED_DICTIONARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestNestedDictionaryTestVtable {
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
pub struct JsonParserTestDoublesTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestDoublesTest, base: JsonParserTest);

impl JsonParserTestDoublesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            json = string::with_value(c"{\"foo\": 3.1415, \"bar\": 31415e-4}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            449
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 77], string, ()>(gtest_ar.p(), c"\"map begin\\n\" \"string16: foo\\n\" \"double: 3.1415\\n\" \"string16: bar\\n\" \"double: 3.1415\\n\" \"map end\\n\"".p(), c"log_.str()".p(), Ptr::new(rt::literal(b"map begin\nstring16: foo\ndouble: 3.1415\nstring16: bar\ndouble: 3.1415\nmap end\n\0")), t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    457,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_DOUBLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_doubles_test_test_info() {
    *JSON_PARSER_TEST_DOUBLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Doubles".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    446,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                446,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                446,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestDoublesTest>(
                    TestFactoryImpl::<JsonParserTestDoublesTest>::new_json_parser_test_doubles_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestDoublesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_DOUBLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: JsonParserTestDoublesTestVtable {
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
pub struct JsonParserTestUnicodeTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnicodeTest, base: JsonParserTest);

impl JsonParserTestUnicodeTest {
    pub unsafe fn test_body(&self) {
        // Globe character. 0xF0 0x9F 0x8C 0x8E in utf8, 0xD83C 0xDF0E in utf16.
        rt::scoped!(
            string,
            json = string::with_value(c"{\"msg\": \"Hello, \\uD83C\\uDF0E.\"}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            464
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 56], string, ()>(
                gtest_ar.p(),
                c"\"map begin\\n\" \"string16: msg\\n\" \"string16: Hello, 🌎.\\n\" \"map end\\n\"".p(),
                c"log_.str()".p(),
                c"map begin\nstring16: msg\nstring16: Hello, 🌎.\nmap end\n".p().cast(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    470,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unicode".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    460,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                460,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                460,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnicodeTest>(
                    TestFactoryImpl::<JsonParserTestUnicodeTest>::new_json_parser_test_unicode_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestUnicodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNICODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: JsonParserTestUnicodeTestVtable {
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
pub struct JsonParserTestUnicodeParseUtf16Test {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnicodeParseUtf16Test, base: JsonParserTest);

impl JsonParserTestUnicodeParseUtf16Test {
    pub unsafe fn test_body(&self) {
        // Globe character. utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // Crescent moon character. utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf16 input.
        // Either way they arrive as utf8 (after decoding in log.str()).
        rt::object!(vector<u16, allocator<u16>>, json = utf8_to_utf16(span_from(c"{\"space\": \"🌎 \\uD83C\\uDF19.\"}".p())));
        parse_json_u16(span_from_vector(json), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            482
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 56], string, ()>(
                gtest_ar.p(),
                c"\"map begin\\n\" \"string16: space\\n\" \"string16: 🌎 🌙.\\n\" \"map end\\n\"".p(),
                c"log_.str()".p(),
                c"map begin\nstring16: space\nstring16: 🌎 🌙.\nmap end\n".p().cast(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    488,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf16_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unicode_ParseUtf16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 473)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 473), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 473), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnicodeParseUtf16Test>(TestFactoryImpl::<JsonParserTestUnicodeParseUtf16Test>::new_json_parser_test_unicode_parse_utf16_test())).0).release().cast())
    };
}

impl JsonParserTestUnicodeParseUtf16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnicodeParseUtf16TestVtable {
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
pub struct JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest, base: JsonParserTest);

impl JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    pub unsafe fn test_body(&self) {
        // 0xFFFF is the max codepoint that can be represented as a single \u escape.
        // One way to write this is \uffff, another way is to encode it as a 3 byte
        // UTF-8 sequence (0xef 0xbf 0xbf). Both are equivalent.

        // Example with both ways of encoding code point 0xFFFF in a JSON string.
        rt::scoped!(
            string,
            json = string::with_value(c"{\"escape\": \"\xef\xbf\xbf or \\uffff\"}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            499
        );
        // Shows both inputs result in equivalent output once converted to UTF-8.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                self.log.str(t.p());
                EqHelper::compare::<[i8; 57], string, ()>(gtest_ar.p(), c"\"map begin\\n\" \"string16: escape\\n\" \"string16: \\xEF\\xBF\\xBF or \\xEF\\xBF\\xBF\\n\" \"map end\\n\"".p(), c"log_.str()".p(), Ptr::new(rt::literal(b"map begin\nstring16: escape\nstring16: \xef\xbf\xbf or \xef\xbf\xbf\nmap end\n\0")), t.live());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        507,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Make an even stronger assertion: The parser represents \xffff as a single
        // UTF-16 char.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, VectorU16Vector);
                EqHelper::compare::<u32, _, ()>(
                    gtest_ar.p(),
                    c"2u".p(),
                    c"log_.raw_log_string16().size()".p(),
                    Ptr::to(&mut 2),
                    Ptr::to(
                        &mut ({
                            self.log.raw_log_string16(t.p());
                            t.live()
                        })
                        .size(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            511,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        rt::scoped!(vector<u16, allocator<u16>>, expected = vector::from_initializer_list(initializer_list::of(&[0xffff, b' ' as u16, b'o' as u16, b'r' as u16, b' ' as u16, 0xffff])));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, VectorU16Vector);
            self.log.raw_log_string16(t.p());
            EqHelper::compare::<_, _, ()>(
                gtest_ar.p(),
                c"expected".p(),
                c"log_.raw_log_string16()[1]".p(),
                expected.p(),
                t.live().index_mut(1),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    513,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf16_single_escape_up_to_ffff_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unicode_ParseUtf16_SingleEscapeUpToFFFF".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 491)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 491), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 491), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>(TestFactoryImpl::<JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest>::new_json_parser_test_unicode_parse_utf16_single_escape_up_to_ffff_test())).0).release().cast())
    };
}

impl JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF16_SINGLE_ESCAPE_UP_TO_FFFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnicodeParseUtf16SingleEscapeUpToFFFFTestVtable {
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
pub struct JsonParserTestUnicodeParseUtf8Test {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnicodeParseUtf8Test, base: JsonParserTest);

impl JsonParserTestUnicodeParseUtf8Test {
    pub unsafe fn test_body(&self) {
        // Used below:
        // гласность - example for 2 byte utf8, Russian word "glasnost"
        // 屋 - example for 3 byte utf8, Chinese word for "house"
        // 🌎 - example for 4 byte utf8: 0xF0 0x9F 0x8C 0x8E; utf16: 0xD83C 0xDF0E.
        // 🌙 - example for escapes: utf8: 0xF0 0x9F 0x8C 0x99; utf16: 0xD83C 0xDF19.

        // We provide the moon with json escape, but the earth as utf8 input.
        // Either way they arrive as utf8 (after decoding in log.str()).
        rt::scoped!(
            string,
            json = string::with_value(
                c"{\"escapes\": \"\\uD83C\\uDF19\",\"2 byte\":\"гласность\",\"3 byte\":\"屋\",\"4 byte\":\"🌎\"}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            533
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 161], string, ()>(gtest_ar.p(), c"\"map begin\\n\" \"string16: escapes\\n\" \"string16: 🌙\\n\" \"string16: 2 byte\\n\" \"string16: гласность\\n\" \"string16: 3 byte\\n\" \"string16: 屋\\n\" \"string16: 4 byte\\n\" \"string16: 🌎\\n\" \"map end\\n\"".p(), c"log_.str()".p(), c"map begin\nstring16: escapes\nstring16: 🌙\nstring16: 2 byte\nstring16: гласность\nstring16: 3 byte\nstring16: 屋\nstring16: 4 byte\nstring16: 🌎\nmap end\n".p().cast(), t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    545,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unicode_parse_utf8_test_test_info() {
    *JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unicode_ParseUtf8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    516,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                516,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                516,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnicodeParseUtf8Test>(
                    TestFactoryImpl::<JsonParserTestUnicodeParseUtf8Test>::new_json_parser_test_unicode_parse_utf8_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestUnicodeParseUtf8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNICODE_PARSE_UTF8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnicodeParseUtf8TestVtable {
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
pub struct JsonParserTestUnprocessedInputRemainsErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnprocessedInputRemainsErrorTest, base: JsonParserTest);

impl JsonParserTestUnprocessedInputRemainsErrorTest {
    pub unsafe fn test_body(&self) {
        // Trailing junk after the valid JSON.
        rt::scoped!(string, json = string::with_value(c"{\"foo\": 3.1415} junk".p(), rt::zeroed!(allocator<i8>)));
        let junk_idx = json.find_str(c"junk".p(), 0);
        expect_ne_3!(
            junk_idx.p(),
            NPOS_STATIC.p(),
            c"junk_idx",
            c"std::string::npos",
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            552
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, junk_idx));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        555,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    556,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unprocessed_input_remains_error_test_test_info() {
    *JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnprocessedInputRemainsError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 548), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnprocessedInputRemainsErrorTest>(TestFactoryImpl::<JsonParserTestUnprocessedInputRemainsErrorTest>::new_json_parser_test_unprocessed_input_remains_error_test())).0).release().cast())
    };
}

impl JsonParserTestUnprocessedInputRemainsErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNPROCESSED_INPUT_REMAINS_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnprocessedInputRemainsErrorTestVtable {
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

pub unsafe fn make_nested_json(ret: Ptr<string>, depth: i32) {
    *ret.m() = string::new();
    let _json = rt::guard(ret);
    for _ in 0..depth {
        ret.add_assign_2(c"{\"foo\":".p());
    }
    ret.add_assign_2(c"42".p());
    for _ in 0..depth {
        ret.add_assign_2(c"}".p());
    }
    core::mem::forget(_json);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserTestStackLimitExceededErrorBelowLimitTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestStackLimitExceededErrorBelowLimitTest, base: JsonParserTest);

impl JsonParserTestStackLimitExceededErrorBelowLimitTest {
    pub unsafe fn test_body(&self) {
        // STACK_LIMIT is 300 (see json_parser.cc). First let's
        // try with a small nested example.
        rt::object!(string, json_3 = make_nested_json(3));
        parse_json(span_from_string(json_3), self.log.p().cast());
        expect_true!(
            self.log.status().ok(),
            c"../../third_party/inspector_protocol/crdtp/json_test.cc",
            c"log_.status().ok()",
            574
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<[i8; 105], string, ()>(gtest_ar.p(), c"\"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"map begin\\n\" \"string16: foo\\n\" \"int: 42\\n\" \"map end\\n\" \"map end\\n\" \"map end\\n\"".p(), c"log_.str()".p(), Ptr::new(rt::literal(b"map begin\nstring16: foo\nmap begin\nstring16: foo\nmap begin\nstring16: foo\nint: 42\nmap end\nmap end\nmap end\n\0")), t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    586,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_below_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLimitExceededError_BelowLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 569)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 569), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 569), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestStackLimitExceededErrorBelowLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorBelowLimitTest>::new_json_parser_test_stack_limit_exceeded_error_below_limit_test())).0).release().cast())
    };
}

impl JsonParserTestStackLimitExceededErrorBelowLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_BELOW_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorBelowLimitTestVtable {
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
pub struct JsonParserTestStackLimitExceededErrorAtLimitTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestStackLimitExceededErrorAtLimitTest, base: JsonParserTest);

impl JsonParserTestStackLimitExceededErrorAtLimitTest {
    pub unsafe fn test_body(&self) {
        // Now with STACK_LIMIT (300).
        rt::object!(string, json_limit = make_nested_json(300));
        parse_json(span::with_first(json_limit.data_mut().cast(), json_limit.size()), self.log.p().cast());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is_ok());
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    595,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_at_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLimitExceededError_AtLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 589)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 589), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 589), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestStackLimitExceededErrorAtLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorAtLimitTest>::new_json_parser_test_stack_limit_exceeded_error_at_limit_test())).0).release().cast())
    };
}

impl JsonParserTestStackLimitExceededErrorAtLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_AT_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorAtLimitTestVtable {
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
pub struct JsonParserTestStackLimitExceededErrorAboveLimitTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestStackLimitExceededErrorAboveLimitTest, base: JsonParserTest);

impl JsonParserTestStackLimitExceededErrorAboveLimitTest {
    pub unsafe fn test_body(&self) {
        // Now with STACK_LIMIT + 1 (301) - it exceeds in the innermost instance.
        rt::object!(string, exceeded = make_nested_json(301));
        parse_json(span_from_string(exceeded), self.log.p().cast());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<Status>,
                t = status_is(Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301))
            );
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    603,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_above_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLimitExceededError_AboveLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 598), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestStackLimitExceededErrorAboveLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorAboveLimitTest>::new_json_parser_test_stack_limit_exceeded_error_above_limit_test())).0).release().cast())
    };
}

impl JsonParserTestStackLimitExceededErrorAboveLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_ABOVE_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorAboveLimitTestVtable {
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
pub struct JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestStackLimitExceededErrorWayAboveLimitTest, base: JsonParserTest);

impl JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    pub unsafe fn test_body(&self) {
        // Now way past the limit. Still, the point of exceeding is 301.
        rt::object!(string, far_out = make_nested_json(320));
        parse_json(span_from_string(far_out), self.log.p().cast());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<Status>,
                t = status_is(Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, 7usize.wrapping_mul(301))
            );
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    611,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_stack_limit_exceeded_error_way_above_limit_test_test_info() {
    *JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLimitExceededError_WayAboveLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 606)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 606), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 606), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestStackLimitExceededErrorWayAboveLimitTest>(TestFactoryImpl::<JsonParserTestStackLimitExceededErrorWayAboveLimitTest>::new_json_parser_test_stack_limit_exceeded_error_way_above_limit_test())).0).release().cast())
    };
}

impl JsonParserTestStackLimitExceededErrorWayAboveLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_STACK_LIMIT_EXCEEDED_ERROR_WAY_ABOVE_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestStackLimitExceededErrorWayAboveLimitTestVtable {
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
pub struct JsonParserTestNoInputErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestNoInputErrorTest, base: JsonParserTest);

impl JsonParserTestNoInputErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_NO_INPUT, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        617,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    618,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_no_input_error_test_test_info() {
    *JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoInputError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    614,
                ))
                .0,
            ),
            get_type_id_json_parser_test(),
            SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                614,
            ),
            SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                614,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestNoInputErrorTest>(
                    TestFactoryImpl::<JsonParserTestNoInputErrorTest>::new_json_parser_test_no_input_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JsonParserTestNoInputErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_NO_INPUT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: JsonParserTestNoInputErrorTestVtable {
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
pub struct JsonParserTestInvalidTokenErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestInvalidTokenErrorTest, base: JsonParserTest);

impl JsonParserTestInvalidTokenErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"|".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_INVALID_TOKEN, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        624,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    625,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_token_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidTokenError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 621)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 621), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 621), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestInvalidTokenErrorTest>(TestFactoryImpl::<JsonParserTestInvalidTokenErrorTest>::new_json_parser_test_invalid_token_error_test())).0).release().cast())
    };
}

impl JsonParserTestInvalidTokenErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_INVALID_TOKEN_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestInvalidTokenErrorTestVtable {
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
pub struct JsonParserTestInvalidNumberErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestInvalidNumberErrorTest, base: JsonParserTest);

impl JsonParserTestInvalidNumberErrorTest {
    pub unsafe fn test_body(&self) {
        // Mantissa exceeds max (the constant used here is int64_t max).
        rt::scoped!(string, json = string::with_value(c"1E9223372036854775807".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_INVALID_NUMBER, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        632,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    633,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_number_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidNumberError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 628)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 628), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 628), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestInvalidNumberErrorTest>(TestFactoryImpl::<JsonParserTestInvalidNumberErrorTest>::new_json_parser_test_invalid_number_error_test())).0).release().cast())
    };
}

impl JsonParserTestInvalidNumberErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_INVALID_NUMBER_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestInvalidNumberErrorTestVtable {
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
pub struct JsonParserTestInvalidStringErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestInvalidStringErrorTest, base: JsonParserTest);

impl JsonParserTestInvalidStringErrorTest {
    pub unsafe fn test_body(&self) {
        // \x22 is an unsupported escape sequence
        rt::scoped!(string, json = string::with_value(c"\"foo\\x22\"".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_INVALID_STRING, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        640,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    641,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_invalid_string_error_test_test_info() {
    *JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidStringError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 636)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 636), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 636), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestInvalidStringErrorTest>(TestFactoryImpl::<JsonParserTestInvalidStringErrorTest>::new_json_parser_test_invalid_string_error_test())).0).release().cast())
    };
}

impl JsonParserTestInvalidStringErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_INVALID_STRING_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestInvalidStringErrorTestVtable {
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
pub struct JsonParserTestUnexpectedArrayEndErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnexpectedArrayEndErrorTest, base: JsonParserTest);

impl JsonParserTestUnexpectedArrayEndErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"[1,2,]".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_UNEXPECTED_ARRAY_END, 5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        648,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    649,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unexpected_array_end_error_test_test_info() {
    *JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnexpectedArrayEndError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 644)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 644), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 644), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnexpectedArrayEndErrorTest>(TestFactoryImpl::<JsonParserTestUnexpectedArrayEndErrorTest>::new_json_parser_test_unexpected_array_end_error_test())).0).release().cast())
    };
}

impl JsonParserTestUnexpectedArrayEndErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNEXPECTED_ARRAY_END_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnexpectedArrayEndErrorTestVtable {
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
pub struct JsonParserTestCommaOrArrayEndExpectedErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestCommaOrArrayEndExpectedErrorTest, base: JsonParserTest);

impl JsonParserTestCommaOrArrayEndExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"[1,2 2".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, 5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        656,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    657,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_comma_or_array_end_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"CommaOrArrayEndExpectedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 652), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestCommaOrArrayEndExpectedErrorTest>(TestFactoryImpl::<JsonParserTestCommaOrArrayEndExpectedErrorTest>::new_json_parser_test_comma_or_array_end_expected_error_test())).0).release().cast())
    };
}

impl JsonParserTestCommaOrArrayEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_COMMA_OR_ARRAY_END_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestCommaOrArrayEndExpectedErrorTestVtable {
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
pub struct JsonParserTestStringLiteralExpectedErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestStringLiteralExpectedErrorTest, base: JsonParserTest);

impl JsonParserTestStringLiteralExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        // There's an error because the key bar, a string, is not terminated.
        rt::scoped!(
            string,
            json = string::with_value(c"{\"foo\": 3.1415, \"bar: 31415e-4}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_STRING_LITERAL_EXPECTED, 16));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        665,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    666,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_string_literal_expected_error_test_test_info() {
    *JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringLiteralExpectedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 660)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 660), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 660), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestStringLiteralExpectedErrorTest>(TestFactoryImpl::<JsonParserTestStringLiteralExpectedErrorTest>::new_json_parser_test_string_literal_expected_error_test())).0).release().cast())
    };
}

impl JsonParserTestStringLiteralExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_STRING_LITERAL_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestStringLiteralExpectedErrorTestVtable {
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
pub struct JsonParserTestColonExpectedErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestColonExpectedErrorTest, base: JsonParserTest);

impl JsonParserTestColonExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"{\"foo\", 42}".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_COLON_EXPECTED, 6));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        672,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    673,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_colon_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"ColonExpectedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 669)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 669), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 669), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestColonExpectedErrorTest>(TestFactoryImpl::<JsonParserTestColonExpectedErrorTest>::new_json_parser_test_colon_expected_error_test())).0).release().cast())
    };
}

impl JsonParserTestColonExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_COLON_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestColonExpectedErrorTestVtable {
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
pub struct JsonParserTestUnexpectedMapEndErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestUnexpectedMapEndErrorTest, base: JsonParserTest);

impl JsonParserTestUnexpectedMapEndErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"{\"foo\": 42, }".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_UNEXPECTED_MAP_END, 12));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        680,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    681,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_unexpected_map_end_error_test_test_info() {
    *JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnexpectedMapEndError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 676)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 676), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 676), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestUnexpectedMapEndErrorTest>(TestFactoryImpl::<JsonParserTestUnexpectedMapEndErrorTest>::new_json_parser_test_unexpected_map_end_error_test())).0).release().cast())
    };
}

impl JsonParserTestUnexpectedMapEndErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_UNEXPECTED_MAP_END_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestUnexpectedMapEndErrorTestVtable {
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
pub struct JsonParserTestCommaOrMapEndExpectedErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestCommaOrMapEndExpectedErrorTest, base: JsonParserTest);

impl JsonParserTestCommaOrMapEndExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        // The second separator should be a comma.
        rt::scoped!(
            string,
            json = string::with_value(c"{\"foo\": 3.1415: \"bar\": 0}".p(), rt::zeroed!(allocator<i8>))
        );
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, 14));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        689,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    690,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_parser_test_comma_or_map_end_expected_error_test_test_info() {
    *JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"CommaOrMapEndExpectedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 684)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 684), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 684), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestCommaOrMapEndExpectedErrorTest>(TestFactoryImpl::<JsonParserTestCommaOrMapEndExpectedErrorTest>::new_json_parser_test_comma_or_map_end_expected_error_test())).0).release().cast())
    };
}

impl JsonParserTestCommaOrMapEndExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_COMMA_OR_MAP_END_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestCommaOrMapEndExpectedErrorTestVtable {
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
pub struct JsonParserTestValueExpectedErrorTest {
    pub base: JsonParserTest,
}

rt::derives!(JsonParserTestValueExpectedErrorTest, base: JsonParserTest);

impl JsonParserTestValueExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(string, json = string::with_value(c"}".p(), rt::zeroed!(allocator<i8>)));
        parse_json(span_from_string(json.p()), self.log.p().cast());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_VALUE_EXPECTED, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"log_.status()".p(), Ptr::to(&mut self.log.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        696,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]);
            rt::temp!(t, string);
            self.log.str(t.p());
            EqHelper::compare::<_, string, ()>(gtest_ar.p(), c"\"\"".p(), c"log_.str()".p(), a, t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    697,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_parser_test_value_expected_error_test_test_info() {
    *JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValueExpectedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 693)).0), get_type_id_json_parser_test(), SuiteApiResolver::<JsonParserTest>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 693), SuiteApiResolver::<JsonParserTest>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(), 693), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonParserTestValueExpectedErrorTest>(TestFactoryImpl::<JsonParserTestValueExpectedErrorTest>::new_json_parser_test_value_expected_error_test())).0).release().cast())
    };
}

impl JsonParserTestValueExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JsonParserTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_PARSER_TEST_VALUE_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JsonParserTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: JsonParserTestValueExpectedErrorTestVtable {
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
pub struct ConvertJSONToCBORTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] ConvertJSONToCBORTest<T>, base: Test);

impl ConvertJSONToCBORTest<string> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE));
    }
}

impl<T: Copy> ConvertJSONToCBORTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

impl ConvertJSONToCBORTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE));
    }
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
    pub _of: PhantomData<T>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_STRING_VTABLE: rt::Const<(rt::VTable<ConvertJSONToCBORTestVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConvertJSONToCBORTestVtable::<string> {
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
            _of: PhantomData,
        },
    },));

pub static CONVERT_JSON_TO_CBOR_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConvertJSONToCBORTestVtable::<vector<u8, allocator<u8>>> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_>, base: ConvertJSONToCBORTest<gtest_TypeParam_>);

impl ConvertJSONToCBORTestRoundTripValidJsonTest<string> {
    #[inline]
    pub unsafe fn construct(&self) {
        ConvertJSONToCBORTest::<string>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_STRING_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::local!(jsons, array<string, 7>);
        *jsons.__elems.p().cast::<string>().m() =
            string::with_value(c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(1).m() = string::with_value(c"3.1415".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(2).m() = string::with_value(c"false".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(3).m() = string::with_value(c"true".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(4).m() =
            string::with_value(c"\"Hello, world.\"".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(5).m() = string::with_value(c"[1,2,3]".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(6).m() = string::with_value(c"[]".p(), rt::zeroed!(allocator<i8>));
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(jsons.begin().__i, jsons.end().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    717,
                    json_in
                )
            );
            rt::scoped!(string, json = string::with_first(json_in.begin(), json_in.end(), rt::zeroed!(allocator<i8>)));
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            {
                let status = convert_json_to_cbor(span_from_string(json.p()), cbor.p());
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<Status>, t = status_is_ok());
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Status>>,
                        t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                    );
                    t_2.call(gtest_ar.p(), c"status".p(), status.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            722,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::scoped!(string, roundtrip_json = string::new());
            {
                let status = convert_cbor_to_json_string(span_from_vector(cbor.p()), roundtrip_json.p());
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<Status>, t = status_is_ok());
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Status>>,
                        t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                    );
                    t_2.call(gtest_ar.p(), c"status".p(), status.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            727,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"json".p(), c"roundtrip_json".p(), json.p(), roundtrip_json.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        729,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

impl<gtest_TypeParam_: Copy> ConvertJSONToCBORTestRoundTripValidJsonTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { ConvertJSONToCBORTest::<gtest_TypeParam_>::destroy(self); }
}

impl ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::local!(jsons, array<string, 7>);
        *jsons.__elems.p().cast::<string>().m() =
            string::with_value(c"{\"msg\":\"Hello, world.\",\"lst\":[1,2,3]}".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(1).m() = string::with_value(c"3.1415".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(2).m() = string::with_value(c"false".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(3).m() = string::with_value(c"true".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(4).m() =
            string::with_value(c"\"Hello, world.\"".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(5).m() = string::with_value(c"[1,2,3]".p(), rt::zeroed!(allocator<i8>));
        *jsons.__elems.p().cast::<string>().add(6).m() = string::with_value(c"[]".p(), rt::zeroed!(allocator<i8>));
        let _jsons = rt::guard(jsons);
        for json_in in rt::each(jsons.begin().__i, jsons.end().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    717,
                    json_in
                )
            );
            rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::with_first_first_3(json_in.begin(), json_in.end()));
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            {
                let status = convert_json_to_cbor(span_from_vector(json.p()), cbor.p());
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<Status>, t = status_is_ok());
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Status>>,
                        t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                    );
                    t_2.call(gtest_ar.p(), c"status".p(), status.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            722,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            rt::scoped!(vector<u8, allocator<u8>>, roundtrip_json = vector::<u8, allocator<u8>>::new());
            {
                let status = convert_cbor_to_json(span_from_vector(cbor.p()), roundtrip_json.p());
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(Matcher<Status>, t = status_is_ok());
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Status>>,
                        t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                    );
                    t_2.call(gtest_ar.p(), c"status".p(), status.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                            727,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(json.p(), roundtrip_json.p(), vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, c"json", c"roundtrip_json", c"../../third_party/inspector_protocol/crdtp/json_test.cc", 729);
        }
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 706));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<vector<u8, allocator<u8>>, string>());
        TypeParameterizedTest::<TypesI8CharTraits>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>>,
            ConvertJSONToCBORTestRoundTripValidJsonTest<string>,
        >(a, t_2.p(), c"ConvertJSONToCBORTest".p(), c"RoundTripValidJson".p(), 0, t_3)
    };
}

rt::forward!(ConvertJSONToCBORTestRoundTripValidJsonTest<string> as Construct_32: construct(&self) = Self::construct);
rt::forward!(ConvertJSONToCBORTestRoundTripValidJsonTest<vector<u8, allocator<u8>>> as Construct_32: construct(&self) = Self::construct);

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
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTestVtable::<string> {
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
        _of: PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJsonTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJsonTestVtable::<vector<u8, allocator<u8>>> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_> {
    pub base: ConvertJSONToCBORTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_>, base: ConvertJSONToCBORTest<gtest_TypeParam_>);

impl ConvertJSONToCBORTestRoundTripValidJson16Test<string> {
    #[inline]
    pub unsafe fn construct(&self) {
        ConvertJSONToCBORTest::<string>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_STRING_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u16, allocator<u16>>, json16 = vector::from_initializer_list(initializer_list::of(&[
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
        {
            let status = convert_json_to_cbor_u16(span::from_value_vector_ref(json16.p()), cbor.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t_2 = status_is_ok());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t_2)
                );
                t_3.call(gtest_ar.p(), c"status".p(), status.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t_3 = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        741,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t_3);
            }
        }
        rt::scoped!(string, roundtrip_json = string::new());
        {
            let status = convert_cbor_to_json_string(span_from_vector(cbor.p()), roundtrip_json.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t_2 = status_is_ok());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t_2)
                );
                t_3.call(gtest_ar.p(), c"status".p(), status.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        746,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        rt::scoped!(
            string,
            json = string::with_value(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            expected_json = string::with_first_i8(json.begin_mut(), json.end_mut(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"expected_json".p(), c"roundtrip_json".p(), expected_json.p(), roundtrip_json.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t_2 = Message::construct());
            rt::object!(
                t_3 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                    750,
                    gtest_ar.failure_message()
                )
            );
            t_3.assign(t_2);
        }
    }
}

impl<gtest_TypeParam_: Copy> ConvertJSONToCBORTestRoundTripValidJson16Test<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { ConvertJSONToCBORTest::<gtest_TypeParam_>::destroy(self); }
}

impl ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        ConvertJSONToCBORTest::<vector<u8, allocator<u8>>>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u16, allocator<u16>>, json16 = vector::from_initializer_list(initializer_list::of(&[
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
        {
            let status = convert_json_to_cbor_u16(span::from_value_vector_ref(json16.p()), cbor.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t_2 = status_is_ok());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t_2)
                );
                t_3.call(gtest_ar.p(), c"status".p(), status.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t_3 = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        741,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t_3);
            }
        }
        rt::scoped!(vector<u8, allocator<u8>>, roundtrip_json = vector::<u8, allocator<u8>>::new());
        {
            let status = convert_cbor_to_json(span_from_vector(cbor.p()), roundtrip_json.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t_2 = status_is_ok());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t_2)
                );
                t_3.call(gtest_ar.p(), c"status".p(), status.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                        746,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        rt::scoped!(
            string,
            json = string::with_value(
                c"{\"msg\":\"Hello, \\ud83c\\udf0e.\",\"lst\":[1,2,3]}".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(vector<u8, allocator<u8>>, expected_json = vector::<u8, allocator<u8>>::with_first_first_3(json.begin_mut(), json.end_mut()));
        expect_eq_2!(expected_json.p(), roundtrip_json.p(), vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, c"expected_json", c"roundtrip_json", c"../../third_party/inspector_protocol/crdtp/json_test.cc", 750);
    }
}

pub static GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_convert_json_to_cbor_test_round_trip_valid_json16_registered() {
    *GTEST_CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../third_party/inspector_protocol/crdtp/json_test.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 733));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<vector<u8, allocator<u8>>, string>());
        TypeParameterizedTest::<TypesI8CharTraits>::register_str::<
            ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>>,
            ConvertJSONToCBORTestRoundTripValidJson16Test<string>,
        >(a, t_2.p(), c"ConvertJSONToCBORTest".p(), c"RoundTripValidJson16".p(), 0, t_3)
    };
}

rt::forward!(ConvertJSONToCBORTestRoundTripValidJson16Test<string> as Construct_31: construct(&self) = Self::construct);
rt::forward!(ConvertJSONToCBORTestRoundTripValidJson16Test<vector<u8, allocator<u8>>> as Construct_31: construct(&self) = Self::construct);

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
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16TestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16TestVtable::<string> {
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
        _of: PhantomData,
    },
},));

pub static CONVERT_JSON_TO_CBOR_TEST_ROUND_TRIP_VALID_JSON16_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<ConvertJSONToCBORTestRoundTripValidJson16TestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConvertJSONToCBORTestRoundTripValidJson16TestVtable::<vector<u8, allocator<u8>>> {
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
        _of: PhantomData,
    },
},));
