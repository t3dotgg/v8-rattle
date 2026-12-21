// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/cbor_test.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrAppendString8EntryToMapTestAppendsEntrySuccessfullyTest,
    UniquePtrAppendString8EntryToMapTestInvalidEnvelopeErrorTest,
    UniquePtrAppendString8EntryToMapTestMapStartExpectedErrorTest,
    UniquePtrAppendString8EntryToMapTestMapStopExpectedErrorTest, UniquePtrCheckCBORMessageEmptyMessageTest,
    UniquePtrCheckCBORMessageInvalidEnvelopesTest, UniquePtrCheckCBORMessageInvalidStartByteTest,
    UniquePtrCheckCBORMessageMapStartExpectedTest, UniquePtrCheckCBORMessageSmallestValidExampleTest,
    UniquePtrCheckCBORMessageValidCBORButNotValidMessageTest, UniquePtrEncodeDecodeBinaryTestErrorCasesTest,
    UniquePtrEncodeDecodeBinaryTestRoundtripsHelloWorldTest,
    UniquePtrEncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest,
    UniquePtrEncodeDecodeDoubleTestRoundtripsWikipediaExampleTest,
    UniquePtrEncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest,
    UniquePtrEncodeDecodeInt32TestCantRoundtripUint32Test, UniquePtrEncodeDecodeInt32TestDecodeErrorCasesTest,
    UniquePtrEncodeDecodeInt32TestRoundtrips23Test,
    UniquePtrEncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest,
    UniquePtrEncodeDecodeInt32TestRoundtripsInt32MaxTest, UniquePtrEncodeDecodeInt32TestRoundtripsInt32MinTest,
    UniquePtrEncodeDecodeInt32TestRoundtripsMinus24Test, UniquePtrEncodeDecodeInt32TestRoundtripsUint16Test,
    UniquePtrEncodeDecodeInt32TestRoundtripsUint8Test, UniquePtrEncodeDecodeString16TestErrorCasesTest,
    UniquePtrEncodeDecodeString16TestRoundtrips500Test, UniquePtrEncodeDecodeString16TestRoundtripsEmptyTest,
    UniquePtrEncodeDecodeString16TestRoundtripsHelloWorldTest, UniquePtrEncodeDecodeString8TestErrorCasesTest,
    UniquePtrEncodeDecodeString8TestRoundtripsHelloWorldTest, UniquePtrEncodeFromLatin1TestConvertsToUTF8IfNeededTest,
    UniquePtrEncodeFromUTF16TestConvertsToUTF8IfEasyTest, UniquePtrEncodeFromUTF16TestEncodesAsString16IfNeededTest,
    UniquePtrEnvelopeHeaderTestEnvelopeStartLegacyTest, UniquePtrEnvelopeHeaderTestEnvelopeStartShortLenTest,
    UniquePtrEnvelopeHeaderTestEnvelopeStartSpecCompliantTest, UniquePtrEnvelopeHeaderTestParseFragmentTest,
    UniquePtrGetString8ValueFromMapTestExtractsValueSuccessfullyTest,
    UniquePtrGetString8ValueFromMapTestHandlesEmptyStringKeyTest,
    UniquePtrGetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest,
    UniquePtrGetString8ValueFromMapTestHandlesErrorValueTest, UniquePtrGetString8ValueFromMapTestHandlesMissingKeyTest,
    UniquePtrGetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest,
    UniquePtrGetString8ValueFromMapTestInvalidMessageTest, UniquePtrGetString8ValueFromMapTestRejectsDuplicateKeysTest,
    UniquePtrGetString8ValueFromMapTestRejectsNestedStructuresTest,
    UniquePtrGetString8ValueFromMapTestRejectsString16ValuesTest,
    UniquePtrGetString8ValueFromMapTestRejectsTruncatedMapTest, UniquePtrHasKeyInMapTestAllowsDuplicateKeysTest,
    UniquePtrHasKeyInMapTestAllowsNestedStructuresTest, UniquePtrHasKeyInMapTestFindsKeySuccessfullyTest,
    UniquePtrHasKeyInMapTestHandlesErrorValueTest, UniquePtrHasKeyInMapTestHandlesMissingKeyTest,
    UniquePtrHasKeyInMapTestHandlesTruncationTest, UniquePtrHasKeyInMapTestInvalidMessageTest,
    UniquePtrHasKeyInMapTestWorksWithVariousValueTypesTest, UniquePtrIsCBORMessageSomeSmokeTestsTest,
    UniquePtrJSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest,
    UniquePtrJSONToCBOREncoderTestSevenBitStringsTest, UniquePtrJsonCborRoundtripEncodingDecodingTest,
    UniquePtrJsonCborRoundtripMoreRoundtripExamplesTest, UniquePtrParseCBORTestEnvelopeContentsLengthMismatchTest,
    UniquePtrParseCBORTestEnvelopeEncodingBySpecTest, UniquePtrParseCBORTestEnvelopeEncodingLegacyTest,
    UniquePtrParseCBORTestInvalidBinaryErrorTest, UniquePtrParseCBORTestInvalidDoubleErrorTest,
    UniquePtrParseCBORTestInvalidMapKeyErrorTest, UniquePtrParseCBORTestInvalidSignedErrorTest,
    UniquePtrParseCBORTestInvalidString16ErrorTest, UniquePtrParseCBORTestInvalidString8ErrorTest,
    UniquePtrParseCBORTestNoEmptyEnvelopesAllowedTest, UniquePtrParseCBORTestNoInputErrorTest,
    UniquePtrParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest, UniquePtrParseCBORTestParseCBORHelloWorldTest,
    UniquePtrParseCBORTestParseEmptyCBORMessageTest, UniquePtrParseCBORTestStackLimitExceededErrorTest,
    UniquePtrParseCBORTestTrailingJunkTest, UniquePtrParseCBORTestUTF8IsSupportedInKeysTest,
    UniquePtrParseCBORTestUnexpectedEofExpectedValueErrorTest, UniquePtrParseCBORTestUnexpectedEofInArrayErrorTest,
    UniquePtrParseCBORTestUnexpectedEofInMapErrorTest, UniquePtrParseCBORTestUnsupportedValueErrorTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_string_string, add_string_string_copy, string};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairString, vector};
use crate::src::base::logging::check_eq;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::eq;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, PredicateFormatterFromMatcher, assert_that, double_eq, elements_are_array,
    elements_are_array_vector, expect_that_2, expect_that_3, expect_that_5, make_predicate_formatter_from_matcher,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2,
    expect_eq, expect_eq_2, expect_eq_3, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{EqMatcher, Matcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_30, SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::TypesI8CharTraits;
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, EnvelopeHeader, MajorType, append_string8_entry_to_cbor_map,
    check_cbor_message, encode_binary, encode_double, encode_false, encode_from_latin1, encode_from_utf16,
    encode_indefinite_length_array_start, encode_indefinite_length_map_start, encode_int32, encode_null, encode_stop,
    encode_string16, encode_string8, encode_true, get_string8_value_from_map, has_key_in_map, is_cbor_message,
    new_cbor_encoder, parse_cbor, write_token_start,
};
use crate::third_party::inspector_protocol::crdtp::json::{new_json_encoder_string, parse_json};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};
use crate::third_party::inspector_protocol::crdtp::test_platform_v8::utf16_to_utf8;
use crate::third_party::libc__::src::src::string::{to_string, to_string_f64};
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// Detecting CBOR content
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCBORMessageSomeSmokeTestsTest {
    pub base: Test,
}

rt::derives!(IsCBORMessageSomeSmokeTestsTest, base: Test);

impl IsCBORMessageSomeSmokeTestsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, empty = vector::<u8, allocator<u8>>::new());
        expect_false!(
            is_cbor_message(span_from_vector(empty.p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"IsCBORMessage(SpanFrom(empty))",
            34
        );
        rt::scoped!(vector<u8, allocator<u8>>, hello = vector::from_initializer_list(initializer_list::<u8>::of(&[b'H', b'e', b'l', b'o', b' ', b't', b'h', b'e', b'r', b'e', b'!'])));
        expect_false!(
            is_cbor_message(span_from_vector(hello.p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"IsCBORMessage(SpanFrom(hello))",
            37
        );
        rt::scoped!(vector<u8, allocator<u8>>, example = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 0])));
        expect_true!(
            is_cbor_message(span_from_vector(example.p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"IsCBORMessage(SpanFrom(example))",
            39
        );
        rt::scoped!(vector<u8, allocator<u8>>, one = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 1, 1])));
        expect_true_2!(
            is_cbor_message(span_from_vector(one.p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"IsCBORMessage(SpanFrom(one))",
            41
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IsCBORMessage".p(), rt::zeroed!(allocator<i8>))).0),
            c"SomeSmokeTests".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    32,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                32,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                32,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIsCBORMessageSomeSmokeTestsTest>(
                    TestFactoryImpl::<IsCBORMessageSomeSmokeTestsTest>::new_is_cbor_message_some_smoke_tests_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IsCBORMessageSomeSmokeTestsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IS_CBOR_MESSAGE_SOME_SMOKE_TESTS_TEST_VTABLE));
        // =============================================================================
        // Detecting CBOR content
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCBORMessageSomeSmokeTestsTestVtable {
    pub destroy: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest),
    pub delete: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest),
    pub set_up: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest),
    pub tear_down: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest),
    pub test_body: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest),
    pub setup: unsafe fn(*mut IsCBORMessageSomeSmokeTestsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IS_CBOR_MESSAGE_SOME_SMOKE_TESTS_TEST_VTABLE: rt::Const<(
    rt::VTable<IsCBORMessageSomeSmokeTestsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsCBORMessageSomeSmokeTestsTestVtable {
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
pub struct CheckCBORMessageSmallestValidExampleTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageSmallestValidExampleTest, base: Test);

impl CheckCBORMessageSmallestValidExampleTest {
    pub unsafe fn test_body(&self) {
        // The smallest example that we consider valid for this lightweight check is
        // an empty dictionary inside of an envelope.
        rt::scoped!(vector<u8, allocator<u8>>, empty_dict = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        let status = check_cbor_message(span_from_vector(empty_dict.p()));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    50,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_smallest_valid_example_test_test_info() {
    *CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0), c"SmallestValidExample".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 44), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageSmallestValidExampleTest>(TestFactoryImpl::<CheckCBORMessageSmallestValidExampleTest>::new_check_cbor_message_smallest_valid_example_test())).0).release().cast())
    };
}

impl CheckCBORMessageSmallestValidExampleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageSmallestValidExampleTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest),
    pub delete: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest),
    pub setup: unsafe fn(*mut CheckCBORMessageSmallestValidExampleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_SMALLEST_VALID_EXAMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageSmallestValidExampleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageSmallestValidExampleTestVtable {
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
pub struct CheckCBORMessageValidCBORButNotValidMessageTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageValidCBORButNotValidMessageTest, base: Test);

impl CheckCBORMessageValidCBORButNotValidMessageTest {
    pub unsafe fn test_body(&self) {
        // The CBOR parser supports parsing values that aren't messages. E.g., this is
        // the encoded unsigned int 7 (CBOR really encodes it as a single byte with
        // value 7).
        rt::scoped!(vector<u8, allocator<u8>>, not_a_message = vector::from_initializer_list(initializer_list::<u8>::of(&[7])));
        // Show that the parser (happily) decodes it into JSON
        rt::scoped!(string, json = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(json.p(), status.p()));
        parse_cbor(span_from_vector(not_a_message.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 65);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 2], string, ()>(c"\"7\"".p(), c"json".p(), Ptr::new(rt::literal(b"7\0")), json.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // ... but it's not a message.
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_START_BYTE, 0));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(
                gtest_ar.p(),
                c"CheckCBORMessage(SpanFrom(not_a_message))".p(),
                Ptr::to(&mut check_cbor_message(span_from_vector(not_a_message.p()))),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    70,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_valid_cbor_but_not_valid_message_test_test_info() {
    *CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0), c"ValidCBORButNotValidMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 53)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 53), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 53), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageValidCBORButNotValidMessageTest>(TestFactoryImpl::<CheckCBORMessageValidCBORButNotValidMessageTest>::new_check_cbor_message_valid_cbor_but_not_valid_message_test())).0).release().cast())
    };
}

impl CheckCBORMessageValidCBORButNotValidMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageValidCBORButNotValidMessageTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest),
    pub delete: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest),
    pub setup: unsafe fn(*mut CheckCBORMessageValidCBORButNotValidMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_VALID_CBOR_BUT_NOT_VALID_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageValidCBORButNotValidMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageValidCBORButNotValidMessageTestVtable {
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
pub struct CheckCBORMessageEmptyMessageTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageEmptyMessageTest, base: Test);

impl CheckCBORMessageEmptyMessageTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, empty = vector::<u8, allocator<u8>>::new());
        let status = check_cbor_message(span_from_vector(empty.p()));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    76,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_empty_message_test_test_info() {
    *CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyMessage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    73,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                73,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageEmptyMessageTest>(
                    TestFactoryImpl::<CheckCBORMessageEmptyMessageTest>::new_check_cbor_message_empty_message_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CheckCBORMessageEmptyMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageEmptyMessageTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageEmptyMessageTest),
    pub delete: unsafe fn(*mut CheckCBORMessageEmptyMessageTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageEmptyMessageTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageEmptyMessageTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageEmptyMessageTest),
    pub setup: unsafe fn(*mut CheckCBORMessageEmptyMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_EMPTY_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageEmptyMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageEmptyMessageTestVtable {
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
pub struct CheckCBORMessageInvalidStartByteTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageInvalidStartByteTest, base: Test);

impl CheckCBORMessageInvalidStartByteTest {
    pub unsafe fn test_body(&self) {
        // Here we test that some actual json, which usually starts with {, is not
        // considered CBOR. CBOR messages must start with 0xd8, 0x5a, the envelope
        // start bytes.
        let status = check_cbor_message(span_from(c"{\"msg\": \"Hello, world.\"}".p()));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_START_BYTE, 0));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    84,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_invalid_start_byte_test_test_info() {
    *CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidStartByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 79), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageInvalidStartByteTest>(TestFactoryImpl::<CheckCBORMessageInvalidStartByteTest>::new_check_cbor_message_invalid_start_byte_test())).0).release().cast())
    };
}

impl CheckCBORMessageInvalidStartByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageInvalidStartByteTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest),
    pub delete: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest),
    pub setup: unsafe fn(*mut CheckCBORMessageInvalidStartByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_INVALID_START_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageInvalidStartByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageInvalidStartByteTestVtable {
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
pub struct CheckCBORMessageInvalidEnvelopesTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageInvalidEnvelopesTest, base: Test);

impl CheckCBORMessageInvalidEnvelopesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a])));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CheckCBORMessage(SpanFrom(bytes))".p(),
                    Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        90,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        bytes.assign_initializer_list_initializer_list_3(initializer_list::<u8>::of(&[0xd8, 0x5a, 0]));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CheckCBORMessage(SpanFrom(bytes))".p(),
                    Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        93,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        bytes.assign_initializer_list_initializer_list_3(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0]));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 4));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CheckCBORMessage(SpanFrom(bytes))".p(),
                    Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        96,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        bytes.assign_initializer_list_initializer_list_3(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0]));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(
                    gtest_ar.p(),
                    c"CheckCBORMessage(SpanFrom(bytes))".p(),
                    Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        bytes.assign_initializer_list_initializer_list_3(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 0]));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, 6));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(
                gtest_ar.p(),
                c"CheckCBORMessage(SpanFrom(bytes))".p(),
                Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    102,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_invalid_envelopes_test_test_info() {
    *CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidEnvelopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 87), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageInvalidEnvelopesTest>(TestFactoryImpl::<CheckCBORMessageInvalidEnvelopesTest>::new_check_cbor_message_invalid_envelopes_test())).0).release().cast())
    };
}

impl CheckCBORMessageInvalidEnvelopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageInvalidEnvelopesTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest),
    pub delete: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest),
    pub setup: unsafe fn(*mut CheckCBORMessageInvalidEnvelopesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_INVALID_ENVELOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageInvalidEnvelopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageInvalidEnvelopesTestVtable {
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
pub struct CheckCBORMessageMapStartExpectedTest {
    pub base: Test,
}

rt::derives!(CheckCBORMessageMapStartExpectedTest, base: Test);

impl CheckCBORMessageMapStartExpectedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 1])));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 6));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(
                gtest_ar.p(),
                c"CheckCBORMessage(SpanFrom(bytes))".p(),
                Ptr::to(&mut check_cbor_message(span_from_vector(bytes.p()))),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    108,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_check_cbor_message_map_start_expected_test_test_info() {
    *CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CheckCBORMessage".p(), rt::zeroed!(allocator<i8>))).0), c"MapStartExpected".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 105), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCheckCBORMessageMapStartExpectedTest>(TestFactoryImpl::<CheckCBORMessageMapStartExpectedTest>::new_check_cbor_message_map_start_expected_test())).0).release().cast())
    };
}

impl CheckCBORMessageMapStartExpectedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckCBORMessageMapStartExpectedTestVtable {
    pub destroy: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest),
    pub delete: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest),
    pub set_up: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest),
    pub tear_down: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest),
    pub test_body: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest),
    pub setup: unsafe fn(*mut CheckCBORMessageMapStartExpectedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CHECK_CBOR_MESSAGE_MAP_START_EXPECTED_TEST_VTABLE: rt::Const<(
    rt::VTable<CheckCBORMessageMapStartExpectedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckCBORMessageMapStartExpectedTestVtable {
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
// Encoding individual CBOR items
// cbor::CBORTokenizer - for parsing individual CBOR items
// =============================================================================

///
/// encode_int32 / CBORTokenTag::INT32
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtrips23Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtrips23Test, base: Test);

impl EncodeDecodeInt32TestRoundtrips23Test {
    pub unsafe fn test_body(&self) {
        // This roundtrips the int32_t value 23 through the pair of encode_int32 /
        // CBORTokenizer; this is interesting since 23 is encoded as a single byte.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(23, encoded.p());
        // first three bits: major type = 0; remaining five bits: additional info =
        // value 23.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 1> { __elems: [23] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 1>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        126,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            130
        );
        expect_eq!(
            Ptr::to(&mut 23),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"23",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            131
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            133
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips23_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"Roundtrips23".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 119), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtrips23Test>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtrips23Test>::new_encode_decode_int32_test_roundtrips23_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtrips23Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_VTABLE));
        // =============================================================================
        // Encoding individual CBOR items
        // cbor::CBORTokenizer - for parsing individual CBOR items
        // =============================================================================

        //
        // encode_int32 / CBORTokenTag::INT32
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtrips23TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtrips23Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS23_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtrips23TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtrips23TestVtable {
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
pub struct EncodeDecodeInt32TestRoundtripsUint8Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsUint8Test, base: Test);

impl EncodeDecodeInt32TestRoundtripsUint8Test {
    pub unsafe fn test_body(&self) {
        // This roundtrips the int32_t value 42 through the pair of encode_int32 /
        // CBORTokenizer. This is different from Roundtrip23 because 42 is encoded
        // in an extra byte after the initial one.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(42, encoded.p());
        // first three bits: major type = 0;
        // remaining five bits: additional info = 24, indicating payload is uint8.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 2> { __elems: [24, 42] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 2>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        144,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            148
        );
        expect_eq!(
            Ptr::to(&mut 42),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"42",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            149
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            151
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_uint8_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsUint8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 136), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsUint8Test>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsUint8Test>::new_encode_decode_int32_test_roundtrips_uint8_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsUint8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsUint8TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT8_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsUint8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsUint8TestVtable {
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
pub struct EncodeDecodeInt32TestRoundtripsUint16Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsUint16Test, base: Test);

impl EncodeDecodeInt32TestRoundtripsUint16Test {
    pub unsafe fn test_body(&self) {
        // 500 is encoded as a uint16 after the initial byte.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(500, encoded.p());
        // 1 for initial byte, 2 for uint16.
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut encoded.size()),
            u32,
            usize,
            c"3u",
            c"encoded.size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            159
        );
        // first three bits: major type = 0;
        // remaining five bits: additional info = 25, indicating payload is uint16.
        expect_eq!(
            Ptr::to(&mut 25),
            encoded.index_mut(0),
            i32,
            u8,
            c"25",
            c"encoded[0]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            162
        );
        expect_eq!(
            Ptr::to(&mut 1),
            encoded.index_mut(1),
            i32,
            u8,
            c"0x01",
            c"encoded[1]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            163
        );
        expect_eq!(
            Ptr::to(&mut 0xf4),
            encoded.index_mut(2),
            i32,
            u8,
            c"0xf4",
            c"encoded[2]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            164
        );
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            168
        );
        expect_eq!(
            Ptr::to(&mut 500),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"500",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            169
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            171
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_uint16_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsUint16".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 154)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 154), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsUint16Test>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsUint16Test>::new_encode_decode_int32_test_roundtrips_uint16_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsUint16Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsUint16TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsUint16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_UINT16_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsUint16TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsUint16TestVtable {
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
pub struct EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsInt32MaxTest, base: Test);

impl EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    pub unsafe fn test_body(&self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 after the initial byte.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(i32::MAX, encoded.p());
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 0;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 5> { __elems: [26, 0x7f, 0xff, 0xff, 0xff] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 5>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        183,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut i32::MAX),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::max()",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            188
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            190
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_int32_max_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsInt32Max".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 174), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsInt32MaxTest>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsInt32MaxTest>::new_encode_decode_int32_test_roundtrips_int32_max_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsInt32MaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsInt32MaxTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsInt32MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsInt32MaxTestVtable {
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
pub struct EncodeDecodeInt32TestRoundtripsInt32MinTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsInt32MinTest, base: Test);

impl EncodeDecodeInt32TestRoundtripsInt32MinTest {
    pub unsafe fn test_body(&self) {
        // std::numeric_limits<int32_t> is encoded as a uint32 (4 unsigned bytes)
        // after the initial byte, which effectively carries the sign by
        // designating the token as NEGATIVE.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(i32::MIN, encoded.p());
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 1;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 5> { __elems: [(1 << 5) | 26, 0x7f, 0xff, 0xff, 0xff] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 5>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        203,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            207
        );
        expect_eq!(
            Ptr::to(&mut i32::MIN),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"std::numeric_limits<int32_t>::min()",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            208
        );
        // It's nice to see how the min int32 value reads in hex:
        // That is, -1 minus the unsigned payload (0x7fffffff, see above).
        let expected: i32 = -1 - 0x7fffffff;
        expect_eq!(
            expected.p(),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"expected",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            212
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            214
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_int32_min_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsInt32Min".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 193), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsInt32MinTest>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsInt32MinTest>::new_encode_decode_int32_test_roundtrips_int32_min_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsInt32MinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsInt32MinTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsInt32MinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_INT32_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsInt32MinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsInt32MinTestVtable {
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
pub struct EncodeDecodeInt32TestCantRoundtripUint32Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestCantRoundtripUint32Test, base: Test);

impl EncodeDecodeInt32TestCantRoundtripUint32Test {
    pub unsafe fn test_body(&self) {
        // 0xdeadbeef is a value which does not fit below
        // std::numerical_limits<int32_t>::max(), so we can't encode
        // it with encode_int32. However, CBOR does support this, so we
        // encode it here manually with the internal routine, just to observe
        // that it's considered an invalid int32 by CBORTokenizer.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        write_token_start(MajorType::UNSIGNED, 0xdeadbeef, encoded.p());
        // 1 for initial byte, 4 for the uint32.
        // first three bits: major type = 0;
        // remaining five bits: additional info = 26, indicating payload is uint32.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 5> { __elems: [26, 0xde, 0xad, 0xbe, 0xef] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 5>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        230,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Now try to decode; we treat this as an invalid INT32.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        // 0xdeadbeef is > std::numerical_limits<int32_t>::max().
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::ERROR_VALUE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::ERROR_VALUE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            235
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_INT32, 0));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"tokenizer.Status()".p(), Ptr::to(&mut tokenizer.status()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    236,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_cant_roundtrip_uint32_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"CantRoundtripUint32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 217), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestCantRoundtripUint32Test>(TestFactoryImpl::<EncodeDecodeInt32TestCantRoundtripUint32Test>::new_encode_decode_int32_test_cant_roundtrip_uint32_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestCantRoundtripUint32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestCantRoundtripUint32TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestCantRoundtripUint32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_CANT_ROUNDTRIP_UINT32_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestCantRoundtripUint32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestCantRoundtripUint32TestVtable {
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
pub struct EncodeDecodeInt32TestDecodeErrorCasesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestDecodeErrorCasesTest, base: Test);

impl EncodeDecodeInt32TestDecodeErrorCasesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase, allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>>, tests = {
            rt::temp!(t, [EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase; 6]);
            let a = t.p().cast::<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>();
            let mut t_2: [u8; 1] = [24];
            *a.m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_2.p().raw())), msg: string::with_value(c"additional info = 24 would require 1 byte of payload (but it's 0)".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_3: [u8; 4] = [27, 0xaa, 0xbb, 0xcc];
            *a.add(1).m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_3.p().raw())), msg: string::with_value(c"additional info = 27 would require 8 bytes of payload (but it's 3)".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_4: [u8; 1] = [29];
            *a.add(2).m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_4.p().raw())), msg: string::with_value(c"additional info = 29 isn't recognized".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_5: [u8; 9] = [(1 << 5) | 27, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
            *a.add(3).m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_5.p().raw())), msg: string::with_value(c"Max UINT64 payload is outside the allowed range".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_6: [u8; 5] = [(1 << 5) | 26, 0xff, 0xff, 0xff, 0xff];
            *a.add(4).m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_6.p().raw())), msg: string::with_value(c"Max UINT32 payload is outside the allowed range".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_7: [u8; 5] = [(1 << 5) | 26, 0x80, 0, 0, 0];
            *a.add(5).m() = EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_7.p().raw())), msg: string::with_value(c"UINT32 payload w/ high bit set is outside the allowed range".p(), rt::zeroed!(allocator<i8>)) };
            vector::from_initializer_list_initializer_list(initializer_list::<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>::of(t.live().raw()))
        });
        for test in rt::each(tests.begin_mut().__i, tests.end_mut().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    260,
                    test.msg.p()
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(test.data.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::ERROR_VALUE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::ERROR_VALUE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                262
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_INT32, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"tokenizer.Status()".p(), Ptr::to(&mut tokenizer.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        263,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_decode_error_cases_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"DecodeErrorCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 239), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestDecodeErrorCasesTest>(TestFactoryImpl::<EncodeDecodeInt32TestDecodeErrorCasesTest>::new_encode_decode_int32_test_decode_error_cases_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    pub data: vector<u8, allocator<u8>>,
    pub msg: string,
}

impl EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { data: vector::new_copy(other.data.p()), msg: string::new_copy(other.msg.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.msg.destroy();
        self.data.destroy();
    }
}

impl rt::Destroy for EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase) {
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase::destroy(&*this)
    }
}

impl EncodeDecodeInt32TestDecodeErrorCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestDecodeErrorCasesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestDecodeErrorCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_DECODE_ERROR_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestDecodeErrorCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestDecodeErrorCasesTestVtable {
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

rt::forward!(EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase as NewWithZone<Ptr<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>, false, (), (), (), false>: new(other: Ptr<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsMinus24Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsMinus24Test, base: Test);

impl EncodeDecodeInt32TestRoundtripsMinus24Test {
    pub unsafe fn test_body(&self) {
        // This roundtrips the int32_t value -24 through the pair of encode_int32 /
        // CBORTokenizer; this is interesting since -24 is encoded as
        // a single byte as NEGATIVE, and it tests the specific encoding
        // (note how for unsigned the single byte covers values up to 23).
        // Additional examples are covered in RoundtripsAdditionalExamples.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_int32(-24, encoded.p());
        // first three bits: major type = 1; remaining five bits: additional info =
        // value 23.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 1> { __elems: [(1 << 5) | 23] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 1>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        277,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::INT32),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::INT32",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            281
        );
        expect_eq!(
            Ptr::to(&mut -24),
            Ptr::to(&mut tokenizer.get_int32()),
            i32,
            i32,
            c"-24",
            c"tokenizer.GetInt32()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            282
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            284
        );
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_minus24_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsMinus24".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 267), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsMinus24Test>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsMinus24Test>::new_encode_decode_int32_test_roundtrips_minus24_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsMinus24Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsMinus24TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test),
    pub setup: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsMinus24Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_MINUS24_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsMinus24TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsMinus24TestVtable {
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
pub struct EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest, base: Test);

impl EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<i32, allocator<i32>>, examples = vector::from_initializer_list(initializer_list::<i32>::of(&[-1, -10, -24, -25, -300, -30000, -300 * 1000, -1000 * 1000, -1000 * 1000 * 1000, i32::MIN])));
        for example in rt::values(examples.begin_mut().__i, examples.end_mut().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::scoped!(string, t = string::with_value(c"example ".p(), rt::zeroed!(allocator<i8>)));
                rt::temp!(t_2, string);
                rt::object!(
                    string,
                    t_3 = add_string_string(t.p(), {
                        to_string(t_2.p().raw(), example);
                        t_2.live()
                    })
                );
                gtest_trace.construct_string(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 299, t_3);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
            encode_int32(example, encoded.p());
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::INT32),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::INT32",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                303
            );
            expect_eq!(
                example.p(),
                Ptr::to(&mut tokenizer.get_int32()),
                i32,
                i32,
                c"example",
                c"tokenizer.GetInt32()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                304
            );
            tokenizer.next();
            expect_eq_2!(
                Ptr::to(&mut CBORTokenTag::DONE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::DONE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                306
            );
        }
    }
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_int32_test_roundtrips_additional_negative_examples_test_test_info() {
    *ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeInt32Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsAdditionalNegativeExamples".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 287)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 287), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 287), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest>(TestFactoryImpl::<EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest>::new_encode_decode_int32_test_roundtrips_additional_negative_examples_test())).0).release().cast())
    };
}

impl EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest),
    pub delete: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest),
    pub setup: unsafe fn(
        *mut EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_INT32_TEST_ROUNDTRIPS_ADDITIONAL_NEGATIVE_EXAMPLES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeInt32TestRoundtripsAdditionalNegativeExamplesTestVtable {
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

///
/// encode_string16 / CBORTokenTag::STRING16
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsEmptyTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeString16TestRoundtripsEmptyTest, base: Test);

impl EncodeDecodeString16TestRoundtripsEmptyTest {
    pub unsafe fn test_body(&self) {
        // This roundtrips the empty utf16 string through the pair of encode_string16 /
        // CBORTokenizer.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_string16(span::new(), encoded.p());
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut encoded.size()),
            u32,
            usize,
            c"1u",
            c"encoded.size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            318
        );
        // first three bits: major type = 2; remaining five bits: additional info =
        // size 0.
        expect_eq!(
            Ptr::to(&mut (2 << 5)),
            encoded.index_mut(0),
            i32,
            u8,
            c"2 << 5",
            c"encoded[0]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            321
        );
        // Reverse direction: decode with CBORTokenizer.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING16),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING16",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            325
        );
        let decoded_string16_wirerep = tokenizer.get_string16_wire_rep();
        expect_true!(
            decoded_string16_wirerep.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"decoded_string16_wirerep.empty()",
            327
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            329
        );
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips_empty_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString16Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 313)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 313), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 313), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString16TestRoundtripsEmptyTest>(TestFactoryImpl::<EncodeDecodeString16TestRoundtripsEmptyTest>::new_encode_decode_string16_test_roundtrips_empty_test())).0).release().cast())
    };
}

impl EncodeDecodeString16TestRoundtripsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_VTABLE));
        //
        // encode_string16 / CBORTokenTag::STRING16
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsEmptyTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest),
    pub delete: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest),
    pub set_up: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest),
    pub test_body: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest),
    pub setup: unsafe fn(*mut EncodeDecodeString16TestRoundtripsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16TestRoundtripsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString16TestRoundtripsEmptyTestVtable {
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

/// On the wire, we STRING16 is encoded as little endian (least
/// significant byte first). The host may or may not be little endian,
/// so this routine follows the advice in
/// https://commandcenter.blogspot.com/2012/04/byte-order-fallacy.html.
pub unsafe fn string16_wire_rep_to_host(ret: Ptr<vector<u16, allocator<u16>>>, in_: span<u8>) {
    // must be even number of bytes.
    check_eq!(in_.size() & 1, 0, c"in.size() & 1 == 0u");
    *ret.m() = vector::new();
    let _host_out = rt::guard(ret);
    let mut ii: usize = 0;
    while ii < in_.size() {
        ret.push_back_move(((*in_.index(ii + 1) as u16) << 8) | *in_.index(ii) as u16);
        ii = ii.wrapping_add(2);
    }
    core::mem::forget(_host_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsHelloWorldTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeString16TestRoundtripsHelloWorldTest, base: Test);

impl EncodeDecodeString16TestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(&self) {
        // This roundtrips the hello world message which is given here in utf16
        // characters. 0xd83c, 0xdf0e: UTF16 encoding for the "Earth Globe Americas"
        // character, 🌎.
        let mut msg = array::<u16, 10> {
            __elems: [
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
            ],
        };
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_string16(span::from_array_mut(msg.p()), encoded.p());
        // This will be encoded as BYTE_STRING of length 20, so the 20 is encoded in
        // the additional info part of the initial byte. Payload is two bytes for each
        // UTF16 character.
        // major type=
        // additional info=
        let initial_byte: u8 = (2 << 5) | 20;
        let encoded_expected = array::<u8, 21> {
            __elems: [
                initial_byte,
                b'H',
                0,
                b'e',
                0,
                b'l',
                0,
                b'l',
                0,
                b'o',
                0,
                b',',
                0,
                b' ',
                0,
                0x3c,
                0xd8,
                0x0e,
                0xdf,
                b'.',
                0,
            ],
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u8>, t = elements_are_array::<u8, 21>(encoded_expected.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t)
                );
                t_2.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        360,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING16),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING16",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            364
        );
        rt::object!(vector<u16, allocator<u16>>, decoded = string16_wire_rep_to_host(tokenizer.get_string16_wire_rep()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u16>, t = elements_are_array::<u16, 10>(msg.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u16>>(t)
                );
                t_2.call_2::<vector<u16, allocator<u16>>, (), (), 0>(gtest_ar.p(), c"decoded".p(), decoded);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        367,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            369
        );
        // For bonus points, we look at the decoded message in UTF8 as well so we can
        // easily see it on the terminal screen.
        rt::object!(string, utf8_decoded = utf16_to_utf8(span_from_vector(decoded)));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"Hello, 🌎.\"".p(), c"utf8_decoded".p(), c"Hello, 🌎.".p().cast(), utf8_decoded));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    374,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString16Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsHelloWorld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 345), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString16TestRoundtripsHelloWorldTest>(TestFactoryImpl::<EncodeDecodeString16TestRoundtripsHelloWorldTest>::new_encode_decode_string16_test_roundtrips_hello_world_test())).0).release().cast())
    };
}

impl EncodeDecodeString16TestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtripsHelloWorldTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest),
    pub delete: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest),
    pub set_up: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest),
    pub test_body: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest),
    pub setup: unsafe fn(*mut EncodeDecodeString16TestRoundtripsHelloWorldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16TestRoundtripsHelloWorldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString16TestRoundtripsHelloWorldTestVtable {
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
pub struct EncodeDecodeString16TestRoundtrips500Test {
    pub base: Test,
}

rt::derives!(EncodeDecodeString16TestRoundtrips500Test, base: Test);

impl EncodeDecodeString16TestRoundtrips500Test {
    pub unsafe fn test_body(&self) {
        // We roundtrip a message that has 250 16 bit values. Each of these are just
        // set to their index. 250 is interesting because the cbor spec uses a
        // BYTE_STRING of length 500 for one of their examples of how to encode the
        // start of it (section 2.1) so it's easy for us to look at the first three
        // bytes closely.
        rt::scoped!(vector<u16, allocator<u16>>, two_fifty = vector::<u16, allocator<u16>>::new());
        let mut ii: u16 = 0;
        while ii < 250 {
            two_fifty.push_back_copy(ii);
            ii = ii.wrapping_add(1);
        }
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_string16(span::from_value_vector_ref(two_fifty.p()), encoded.p());
        expect_eq!(
            Ptr::to(&mut (3 + 250 * 2)),
            Ptr::to(&mut encoded.size()),
            u32,
            usize,
            c"3u + 250u * 2",
            c"encoded.size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            388
        );
        // Now check the first three bytes:
        // Major type: 2 (BYTE_STRING)
        // Additional information: 25, indicating size is represented by 2 bytes.
        // Bytes 1 and 2 encode 500 (0x01f4).
        expect_eq!(
            Ptr::to(&mut ((2 << 5) | 25)),
            encoded.index_mut(0),
            i32,
            u8,
            c"2 << 5 | 25",
            c"encoded[0]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            393
        );
        expect_eq!(
            Ptr::to(&mut 1),
            encoded.index_mut(1),
            i32,
            u8,
            c"0x01",
            c"encoded[1]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            394
        );
        expect_eq!(
            Ptr::to(&mut 0xf4),
            encoded.index_mut(2),
            i32,
            u8,
            c"0xf4",
            c"encoded[2]",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            395
        );
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING16),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING16",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            399
        );
        rt::object!(vector<u16, allocator<u16>>, decoded = string16_wire_rep_to_host(tokenizer.get_string16_wire_rep()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u16>, t = elements_are_array_vector::<u16>(two_fifty.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u16>>(t)
                );
                t_2.call_2::<vector<u16, allocator<u16>>, (), (), 0>(gtest_ar.p(), c"decoded".p(), decoded);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        402,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            404
        );
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_roundtrips500_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString16Test".p(), rt::zeroed!(allocator<i8>))).0), c"Roundtrips500".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 377)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 377), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 377), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString16TestRoundtrips500Test>(TestFactoryImpl::<EncodeDecodeString16TestRoundtrips500Test>::new_encode_decode_string16_test_roundtrips500_test())).0).release().cast())
    };
}

impl EncodeDecodeString16TestRoundtrips500Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestRoundtrips500TestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test),
    pub delete: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test),
    pub set_up: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test),
    pub tear_down: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test),
    pub test_body: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test),
    pub setup: unsafe fn(*mut EncodeDecodeString16TestRoundtrips500Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING16_TEST_ROUNDTRIPS500_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16TestRoundtrips500TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString16TestRoundtrips500TestVtable {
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
pub struct EncodeDecodeString16TestErrorCasesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeString16TestErrorCasesTest, base: Test);

impl EncodeDecodeString16TestErrorCasesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase, allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>>, tests = {
            rt::temp!(t, [EncodeDecodeString16TestErrorCasesTestTestBodyTestCase; 4]);
            let a_2 = t.p().cast::<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>();
            let mut t_2: [u8; 2] = [(2 << 5) | 1, b'a'];
            *a_2.m() = EncodeDecodeString16TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_2.p().raw())), msg: string::with_value(c"length must be divisible by 2 (but it's 1)".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_3: [u8; 1] = [(2 << 5) | 29];
            *a_2.add(1).m() = EncodeDecodeString16TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_3.p().raw())), msg: string::with_value(c"additional info = 29 isn't recognized".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_4: [u8; 9] = [(2 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            *a_2.add(2).m() = EncodeDecodeString16TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_4.p().raw())), msg: string::with_value(c"length (9) points just past the end of the test case".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_5: [u8; 12] = [(2 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            *a_2.add(3).m() = EncodeDecodeString16TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_5.p().raw())), msg: string::with_value(c"large length pointing past the end of the test case".p(), rt::zeroed!(allocator<i8>)) };
            vector::from_initializer_list_initializer_list(initializer_list::<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>::of(t.live().raw()))
        });
        for test in rt::each(tests.begin_mut().__i, tests.end_mut().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    422,
                    test.msg.p()
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(test.data.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::ERROR_VALUE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::ERROR_VALUE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                424
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_STRING16, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"tokenizer.Status()".p(), Ptr::to(&mut tokenizer.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        425,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string16_test_error_cases_test_test_info() {
    *ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString16Test".p(), rt::zeroed!(allocator<i8>))).0), c"ErrorCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 407)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 407), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 407), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString16TestErrorCasesTest>(TestFactoryImpl::<EncodeDecodeString16TestErrorCasesTest>::new_encode_decode_string16_test_error_cases_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    pub data: vector<u8, allocator<u8>>,
    pub msg: string,
}

impl EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { data: vector::new_copy(other.data.p()), msg: string::new_copy(other.msg.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.msg.destroy();
        self.data.destroy();
    }
}

impl rt::Destroy for EncodeDecodeString16TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString16TestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase::destroy(&*this)
    }
}

impl EncodeDecodeString16TestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString16TestErrorCasesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest),
    pub delete: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest),
    pub setup: unsafe fn(*mut EncodeDecodeString16TestErrorCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING16_TEST_ERROR_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString16TestErrorCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString16TestErrorCasesTestVtable {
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

rt::forward!(EncodeDecodeString16TestErrorCasesTestTestBodyTestCase as NewWithZone<Ptr<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>, false, (), (), (), false>: new(other: Ptr<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>) -> Self = Self::new_copy);

///
/// encode_string8 / CBORTokenTag::STRING8
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestRoundtripsHelloWorldTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeString8TestRoundtripsHelloWorldTest, base: Test);

impl EncodeDecodeString8TestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(&self) {
        // This roundtrips the hello world message which is given here in utf8
        // characters. 🌎 is a four byte utf8 character.
        rt::scoped!(string, utf8_msg = string::with_value(c"Hello, 🌎.".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::<u8, allocator<u8>>::with_first_first_3(utf8_msg.begin_mut(), utf8_msg.end_mut()));
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_string8(span_from_string(utf8_msg.p()), encoded.p());
        // This will be encoded as STRING of length 12, so the 12 is encoded in
        // the additional info part of the initial byte. Payload is one byte per
        // utf8 byte.
        // major type=
        // additional info=
        let initial_byte: u8 = (3 << 5) | 12;
        let encoded_expected = array::<u8, 13> {
            __elems: [initial_byte, b'H', b'e', b'l', b'l', b'o', b',', b' ', 0xF0, 0x9f, 0x8c, 0x8e, b'.'],
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u8>, t = elements_are_array::<u8, 13>(encoded_expected.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t)
                );
                t_2.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        446,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Now decode to complete the roundtrip.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING8",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            450
        );
        rt::scoped!(vector<u8, allocator<u8>>, decoded = vector::with_first_first_wrap_iter(tokenizer.get_string8().begin(), tokenizer.get_string8().end()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u8>, t = elements_are_array_vector::<u8>(msg.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t)
                );
                t_2.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"decoded".p(), decoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        453,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            455
        );
    }
}

pub static ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_string8_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString8Test".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsHelloWorld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 432)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 432), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 432), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString8TestRoundtripsHelloWorldTest>(TestFactoryImpl::<EncodeDecodeString8TestRoundtripsHelloWorldTest>::new_encode_decode_string8_test_roundtrips_hello_world_test())).0).release().cast())
    };
}

impl EncodeDecodeString8TestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE));
        //
        // encode_string8 / CBORTokenTag::STRING8
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestRoundtripsHelloWorldTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest),
    pub delete: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest),
    pub set_up: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest),
    pub test_body: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest),
    pub setup: unsafe fn(*mut EncodeDecodeString8TestRoundtripsHelloWorldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING8_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString8TestRoundtripsHelloWorldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString8TestRoundtripsHelloWorldTestVtable {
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
pub struct EncodeDecodeString8TestErrorCasesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeString8TestErrorCasesTest, base: Test);

impl EncodeDecodeString8TestErrorCasesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase, allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>>, tests = {
            rt::temp!(t, [EncodeDecodeString8TestErrorCasesTestTestBodyTestCase; 3]);
            let a_2 = t.p().cast::<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>();
            let mut t_2: [u8; 1] = [(3 << 5) | 29];
            *a_2.m() = EncodeDecodeString8TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_2.p().raw())), msg: string::with_value(c"additional info = 29 isn't recognized".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_3: [u8; 9] = [(3 << 5) | 9, 1, 2, 3, 4, 5, 6, 7, 8];
            *a_2.add(1).m() = EncodeDecodeString8TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_3.p().raw())), msg: string::with_value(c"length (9) points just past the end of the test case".p(), rt::zeroed!(allocator<i8>)) };
            let mut t_4: [u8; 12] = [(3 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0, b'a', b'b', b'c'];
            *a_2.add(2).m() = EncodeDecodeString8TestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(t_4.p().raw())), msg: string::with_value(c"large length pointing past the end of the test case".p(), rt::zeroed!(allocator<i8>)) };
            vector::from_initializer_list_initializer_list(initializer_list::<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>::of(t.live().raw()))
        });
        for test in rt::each(tests.begin_mut().__i, tests.end_mut().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    471,
                    test.msg.p()
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(test.data.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::ERROR_VALUE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::ERROR_VALUE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                473
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_STRING8, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"tokenizer.Status()".p(), Ptr::to(&mut tokenizer.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        474,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_string8_test_error_cases_test_test_info() {
    *ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeString8Test".p(), rt::zeroed!(allocator<i8>))).0), c"ErrorCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 458), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeString8TestErrorCasesTest>(TestFactoryImpl::<EncodeDecodeString8TestErrorCasesTest>::new_encode_decode_string8_test_error_cases_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    pub data: vector<u8, allocator<u8>>,
    pub msg: string,
}

impl EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { data: vector::new_copy(other.data.p()), msg: string::new_copy(other.msg.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.msg.destroy();
        self.data.destroy();
    }
}

impl rt::Destroy for EncodeDecodeString8TestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeString8TestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase::destroy(&*this)
    }
}

impl EncodeDecodeString8TestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeString8TestErrorCasesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest),
    pub delete: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest),
    pub setup: unsafe fn(*mut EncodeDecodeString8TestErrorCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_STRING8_TEST_ERROR_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeString8TestErrorCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeString8TestErrorCasesTestVtable {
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

rt::forward!(EncodeDecodeString8TestErrorCasesTestTestBodyTestCase as NewWithZone<Ptr<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>, false, (), (), (), false>: new(other: Ptr<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>) -> Self = Self::new_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    pub base: Test,
}

rt::derives!(EncodeFromLatin1TestConvertsToUTF8IfNeededTest, base: Test);

impl EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            VectorStringPairString,
            examples = {
                rt::temp!(t, [pair<string, string>; 3]);
                let a = t.p().cast::<pair<string, string>>();
                *a.m() = pair::with_u1_i8_i8_2::<14, 14>(
                    Ptr::new(rt::literal(b"Hello, world.\0")),
                    Ptr::new(rt::literal(b"Hello, world.\0")),
                );
                *a.add(1).m() = pair::with_u1_i8_i8_2::<12, 13>(
                    Ptr::new(rt::literal(b"Above: \xdcber\0")),
                    c"Above: Über".p().cast(),
                );
                *a.add(2).m() = pair::with_u1_i8_i8_2::<45, 48>(
                    Ptr::new(rt::literal(b"\xa5 500 are about \xa3 3.50; a y with umlaut is \xff\0")),
                    c"¥ 500 are about £ 3.50; a y with umlaut is ÿ".p().cast(),
                );
                VectorStringPairString::from_initializer_list_initializer_list(
                    initializer_list::<pair<string, string>>::of(t.live().raw()),
                )
            }
        );
        for example in rt::each(examples.begin_mut().__i, examples.end_mut().__i) {
            let latin1 = example.first.p();
            let expected_utf8 = example.second.p();
            rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
            encode_from_latin1(span_from_string(latin1), encoded.p());
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::STRING8),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::STRING8",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                493
            );
            rt::scoped!(vector<u8, allocator<u8>>, decoded = vector::with_first_first_wrap_iter(tokenizer.get_string8().begin(), tokenizer.get_string8().end()));
            rt::scoped!(
                string,
                decoded_str = string::with_first(decoded.begin_mut(), decoded.end_mut(), rt::zeroed!(allocator<i8>))
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::scoped!(string, t = string::new_copy(expected_utf8));
                rt::object!(EqMatcher<string>, t_2 = eq(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<EqMatcher<string>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<EqMatcher<string>>(t_2)
                );
                t_3.call_string::<false>(gtest_ar.p(), c"decoded_str".p(), decoded_str.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        497,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_from_latin1_test_converts_to_utf8_if_needed_test_test_info() {
    *ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeFromLatin1Test".p(), rt::zeroed!(allocator<i8>))).0), c"ConvertsToUTF8IfNeeded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 478)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 478), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 478), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeFromLatin1TestConvertsToUTF8IfNeededTest>(TestFactoryImpl::<EncodeFromLatin1TestConvertsToUTF8IfNeededTest>::new_encode_from_latin1_test_converts_to_utf8_if_needed_test())).0).release().cast())
    };
}

impl EncodeFromLatin1TestConvertsToUTF8IfNeededTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromLatin1TestConvertsToUTF8IfNeededTestVtable {
    pub destroy: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest),
    pub delete: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest),
    pub set_up: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest),
    pub tear_down: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest),
    pub test_body: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest),
    pub setup: unsafe fn(*mut EncodeFromLatin1TestConvertsToUTF8IfNeededTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_FROM_LATIN1_TEST_CONVERTS_TO_UTF8_IF_NEEDED_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeFromLatin1TestConvertsToUTF8IfNeededTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeFromLatin1TestConvertsToUTF8IfNeededTestVtable {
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
pub struct EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    pub base: Test,
}

rt::derives!(EncodeFromUTF16TestConvertsToUTF8IfEasyTest, base: Test);

impl EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u16, allocator<u16>>, ascii = vector::from_initializer_list(initializer_list::of(&[b'e' as u16, b'a' as u16, b's' as u16, b'y' as u16])));
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_from_utf16(span::from_value_vector_ref(ascii.p()), encoded.p());
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING8",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            507
        );
        rt::scoped!(vector<u8, allocator<u8>>, decoded = vector::with_first_first_wrap_iter(tokenizer.get_string8().begin(), tokenizer.get_string8().end()));
        rt::scoped!(
            string,
            decoded_str = string::with_first(decoded.begin_mut(), decoded.end_mut(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(gtest_matchers::eq::<Ptr<i8>>(c"easy".p())).call_string::<false>(c"decoded_str".p(), decoded_str.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    511,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_from_utf16_test_converts_to_utf8_if_easy_test_test_info() {
    *ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeFromUTF16Test".p(), rt::zeroed!(allocator<i8>))).0), c"ConvertsToUTF8IfEasy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 501), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeFromUTF16TestConvertsToUTF8IfEasyTest>(TestFactoryImpl::<EncodeFromUTF16TestConvertsToUTF8IfEasyTest>::new_encode_from_utf16_test_converts_to_utf8_if_easy_test())).0).release().cast())
    };
}

impl EncodeFromUTF16TestConvertsToUTF8IfEasyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16TestConvertsToUTF8IfEasyTestVtable {
    pub destroy: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest),
    pub delete: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest),
    pub set_up: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest),
    pub tear_down: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest),
    pub test_body: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest),
    pub setup: unsafe fn(*mut EncodeFromUTF16TestConvertsToUTF8IfEasyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_FROM_UTF16_TEST_CONVERTS_TO_UTF8_IF_EASY_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeFromUTF16TestConvertsToUTF8IfEasyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeFromUTF16TestConvertsToUTF8IfEasyTestVtable {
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
pub struct EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    pub base: Test,
}

rt::derives!(EncodeFromUTF16TestEncodesAsString16IfNeededTest, base: Test);

impl EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    pub unsafe fn test_body(&self) {
        // Since this message contains non-ASCII characters, the routine is
        // forced to encode as UTF16. We see this below by checking that the
        // token tag is STRING16.
        rt::scoped!(vector<u16, allocator<u16>>, msg = vector::from_initializer_list(initializer_list::of(&[b'H' as u16, b'e' as u16, b'l' as u16, b'l' as u16, b'o' as u16, b',' as u16, b' ' as u16, 0xd83c, 0xdf0e, b'.' as u16])));
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_from_utf16(span::from_value_vector_ref(msg.p()), encoded.p());
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::STRING16),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING16",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            524
        );
        rt::object!(vector<u16, allocator<u16>>, decoded = string16_wire_rep_to_host(tokenizer.get_string16_wire_rep()));
        rt::object!(string, utf8_decoded = utf16_to_utf8(span_from_vector(decoded)));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"Hello, 🌎.\"".p(), c"utf8_decoded".p(), c"Hello, 🌎.".p().cast(), utf8_decoded));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    528,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_from_utf16_test_encodes_as_string16_if_needed_test_test_info() {
    *ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeFromUTF16Test".p(), rt::zeroed!(allocator<i8>))).0), c"EncodesAsString16IfNeeded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 514)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 514), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 514), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeFromUTF16TestEncodesAsString16IfNeededTest>(TestFactoryImpl::<EncodeFromUTF16TestEncodesAsString16IfNeededTest>::new_encode_from_utf16_test_encodes_as_string16_if_needed_test())).0).release().cast())
    };
}

impl EncodeFromUTF16TestEncodesAsString16IfNeededTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeFromUTF16TestEncodesAsString16IfNeededTestVtable {
    pub destroy: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest),
    pub delete: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest),
    pub set_up: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest),
    pub tear_down: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest),
    pub test_body: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest),
    pub setup: unsafe fn(*mut EncodeFromUTF16TestEncodesAsString16IfNeededTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_FROM_UTF16_TEST_ENCODES_AS_STRING16_IF_NEEDED_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeFromUTF16TestEncodesAsString16IfNeededTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeFromUTF16TestEncodesAsString16IfNeededTestVtable {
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

///
/// encode_binary / CBORTokenTag::BINARY
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeBinaryTestRoundtripsHelloWorldTest, base: Test);

impl EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, binary = vector::from_initializer_list(initializer_list::<u8>::of(&[b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.'])));
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_binary(span::from_value_vector_ref(binary.p()), encoded.p());
        // So, on the wire we see that the binary blob travels unmodified.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 15> {
                    __elems: [
                        /* tag 22 indicating base64 interpretation in JSON */ (6 << 5) | 22,
                        /* BYTE_STRING (type 2) of length 13 */ (2 << 5) | 13,
                        b'H',
                        b'e',
                        b'l',
                        b'l',
                        b'o',
                        b',',
                        b' ',
                        b'w',
                        b'o',
                        b'r',
                        b'l',
                        b'd',
                        b'.',
                    ],
                };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 15>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        545,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(vector<u8, allocator<u8>>, decoded = vector::<u8, allocator<u8>>::new());
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::BINARY),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::BINARY",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            548
        );
        expect_that_3!(
            Ptr::to(&mut tokenizer.status()),
            c"tokenizer.Status()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            549
        );
        decoded.assign_move(Ptr::to(
            &mut rt::scoped(vector::with_first_first_wrap_iter(
                tokenizer.get_binary().begin(),
                tokenizer.get_binary().end(),
            ))
            .0,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u8>, t = elements_are_array_vector::<u8>(binary.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t)
                );
                t_2.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"decoded".p(), decoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        552,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            554
        );
    }
}

pub static ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_binary_test_roundtrips_hello_world_test_test_info() {
    *ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeBinaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsHelloWorld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 534)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 534), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 534), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeBinaryTestRoundtripsHelloWorldTest>(TestFactoryImpl::<EncodeDecodeBinaryTestRoundtripsHelloWorldTest>::new_encode_decode_binary_test_roundtrips_hello_world_test())).0).release().cast())
    };
}

impl EncodeDecodeBinaryTestRoundtripsHelloWorldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE));
        //
        // encode_binary / CBORTokenTag::BINARY
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestRoundtripsHelloWorldTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest),
    pub delete: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest),
    pub set_up: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest),
    pub test_body: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest),
    pub setup: unsafe fn(*mut EncodeDecodeBinaryTestRoundtripsHelloWorldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_BINARY_TEST_ROUNDTRIPS_HELLO_WORLD_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeBinaryTestRoundtripsHelloWorldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeBinaryTestRoundtripsHelloWorldTestVtable {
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
pub struct EncodeDecodeBinaryTestErrorCasesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeBinaryTestErrorCasesTest, base: Test);

impl EncodeDecodeBinaryTestErrorCasesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase, allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>>, tests = vector::from_initializer_list_initializer_list(initializer_list::<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>::of(&rt::scoped([EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase { data: vector::from_initializer_list(initializer_list::<u8>::of(&[/* tag 22 indicating base64 interpretation in JSON */ (6 << 5) | 22, /* BYTE_STRING (type 2), followed by 8 bytes length */ (2 << 5) | 27, 0x80, 0, 0, 0, 0, 0, 0, 0])), msg: string::with_value(c"large length pointing past the end of the test case".p(), rt::zeroed!(allocator<i8>)) }]).0)));
        for test in rt::each(tests.begin_mut().__i, tests.end_mut().__i) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_string(
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    568,
                    test.msg.p()
                )
            );
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(test.data.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::ERROR_VALUE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::ERROR_VALUE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                570
            );
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_BINARY, 0));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Status>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
                );
                t_2.call(gtest_ar.p(), c"tokenizer.Status()".p(), Ptr::to(&mut tokenizer.status()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        571,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_binary_test_error_cases_test_test_info() {
    *ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeBinaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"ErrorCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 557)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 557), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 557), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeBinaryTestErrorCasesTest>(TestFactoryImpl::<EncodeDecodeBinaryTestErrorCasesTest>::new_encode_decode_binary_test_error_cases_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    pub data: vector<u8, allocator<u8>>,
    pub msg: string,
}

impl EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { data: vector::new_copy(other.data.p()), msg: string::new_copy(other.msg.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.msg.destroy();
        self.data.destroy();
    }
}

impl rt::Destroy for EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase) {
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase::destroy(&*this)
    }
}

impl EncodeDecodeBinaryTestErrorCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeBinaryTestErrorCasesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest),
    pub delete: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest),
    pub setup: unsafe fn(*mut EncodeDecodeBinaryTestErrorCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_BINARY_TEST_ERROR_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeBinaryTestErrorCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeBinaryTestErrorCasesTestVtable {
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

rt::forward!(EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase as NewWithZone<Ptr<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>, false, (), (), (), false>: new(other: Ptr<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>) -> Self = Self::new_copy);

///
/// encode_double / CBORTokenTag::DOUBLE
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest, base: Test);

impl EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    pub unsafe fn test_body(&self) {
        // https://en.wikipedia.org/wiki/Double-precision_floating-point_format
        // provides the example of a hex representation 3FD5 5555 5555 5555, which
        // approximates 1/3.

        let original_value: f64 = 1.0 / 3.0;
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        encode_double(original_value, encoded.p());
        // first three bits: major type = 7; remaining five bits: additional info =
        // value 27. This is followed by 8 bytes of payload (which match Wikipedia).
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = array::<u8, 9> { __elems: [(7 << 5) | 27, 0x3f, 0xd5, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55] };
                rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 9>(t.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
                );
                t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        591,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Reverse direction: decode and compare with original value.
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
        expect_eq!(
            Ptr::to(&mut CBORTokenTag::DOUBLE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DOUBLE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            595
        );
        expect_that_2!(
            Ptr::to(&mut tokenizer.get_double()),
            double_eq(original_value),
            f64,
            c"tokenizer.GetDouble()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            596
        );
        tokenizer.next();
        expect_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            598
        );
    }
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_double_test_roundtrips_wikipedia_example_test_test_info() {
    *ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeDoubleTest".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsWikipediaExample".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 578)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 578), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 578), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeDoubleTestRoundtripsWikipediaExampleTest>(TestFactoryImpl::<EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest>::new_encode_decode_double_test_roundtrips_wikipedia_example_test())).0).release().cast())
    };
}

impl EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_VTABLE));
        //
        // encode_double / CBORTokenTag::DOUBLE
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTestRoundtripsWikipediaExampleTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest),
    pub delete: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest),
    pub set_up: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest),
    pub test_body: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest),
    pub setup:
        unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsWikipediaExampleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_WIKIPEDIA_EXAMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeDoubleTestRoundtripsWikipediaExampleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeDoubleTestRoundtripsWikipediaExampleTestVtable {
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
pub struct EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest, base: Test);

impl EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<f64, allocator<f64>>, examples = vector::from_initializer_list(initializer_list::<f64>::of(&[0.0, 1.0, -1.0, 3.1415, f64::MIN_POSITIVE, f64::MAX, f64::INFINITY, f64::NAN])));
        for example in rt::values(examples.begin_mut().__i, examples.end_mut().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::scoped!(string, t = string::with_value(c"example ".p(), rt::zeroed!(allocator<i8>)));
                rt::temp!(t_2, string);
                rt::object!(
                    string,
                    t_3 = add_string_string(t.p(), {
                        to_string_f64(t_2.p().raw(), example);
                        t_2.live()
                    })
                );
                gtest_trace.construct_string(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 611, t_3);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
            encode_double(example, encoded.p());
            rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(encoded.p())));
            expect_eq!(
                Ptr::to(&mut CBORTokenTag::DOUBLE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::DOUBLE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                615
            );
            if isnan_f64(example) {
                expect_true_2!(
                    isnan_f64(tokenizer.get_double()),
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                    c"std::isnan(tokenizer.GetDouble())",
                    617
                );
            } else {
                expect_that_5!(
                    Ptr::to(&mut tokenizer.get_double()),
                    double_eq(example),
                    f64,
                    c"tokenizer.GetDouble()",
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                    619
                );
            }
            tokenizer.next();
            expect_eq_2!(
                Ptr::to(&mut CBORTokenTag::DONE),
                Ptr::to(&mut tokenizer.token_tag()),
                CBORTokenTag,
                CBORTokenTag,
                c"CBORTokenTag::DONE",
                c"tokenizer.TokenTag()",
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
                621
            );
        }
    }
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_encode_decode_double_test_roundtrips_additional_examples_test_test_info() {
    *ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeDoubleTest".p(), rt::zeroed!(allocator<i8>))).0), c"RoundtripsAdditionalExamples".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 601)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 601), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 601), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest>(TestFactoryImpl::<EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest>::new_encode_decode_double_test_roundtrips_additional_examples_test())).0).release().cast())
    };
}

impl EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest),
    pub delete: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest),
    pub set_up: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest),
    pub test_body: unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest),
    pub setup:
        unsafe fn(*mut EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_DOUBLE_TEST_ROUNDTRIPS_ADDITIONAL_EXAMPLES_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeDoubleTestRoundtripsAdditionalExamplesTestVtable {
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
pub struct EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    pub base: Test,
}

rt::derives!(EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest, base: Test);

impl EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    pub unsafe fn test_body(&self) {
        // This encodes and decodes the following message, which has some nesting
        // and therefore envelopes.
        //  { "inner": { "foo" : "bar" } }
        // The decoding is done with the Tokenizer,
        // and we test both ::get_envelope_contents and get_envelope here.
        rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(message.p());
        let pos_after_header = message.size();
        message.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"inner".p()), message.p());
        let pos_inside_inner = message.size();
        let inner_envelope = EnvelopeEncoder::new();
        inner_envelope.encode_start(message.p());
        let pos_inside_inner_contents = message.size();
        message.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".p()), message.p());
        encode_string8(span_from(c"bar".p()), message.p());
        message.push_back_move(encode_stop());
        let pos_after_inner = message.size();
        inner_envelope.encode_stop(message.p());
        message.push_back_move(encode_stop());
        envelope.encode_stop(message.p());
        rt::object!(tokenizer = CBORTokenizer::construct(span_from_vector(message.p())));
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::ENVELOPE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::ENVELOPE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            651
        );
        expect_eq!(
            Ptr::to(&mut message.size()),
            Ptr::to(&mut tokenizer.get_envelope().size()),
            usize,
            usize,
            c"message.size()",
            c"tokenizer.GetEnvelope().size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            652
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_str(c"message.data()".p(), c"tokenizer.GetEnvelope().data()".p(), Ptr::to(&mut message.data_mut()), Ptr::to(&mut tokenizer.get_envelope().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        653,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_str(c"message.data() + pos_after_header".p(), c"tokenizer.GetEnvelopeContents().data()".p(), Ptr::to(&mut message.data_mut().add(pos_after_header)), Ptr::to(&mut tokenizer.get_envelope_contents().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        655,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut message.size().wrapping_sub(pos_after_header)),
            Ptr::to(&mut tokenizer.get_envelope_contents().size()),
            usize,
            usize,
            c"message.size() - pos_after_header",
            c"tokenizer.GetEnvelopeContents().size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            657
        );
        tokenizer.enter_envelope();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::MAP_START),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::MAP_START",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            659
        );
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING8",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            661
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 6], string, ()>(c"\"inner\"".p(), c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".p(), Ptr::new(rt::literal(b"inner\0")), Ptr::to(&mut rt::scoped(string::with_first(tokenizer.get_string8().begin(), tokenizer.get_string8().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        663,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::ENVELOPE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::ENVELOPE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            665
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_str(c"message.data() + pos_inside_inner".p(), c"tokenizer.GetEnvelope().data()".p(), Ptr::to(&mut message.data_mut().add(pos_inside_inner)), Ptr::to(&mut tokenizer.get_envelope().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        666,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut pos_after_inner.wrapping_sub(pos_inside_inner)),
            Ptr::to(&mut tokenizer.get_envelope().size()),
            usize,
            usize,
            c"pos_after_inner - pos_inside_inner",
            c"tokenizer.GetEnvelope().size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            667
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_str(c"message.data() + pos_inside_inner_contents".p(), c"tokenizer.GetEnvelopeContents().data()".p(), Ptr::to(&mut message.data_mut().add(pos_inside_inner_contents)), Ptr::to(&mut tokenizer.get_envelope_contents().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        669,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut pos_after_inner.wrapping_sub(pos_inside_inner_contents)),
            Ptr::to(&mut tokenizer.get_envelope_contents().size()),
            usize,
            usize,
            c"pos_after_inner - pos_inside_inner_contents",
            c"tokenizer.GetEnvelopeContents().size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            671
        );
        tokenizer.enter_envelope();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::MAP_START),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::MAP_START",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            673
        );
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING8",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            675
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 4], string, ()>(c"\"foo\"".p(), c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".p(), Ptr::new(rt::literal(b"foo\0")), Ptr::to(&mut rt::scoped(string::with_first(tokenizer.get_string8().begin(), tokenizer.get_string8().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        677,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STRING8",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            679
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 4], string, ()>(c"\"bar\"".p(), c"std::string(tokenizer.GetString8().begin(), tokenizer.GetString8().end())".p(), Ptr::new(rt::literal(b"bar\0")), Ptr::to(&mut rt::scoped(string::with_first(tokenizer.get_string8().begin(), tokenizer.get_string8().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        681,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STOP),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STOP",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            683
        );
        tokenizer.next();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STOP),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::STOP",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            685
        );
        tokenizer.next();
        assert_eq_2!(
            Ptr::to(&mut CBORTokenTag::DONE),
            Ptr::to(&mut tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"CBORTokenTag::DONE",
            c"tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            687
        );
    }
}

pub static ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_encode_decode_envelopes_test_message_with_nesting_and_envelope_contents_access_test_test_info() {
    *ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EncodeDecodeEnvelopesTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageWithNestingAndEnvelopeContentsAccess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 625)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 625), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 625), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest>(TestFactoryImpl::<EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest>::new_encode_decode_envelopes_test_message_with_nesting_and_envelope_contents_access_test())).0).release().cast())
    };
}

impl EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTestVtable {
    pub destroy: unsafe fn(*mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest),
    pub delete: unsafe fn(*mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest),
    pub set_up: unsafe fn(*mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest),
    pub tear_down: unsafe fn(*mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest),
    pub test_body: unsafe fn(*mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest),
    pub setup: unsafe fn(
        *mut EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENCODE_DECODE_ENVELOPES_TEST_MESSAGE_WITH_NESTING_AND_ENVELOPE_CONTENTS_ACCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EncodeDecodeEnvelopesTestMessageWithNestingAndEnvelopeContentsAccessTestVtable {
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
// cbor::new_cbor_encoder - for encoding from a streaming parser
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTestSevenBitStringsTest {
    pub base: Test,
}

rt::derives!(JSONToCBOREncoderTestSevenBitStringsTest, base: Test);

impl JSONToCBOREncoderTestSevenBitStringsTest {
    pub unsafe fn test_body(&self) {
        // When a string can be represented as 7 bit ASCII, the encoder will use the
        // STRING (major Type 3) type, so the actual characters end up as bytes on the
        // wire.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(encoded.p(), status.p()));
        rt::scoped!(vector<u16, allocator<u16>>, utf16 = vector::from_initializer_list(initializer_list::of(&[b'f' as u16, b'o' as u16, b'o' as u16])));
        encoder.handle_string16(span::from_value_vector_ref(utf16.p()));
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 703);
        // Here we assert that indeed, seven bit strings are represented as
        // bytes on the wire, "foo" is just "foo".
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let mut t = array::<u8, 4> { __elems: [(3 << 5) | 3, b'f', b'o', b'o'] };
            rt::object!(ElementsAreArrayMatcher<u8>, t_2 = elements_are_array::<u8, 4>(t.p()));
            rt::object!(
                PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                t_3 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t_2)
            );
            t_3.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            // major type 3
            // length
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    708,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_to_cbor_encoder_test_seven_bit_strings_test_test_info() {
    *JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSONToCBOREncoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"SevenBitStrings".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 694)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 694), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 694), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSONToCBOREncoderTestSevenBitStringsTest>(TestFactoryImpl::<JSONToCBOREncoderTestSevenBitStringsTest>::new_json_to_cbor_encoder_test_seven_bit_strings_test())).0).release().cast())
    };
}

impl JSONToCBOREncoderTestSevenBitStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_VTABLE));
        // =============================================================================
        // cbor::new_cbor_encoder - for encoding from a streaming parser
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTestSevenBitStringsTestVtable {
    pub destroy: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest),
    pub delete: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest),
    pub set_up: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest),
    pub tear_down: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest),
    pub test_body: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest),
    pub setup: unsafe fn(*mut JSONToCBOREncoderTestSevenBitStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_TO_CBOR_ENCODER_TEST_SEVEN_BIT_STRINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSONToCBOREncoderTestSevenBitStringsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONToCBOREncoderTestSevenBitStringsTestVtable {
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
pub struct JsonCborRoundtripEncodingDecodingTest {
    pub base: Test,
}

rt::derives!(JsonCborRoundtripEncodingDecodingTest, base: Test);

impl JsonCborRoundtripEncodingDecodingTest {
    pub unsafe fn test_body(&self) {
        // Hits all the cases except binary and error in ParserHandler, first
        // parsing a JSON message into CBOR, then parsing it back from CBOR into JSON.
        rt::scoped!(string, json = string::with_value(c"{\"string\":\"Hello, \\ud83c\\udf0e.\",\"double\":3.1415,\"int\":1,\"negative int\":-1,\"bool\":true,\"null\":null,\"array\":[1,2,3]}".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(encoded.p(), status.p()));
        let ascii_in = span_from_string(json.p());
        parse_json(ascii_in, encoder.get());
        rt::scoped!(vector<u8, allocator<u8>>, expected = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, /* envelope */ 0x18, /* byte string with 32 bit length */ 0x5a, 0, 0, 0, /* length is 95 bytes */ 95])));
        expected.push_back_move(0xbf); // indef length map start
        encode_string8(span_from(c"string".p()), expected.p());
        // This is followed by the encoded string for "Hello, 🌎."
        // So, it's the same bytes that we tested above in
        // EncodeDecodeString16Test.RoundtripsHelloWorld.
        // additional info=
        expected.push_back_move(/* major type= */ (2 << 5) | 20);
        let range = array::<u8, 20> {
            __elems: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            expected.push_back_copy(ch);
        }
        encode_string8(span_from(c"double".p()), expected.p());
        encode_double(3.1415, expected.p());
        encode_string8(span_from(c"int".p()), expected.p());
        encode_int32(1, expected.p());
        encode_string8(span_from(c"negative int".p()), expected.p());
        encode_int32(-1, expected.p());
        encode_string8(span_from(c"bool".p()), expected.p());
        expected.push_back_move((7 << 5) | 21); // RFC 7049 Section 2.3, Table 2: true
        encode_string8(span_from(c"null".p()), expected.p());
        expected.push_back_move((7 << 5) | 22); // RFC 7049 Section 2.3, Table 2: null
        encode_string8(span_from(c"array".p()), expected.p());
        expected.push_back_move(0xd8); // envelope (tag first byte)
        expected.push_back_move(0x18); // envelope (tag second byte)
        expected.push_back_move(0x5a); // byte string with 32 bit length
        // the length is 5 bytes (that's up to end indef length array below).
        let range_2 = array::<u8, 4> { __elems: [0, 0, 0, 5] };
        for ch in rt::values(range_2.begin_mut().__i, range_2.end_mut().__i) {
            expected.push_back_copy(ch);
        }
        expected.push_back_move(0x9f); // RFC 7049 Section 2.2.1, indef length array start
        expected.push_back_move(1); // Three UNSIGNED values (easy since Major Type 0)
        expected.push_back_move(2);
        expected.push_back_move(3);
        expected.push_back_move(0xff); // End indef length array
        expected.push_back_move(0xff); // End indef length map
        expect_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", c"status.ok()", 767);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<u8>, t = elements_are_array_vector::<u8>(expected.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<u8>>(t)
                );
                t_2.call_2::<vector<u8, allocator<u8>>, (), (), 0>(gtest_ar.p(), c"encoded".p(), encoded.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        768,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // And now we roundtrip, decoding the message we just encoded.
        rt::scoped!(string, decoded = string::new());
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_encoder = new_json_encoder_string(decoded.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(encoded.p()), json_encoder.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 775);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"json".p(), c"decoded".p(), json.p(), decoded.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    776,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_cbor_roundtrip_encoding_decoding_test_test_info() {
    *JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonCborRoundtrip".p(), rt::zeroed!(allocator<i8>))).0), c"EncodingDecoding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 711)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 711), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 711), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonCborRoundtripEncodingDecodingTest>(TestFactoryImpl::<JsonCborRoundtripEncodingDecodingTest>::new_json_cbor_roundtrip_encoding_decoding_test())).0).release().cast())
    };
}

impl JsonCborRoundtripEncodingDecodingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtripEncodingDecodingTestVtable {
    pub destroy: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest),
    pub delete: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest),
    pub set_up: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest),
    pub tear_down: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest),
    pub test_body: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest),
    pub setup: unsafe fn(*mut JsonCborRoundtripEncodingDecodingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_CBOR_ROUNDTRIP_ENCODING_DECODING_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonCborRoundtripEncodingDecodingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JsonCborRoundtripEncodingDecodingTestVtable {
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
pub struct JsonCborRoundtripMoreRoundtripExamplesTest {
    pub base: Test,
}

rt::derives!(JsonCborRoundtripMoreRoundtripExamplesTest, base: Test);

impl JsonCborRoundtripMoreRoundtripExamplesTest {
    pub unsafe fn test_body(&self) {
        // Tests that after closing a nested objects, additional key/value pairs
        // are considered.
        rt::scoped!(vector<string, allocator<string>>, examples = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(&rt::scoped([string::with_value(c"{\"foo\":{\"bar\":1},\"baz\":2}".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"{\"foo\":[1,2,3],\"baz\":2}".p(), rt::zeroed!(allocator<i8>))]).0)));
        for json in rt::each(examples.begin_mut().__i, examples.end_mut().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::scoped!(string, t = string::with_value(c"example: ".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = add_string_string_copy(t.p(), json));
                gtest_trace.construct_string(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 785, t_2);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(encoded.p(), status.p()));
            let ascii_in = span_from_string(json);
            parse_json(ascii_in, encoder.get());
            rt::scoped!(string, decoded = string::new());
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(decoded.p(), status.p()));
            parse_cbor(span::from_value_vector_ref(encoded.p()), json_writer.get());
            expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 795);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_string(c"json".p(), c"decoded".p(), json, decoded.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        796,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_json_cbor_roundtrip_more_roundtrip_examples_test_test_info() {
    *JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JsonCborRoundtrip".p(), rt::zeroed!(allocator<i8>))).0), c"MoreRoundtripExamples".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 779)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 779), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 779), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJsonCborRoundtripMoreRoundtripExamplesTest>(TestFactoryImpl::<JsonCborRoundtripMoreRoundtripExamplesTest>::new_json_cbor_roundtrip_more_roundtrip_examples_test())).0).release().cast())
    };
}

impl JsonCborRoundtripMoreRoundtripExamplesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonCborRoundtripMoreRoundtripExamplesTestVtable {
    pub destroy: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest),
    pub delete: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest),
    pub set_up: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest),
    pub tear_down: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest),
    pub test_body: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest),
    pub setup: unsafe fn(*mut JsonCborRoundtripMoreRoundtripExamplesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_CBOR_ROUNDTRIP_MORE_ROUNDTRIP_EXAMPLES_TEST_VTABLE: rt::Const<(
    rt::VTable<JsonCborRoundtripMoreRoundtripExamplesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JsonCborRoundtripMoreRoundtripExamplesTestVtable {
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
pub struct JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    pub base: Test,
}

rt::derives!(JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest, base: Test);

impl JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    pub unsafe fn test_body(&self) {
        // The ParserHandler::handle_binary is a special case: The JSON parser
        // will never call this method, because JSON does not natively support the
        // binary type. So, we can't fully roundtrip. However, the other direction
        // works: binary will be rendered in JSON, as a base64 string. So, we make
        // calls to the encoder directly here, to construct a message, and one of
        // these calls is ::handle_binary, to which we pass a "binary" string
        // containing "Hello, world.".
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(encoded.p(), status.p()));
        encoder.handle_map_begin();
        // Emit a key.
        rt::scoped!(vector<u16, allocator<u16>>, key = vector::from_initializer_list(initializer_list::of(&[b'f' as u16, b'o' as u16, b'o' as u16])));
        encoder.handle_string16(span_from_vector(key.p()));
        // Emit the binary payload, an arbitrary array of bytes that happens to
        // be the ascii message "Hello, world.".
        encoder.handle_binary(span_from_vector(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                b'H', b'e', b'l', b'l', b'o', b',', b' ', b'w', b'o', b'r', b'l', b'd', b'.',
            ])))
            .0,
        )));
        encoder.handle_map_end();
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 820);
        // Now drive the json writer via the CBOR decoder.
        rt::scoped!(string, decoded = string::new());
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(decoded.p(), status.p()));
        parse_cbor(span_from_vector(encoded.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 827);
        // "Hello, world." in base64 is "SGVsbG8sIHdvcmxkLg==".
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 31], string, ()>(c"\"{\\\"foo\\\":\\\"SGVsbG8sIHdvcmxkLg==\\\"}\"".p(), c"decoded".p(), Ptr::new(rt::literal(b"{\"foo\":\"SGVsbG8sIHdvcmxkLg==\"}\0")), decoded.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    829,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_json_to_cbor_encoder_test_hello_world_binary_with_trip_to_json_test_test_info() {
    *JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSONToCBOREncoderTest".p(), rt::zeroed!(allocator<i8>))).0), c"HelloWorldBinary_WithTripToJson".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 800)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 800), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 800), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest>(TestFactoryImpl::<JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest>::new_json_to_cbor_encoder_test_hello_world_binary_with_trip_to_json_test())).0).release().cast())
    };
}

impl JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTestVtable {
    pub destroy: unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest),
    pub delete: unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest),
    pub set_up: unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest),
    pub tear_down: unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest),
    pub test_body: unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest),
    pub setup:
        unsafe fn(*mut JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JSON_TO_CBOR_ENCODER_TEST_HELLO_WORLD_BINARY_WITH_TRIP_TO_JSON_TEST_VTABLE: rt::Const<(
    rt::VTable<JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONToCBOREncoderTestHelloWorldBinaryWithTripToJsonTestVtable {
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
// cbor::parse_cbor - for receiving streaming parser events for CBOR messages
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestParseEmptyCBORMessageTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestParseEmptyCBORMessageTest, base: Test);

impl ParseCBORTestParseEmptyCBORMessageTest {
    pub unsafe fn test_body(&self) {
        // An envelope starting with 0xd8, 0x5a, with the byte length
        // of 2, containing a map that's empty (0xbf for map
        // start, and 0xff for map end).
        rt::scoped!(vector<u8, allocator<u8>>, in_ = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 2, 0xbf, 0xff])));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(in_.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 846);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 3], string, ()>(c"\"{}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    847,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_parse_empty_cbor_message_test_test_info() {
    *PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParseEmptyCBORMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 836)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 836), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 836), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestParseEmptyCBORMessageTest>(TestFactoryImpl::<ParseCBORTestParseEmptyCBORMessageTest>::new_parse_cbor_test_parse_empty_cbor_message_test())).0).release().cast())
    };
}

impl ParseCBORTestParseEmptyCBORMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_VTABLE));
        // =============================================================================
        // cbor::parse_cbor - for receiving streaming parser events for CBOR messages
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestParseEmptyCBORMessageTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest),
    pub delete: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest),
    pub set_up: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest),
    pub test_body: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest),
    pub setup: unsafe fn(*mut ParseCBORTestParseEmptyCBORMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_PARSE_EMPTY_CBOR_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestParseEmptyCBORMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestParseEmptyCBORMessageTestVtable {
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
pub struct ParseCBORTestParseCBORHelloWorldTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestParseCBORHelloWorldTest, base: Test);

impl ParseCBORTestParseCBORHelloWorldTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 27;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, payload_len])));
        bytes.push_back_move(0xbf); // start indef length map.
        encode_string8(span_from(c"msg".p()), bytes.p()); // key: msg
        // Now write the value, the familiar "Hello, 🌎." where the globe is expressed
        // as two utf16 chars.
        // additional info=
        bytes.push_back_move(/* major type= */ (2 << 5) | 20);
        let range = array::<u8, 20> {
            __elems: [b'H', 0, b'e', 0, b'l', 0, b'l', 0, b'o', 0, b',', 0, b' ', 0, 0x3c, 0xd8, 0x0e, 0xdf, b'.', 0],
        };
        for ch in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            bytes.push_back_copy(ch);
        }
        bytes.push_back_move(0xff); // stop byte
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            863
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 870);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 31], string, ()>(c"\"{\\\"msg\\\":\\\"Hello, \\\\ud83c\\\\udf0e.\\\"}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"msg\":\"Hello, \\ud83c\\udf0e.\"}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    871,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_parse_cbor_hello_world_test_test_info() {
    *PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParseCBORHelloWorld".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 850)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 850), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 850), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestParseCBORHelloWorldTest>(TestFactoryImpl::<ParseCBORTestParseCBORHelloWorldTest>::new_parse_cbor_test_parse_cbor_hello_world_test())).0).release().cast())
    };
}

impl ParseCBORTestParseCBORHelloWorldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestParseCBORHelloWorldTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest),
    pub delete: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest),
    pub set_up: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest),
    pub test_body: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest),
    pub setup: unsafe fn(*mut ParseCBORTestParseCBORHelloWorldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_PARSE_CBOR_HELLO_WORLD_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestParseCBORHelloWorldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestParseCBORHelloWorldTestVtable {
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
pub struct ParseCBORTestUTF8IsSupportedInKeysTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestUTF8IsSupportedInKeysTest, base: Test);

impl ParseCBORTestUTF8IsSupportedInKeysTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 11;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, /* envelope */ 0x5a, 0, 0, 0, payload_len])));
        bytes.push_back_move(encode_indefinite_length_map_start());
        // Two UTF16 chars.
        encode_string8(span_from(c"🌎".p()), bytes.p());
        // Can be encoded as a single UTF16 char.
        encode_string8(span_from(c"☾".p()), bytes.p());
        bytes.push_back_move(encode_stop());
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            884
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 891);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 26], string, ()>(c"\"{\\\"\\\\ud83c\\\\udf0e\\\":\\\"\\\\u263e\\\"}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"\\ud83c\\udf0e\":\"\\u263e\"}\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    892,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_utf8_is_supported_in_keys_test_test_info() {
    *PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"UTF8IsSupportedInKeys".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 874)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 874), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 874), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestUTF8IsSupportedInKeysTest>(TestFactoryImpl::<ParseCBORTestUTF8IsSupportedInKeysTest>::new_parse_cbor_test_utf8_is_supported_in_keys_test())).0).release().cast())
    };
}

impl ParseCBORTestUTF8IsSupportedInKeysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUTF8IsSupportedInKeysTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest),
    pub delete: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest),
    pub set_up: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest),
    pub test_body: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest),
    pub setup: unsafe fn(*mut ParseCBORTestUTF8IsSupportedInKeysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_UTF8_IS_SUPPORTED_IN_KEYS_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestUTF8IsSupportedInKeysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestUTF8IsSupportedInKeysTestVtable {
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
pub struct ParseCBORTestNoInputErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestNoInputErrorTest, base: Test);

impl ParseCBORTestNoInputErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, in_ = vector::<u8, allocator<u8>>::new());
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(in_.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ENVELOPE, 0));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        902,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            903
        );
    }
}

pub static PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_no_input_error_test_test_info() {
    *PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoInputError".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    895,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                895,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                895,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestNoInputErrorTest>(
                    TestFactoryImpl::<ParseCBORTestNoInputErrorTest>::new_parse_cbor_test_no_input_error_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ParseCBORTestNoInputErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestNoInputErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestNoInputErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestNoInputErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestNoInputErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestNoInputErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestNoInputErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestNoInputErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_NO_INPUT_ERROR_TEST_VTABLE: rt::Const<(rt::VTable<ParseCBORTestNoInputErrorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParseCBORTestNoInputErrorTestVtable {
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
pub struct ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestUnexpectedEofExpectedValueErrorTest, base: Test);

impl ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 5;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        // A key; so value would be next.
        encode_string8(span_from(c"key".p()), bytes.p());
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            912
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_EXPECTED_VALUE, bytes.size()));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        919,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            920
        );
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_expected_value_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnexpectedEofExpectedValueError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 906)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 906), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 906), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestUnexpectedEofExpectedValueErrorTest>(TestFactoryImpl::<ParseCBORTestUnexpectedEofExpectedValueErrorTest>::new_parse_cbor_test_unexpected_eof_expected_value_error_test())).0).release().cast())
    };
}

impl ParseCBORTestUnexpectedEofExpectedValueErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofExpectedValueErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestUnexpectedEofExpectedValueErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_EXPECTED_VALUE_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestUnexpectedEofExpectedValueErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestUnexpectedEofExpectedValueErrorTestVtable {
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
pub struct ParseCBORTestUnexpectedEofInArrayErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestUnexpectedEofInArrayErrorTest, base: Test);

impl ParseCBORTestUnexpectedEofInArrayErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 8;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // The byte for starting a map.
        // A key; so value would be next.
        encode_string8(span_from(c"array".p()), bytes.p());
        bytes.push_back_move(0x9f); // byte for indefinite length array start.
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            930
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_ARRAY, bytes.size()));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        937,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            938
        );
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_in_array_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnexpectedEofInArrayError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 923)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 923), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 923), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestUnexpectedEofInArrayErrorTest>(TestFactoryImpl::<ParseCBORTestUnexpectedEofInArrayErrorTest>::new_parse_cbor_test_unexpected_eof_in_array_error_test())).0).release().cast())
    };
}

impl ParseCBORTestUnexpectedEofInArrayErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofInArrayErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestUnexpectedEofInArrayErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_ARRAY_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestUnexpectedEofInArrayErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestUnexpectedEofInArrayErrorTestVtable {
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
pub struct ParseCBORTestUnexpectedEofInMapErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestUnexpectedEofInMapErrorTest, base: Test);

impl ParseCBORTestUnexpectedEofInMapErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 1;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // The byte for starting a map.
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            945
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNEXPECTED_EOF_IN_MAP, 7));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        951,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            952
        );
    }
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unexpected_eof_in_map_error_test_test_info() {
    *PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnexpectedEofInMapError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 941)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 941), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 941), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestUnexpectedEofInMapErrorTest>(TestFactoryImpl::<ParseCBORTestUnexpectedEofInMapErrorTest>::new_parse_cbor_test_unexpected_eof_in_map_error_test())).0).release().cast())
    };
}

impl ParseCBORTestUnexpectedEofInMapErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnexpectedEofInMapErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestUnexpectedEofInMapErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_UNEXPECTED_EOF_IN_MAP_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestUnexpectedEofInMapErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestUnexpectedEofInMapErrorTestVtable {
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
pub struct ParseCBORTestEnvelopeEncodingLegacyTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestEnvelopeEncodingLegacyTest, base: Test);

impl ParseCBORTestEnvelopeEncodingLegacyTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 8;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, payload_len]))); // envelope
        bytes.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".p()), bytes.p());
        encode_int32(42, bytes.p());
        bytes.emplace_back_with_arg::<u8, _>(encode_stop());
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 967);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 11], ()>(c"out".p(), c"\"{\\\"foo\\\":42}\"".p(), out.p(), Ptr::new(rt::literal(b"{\"foo\":42}\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    968,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_encoding_legacy_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeEncodingLegacy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 955), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestEnvelopeEncodingLegacyTest>(TestFactoryImpl::<ParseCBORTestEnvelopeEncodingLegacyTest>::new_parse_cbor_test_envelope_encoding_legacy_test())).0).release().cast())
    };
}

impl ParseCBORTestEnvelopeEncodingLegacyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeEncodingLegacyTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest),
    pub delete: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest),
    pub set_up: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest),
    pub test_body: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest),
    pub setup: unsafe fn(*mut ParseCBORTestEnvelopeEncodingLegacyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_LEGACY_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestEnvelopeEncodingLegacyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestEnvelopeEncodingLegacyTestVtable {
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
pub struct ParseCBORTestEnvelopeEncodingBySpecTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestEnvelopeEncodingBySpecTest, base: Test);

impl ParseCBORTestEnvelopeEncodingBySpecTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 8;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x18, 0x5a, 0, 0, 0, payload_len]))); // envelope
        bytes.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"foo".p()), bytes.p());
        encode_int32(42, bytes.p());
        bytes.emplace_back_with_arg::<u8, _>(encode_stop());
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 984);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 11], ()>(c"out".p(), c"\"{\\\"foo\\\":42}\"".p(), out.p(), Ptr::new(rt::literal(b"{\"foo\":42}\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    985,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_encoding_by_spec_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeEncodingBySpec".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 971)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 971), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 971), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestEnvelopeEncodingBySpecTest>(TestFactoryImpl::<ParseCBORTestEnvelopeEncodingBySpecTest>::new_parse_cbor_test_envelope_encoding_by_spec_test())).0).release().cast())
    };
}

impl ParseCBORTestEnvelopeEncodingBySpecTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeEncodingBySpecTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest),
    pub delete: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest),
    pub set_up: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest),
    pub test_body: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest),
    pub setup: unsafe fn(*mut ParseCBORTestEnvelopeEncodingBySpecTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_ENVELOPE_ENCODING_BY_SPEC_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestEnvelopeEncodingBySpecTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestEnvelopeEncodingBySpecTestVtable {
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
pub struct ParseCBORTestNoEmptyEnvelopesAllowedTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestNoEmptyEnvelopesAllowedTest, base: Test);

impl ParseCBORTestNoEmptyEnvelopesAllowedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[0xd8, 0x5a, 0, 0, 0, 0]))); // envelope
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<Status>,
                    t = status_is(Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, bytes.size())
                );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        996,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            997
        );
    }
}

pub static PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_no_empty_envelopes_allowed_test_test_info() {
    *PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoEmptyEnvelopesAllowed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 988)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 988), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 988), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestNoEmptyEnvelopesAllowedTest>(TestFactoryImpl::<ParseCBORTestNoEmptyEnvelopesAllowedTest>::new_parse_cbor_test_no_empty_envelopes_allowed_test())).0).release().cast())
    };
}

impl ParseCBORTestNoEmptyEnvelopesAllowedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestNoEmptyEnvelopesAllowedTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest),
    pub delete: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest),
    pub set_up: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest),
    pub test_body: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest),
    pub setup: unsafe fn(*mut ParseCBORTestNoEmptyEnvelopesAllowedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_NO_EMPTY_ENVELOPES_ALLOWED_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestNoEmptyEnvelopesAllowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestNoEmptyEnvelopesAllowedTestVtable {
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
pub struct ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest, base: Test);

impl ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    pub unsafe fn test_body(&self) {
        // The top level is a map with key "foo", and the value
        // is an envelope that contains just a number (1). We don't
        // allow numbers to be contained in an envelope though, only
        // maps and arrays.
        let payload_len: u8 = 8;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, encode_indefinite_length_map_start()])));
        encode_string8(span_from(c"foo".p()), bytes.p());
        // payload_len
        {
            rt::local!(t, [i32; 6]);
            *t.cast::<i32>().m() = 0xd8;
            *t.cast::<i32>().add(1).m() = 0x5a;
            *t.cast::<i32>().add(2).m() = 0;
            *t.cast::<i32>().add(3).m() = 0;
            *t.cast::<i32>().add(4).m() = 0;
            *t.cast::<i32>().add(5).m() = 1;
            let range = initializer_list::<i32>::of(t.raw());
            for at_1 in rt::each(range.begin(), range.end()) {
                let byte = *at_1 as u8;
                bytes.emplace_back_with_arg::<Ptr<u8>, _>(byte);
            }
        }
        let error_pos = bytes.size();
        bytes.push_back_move(1); // Envelope contents / payload = number 1.
        bytes.emplace_back_with_arg::<u8, _>(encode_stop());
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_MAP_OR_ARRAY_EXPECTED_IN_ENVELOPE, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1026,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1027
        );
    }
}

pub static PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_only_maps_and_arrays_supported_inside_envelopes_test_test_info() {
    *PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"OnlyMapsAndArraysSupportedInsideEnvelopes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1000)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1000), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1000), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest>(TestFactoryImpl::<ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest>::new_parse_cbor_test_only_maps_and_arrays_supported_inside_envelopes_test())).0).release().cast())
    };
}

impl ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest),
    pub delete: unsafe fn(*mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest),
    pub set_up: unsafe fn(*mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest),
    pub test_body: unsafe fn(*mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest),
    pub setup: unsafe fn(
        *mut ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_ONLY_MAPS_AND_ARRAYS_SUPPORTED_INSIDE_ENVELOPES_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestOnlyMapsAndArraysSupportedInsideEnvelopesTestVtable {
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
pub struct ParseCBORTestInvalidMapKeyErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidMapKeyErrorTest, base: Test);

impl ParseCBORTestInvalidMapKeyErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 2;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, /* map start */ 0xbf, (7 << 5) | 22]))); // null (not a valid map key)
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1036
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_MAP_KEY, 7));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1042,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1043
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_map_key_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidMapKeyError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1030)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1030), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1030), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidMapKeyErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidMapKeyErrorTest>::new_parse_cbor_test_invalid_map_key_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidMapKeyErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidMapKeyErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidMapKeyErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_MAP_KEY_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidMapKeyErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidMapKeyErrorTestVtable {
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

pub unsafe fn make_nested_cbor(ret: Ptr<vector<u8, allocator<u8>>>, depth: i32) {
    *ret.m() = vector::new();
    let _bytes = rt::guard(ret);
    rt::scoped!(vector<EnvelopeEncoder, allocator<EnvelopeEncoder>>, envelopes = vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::new());
    for _ in 0..depth {
        envelopes.emplace_back();
        envelopes.back_mut().encode_start(ret);
        ret.push_back_move(0xbf); // indef length map start
        encode_string8(span_from(c"key".p()), ret);
    }
    encode_string8(span_from(c"innermost_value".p()), ret);
    for _ in 0..depth {
        ret.push_back_move(0xff); // stop byte, finishes map.
        envelopes.back_mut().encode_stop(ret);
        envelopes.pop_back();
    }
    core::mem::forget(_bytes);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestStackLimitExceededErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestStackLimitExceededErrorTest, base: Test);

impl ParseCBORTestStackLimitExceededErrorTest {
    pub unsafe fn test_body(&self) {
        {
            // Depth 3: no stack limit exceeded error and is easy to inspect.
            rt::object!(vector<u8, allocator<u8>>, bytes = make_nested_cbor(3));
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
            parse_cbor(span::from_value_vector_ref(bytes), json_writer.get());
            expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 1072);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 42], string, ()>(c"\"{\\\"key\\\":{\\\"key\\\":{\\\"key\\\":\\\"innermost_value\\\"}}}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"key\":{\"key\":{\"key\":\"innermost_value\"}}}\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1073,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            // Depth 300: no stack limit exceeded.
            rt::object!(vector<u8, allocator<u8>>, bytes = make_nested_cbor(300));
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
            parse_cbor(span::from_value_vector_ref(bytes), json_writer.get());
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1082,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // We just want to know the length of one opening map so we can compute
        // where the error is encountered. So we look at a small example and find
        // the second envelope start.
        rt::object!(vector<u8, allocator<u8>>, small_example = make_nested_cbor(3));
        let mut opening_segment_size: usize = 1; // Start after the first envelope start.
        while opening_segment_size < small_example.size() && *small_example.index_mut(opening_segment_size) != 0xd8 {
            opening_segment_size += 1;
        }
        {
            // Depth 301: limit exceeded.
            rt::object!(vector<u8, allocator<u8>>, bytes = make_nested_cbor(301));
            rt::scoped!(string, out = string::new());
            let mut status = Status::new();
            rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
            parse_cbor(span::from_value_vector_ref(bytes), json_writer.get());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<Status>,
                    t = status_is(Error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301))
                );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Depth 320: still limit exceeded, and at the same pos as for 1001
        rt::object!(vector<u8, allocator<u8>>, bytes = make_nested_cbor(320));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes), json_writer.get());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<Status>,
                t = status_is(Error::CBOR_STACK_LIMIT_EXCEEDED, opening_segment_size.wrapping_mul(301))
            );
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1112,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_stack_limit_exceeded_error_test_test_info() {
    *PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLimitExceededError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1064)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1064), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1064), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestStackLimitExceededErrorTest>(TestFactoryImpl::<ParseCBORTestStackLimitExceededErrorTest>::new_parse_cbor_test_stack_limit_exceeded_error_test())).0).release().cast())
    };
}

impl ParseCBORTestStackLimitExceededErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestStackLimitExceededErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestStackLimitExceededErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_STACK_LIMIT_EXCEEDED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestStackLimitExceededErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestStackLimitExceededErrorTestVtable {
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
pub struct ParseCBORTestUnsupportedValueErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestUnsupportedValueErrorTest, base: Test);

impl ParseCBORTestUnsupportedValueErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 6;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        bytes.push_back_move((6 << 5) | 5); // tags aren't supported yet.
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1123
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_UNSUPPORTED_VALUE, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1130,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1131
        );
    }
}

pub static PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_unsupported_value_error_test_test_info() {
    *PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnsupportedValueError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1116)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1116), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestUnsupportedValueErrorTest>(TestFactoryImpl::<ParseCBORTestUnsupportedValueErrorTest>::new_parse_cbor_test_unsupported_value_error_test())).0).release().cast())
    };
}

impl ParseCBORTestUnsupportedValueErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestUnsupportedValueErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestUnsupportedValueErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_UNSUPPORTED_VALUE_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestUnsupportedValueErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestUnsupportedValueErrorTestVtable {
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
pub struct ParseCBORTestInvalidString16ErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidString16ErrorTest, base: Test);

impl ParseCBORTestInvalidString16ErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 11;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        // a BYTE_STRING of length 5 as value; since we interpret these as string16,
        // it's going to be invalid as each character would need two bytes, but
        // 5 isn't divisible by 2.
        bytes.push_back_move((2 << 5) | 5);
        for _ in 0..5i32 {
            bytes.push_back_move(b' ');
        }
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1146
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_STRING16, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1152,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1153
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_string16_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidString16Error".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1134)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1134), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidString16ErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidString16ErrorTest>::new_parse_cbor_test_invalid_string16_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidString16ErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidString16ErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidString16ErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_STRING16_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidString16ErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidString16ErrorTestVtable {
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
pub struct ParseCBORTestInvalidString8ErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidString8ErrorTest, base: Test);

impl ParseCBORTestInvalidString8ErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 6;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        // a STRING of length 5 as value, but we're at the end of the bytes array
        // so it can't be decoded successfully.
        bytes.push_back_move((3 << 5) | 5);
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1165
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_STRING8, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1171,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1172
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_string8_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidString8Error".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1156)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1156), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidString8ErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidString8ErrorTest>::new_parse_cbor_test_invalid_string8_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidString8ErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidString8ErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidString8ErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_STRING8_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidString8ErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidString8ErrorTestVtable {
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
pub struct ParseCBORTestInvalidBinaryErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidBinaryErrorTest, base: Test);

impl ParseCBORTestInvalidBinaryErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 9;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        bytes.push_back_move((6 << 5) | 22); // base64 hint for JSON; indicates binary
        bytes.push_back_move((2 << 5) | 10); // BYTE_STRING (major type 2) of length 10
        // Just two garbage bytes, not enough for the binary.
        bytes.push_back_move(0x31);
        bytes.push_back_move(0x23);
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1186
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_BINARY, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1192,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1193
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_binary_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidBinaryError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1175)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1175), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidBinaryErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidBinaryErrorTest>::new_parse_cbor_test_invalid_binary_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidBinaryErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidBinaryErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidBinaryErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_BINARY_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidBinaryErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidBinaryErrorTestVtable {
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
pub struct ParseCBORTestInvalidDoubleErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidDoubleErrorTest, base: Test);

impl ParseCBORTestInvalidDoubleErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 8;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        bytes.push_back_move((7 << 5) | 27); // initial byte for double
        // Just two garbage bytes, not enough to represent an actual double.
        bytes.push_back_move(0x31);
        bytes.push_back_move(0x23);
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1206
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_DOUBLE, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1212,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1213
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_double_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidDoubleError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1196)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1196), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidDoubleErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidDoubleErrorTest>::new_parse_cbor_test_invalid_double_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidDoubleErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidDoubleErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidDoubleErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_DOUBLE_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidDoubleErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidDoubleErrorTestVtable {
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
pub struct ParseCBORTestInvalidSignedErrorTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestInvalidSignedErrorTest, base: Test);

impl ParseCBORTestInvalidSignedErrorTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 14;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        let error_pos = bytes.size();
        // uint64_t max is a perfectly fine value to encode as CBOR unsigned,
        // but we don't support this since we only cover the int32_t range.
        write_token_start(MajorType::UNSIGNED, usize::MAX, bytes.p());
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1226
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_INT32, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1232,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1233
        );
    }
}

pub static PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_invalid_signed_error_test_test_info() {
    *PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidSignedError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1216)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1216), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1216), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestInvalidSignedErrorTest>(TestFactoryImpl::<ParseCBORTestInvalidSignedErrorTest>::new_parse_cbor_test_invalid_signed_error_test())).0).release().cast())
    };
}

impl ParseCBORTestInvalidSignedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestInvalidSignedErrorTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest),
    pub delete: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest),
    pub set_up: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest),
    pub test_body: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest),
    pub setup: unsafe fn(*mut ParseCBORTestInvalidSignedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_INVALID_SIGNED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestInvalidSignedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestInvalidSignedErrorTestVtable {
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
pub struct ParseCBORTestTrailingJunkTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestTrailingJunkTest, base: Test);

impl ParseCBORTestTrailingJunkTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 12;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        encode_string8(span_from(c"value".p()), bytes.p());
        bytes.push_back_move(0xff); // Up to here, it's a perfectly fine msg.
        assert_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - 6",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1243
        );
        let error_pos = bytes.size();
        // Now write some trailing junk after the message.
        encode_string8(span_from(c"trailing junk".p()), bytes.p());
        write_token_start(MajorType::UNSIGNED, usize::MAX, bytes.p());
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_TRAILING_JUNK, error_pos));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1254,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1255
        );
    }
}

pub static PARSE_CBOR_TEST_TRAILING_JUNK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_trailing_junk_test_test_info() {
    *PARSE_CBOR_TEST_TRAILING_JUNK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TrailingJunk".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1236,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                1236,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                1236,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestTrailingJunkTest>(
                    TestFactoryImpl::<ParseCBORTestTrailingJunkTest>::new_parse_cbor_test_trailing_junk_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ParseCBORTestTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_TRAILING_JUNK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestTrailingJunkTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestTrailingJunkTest),
    pub delete: unsafe fn(*mut ParseCBORTestTrailingJunkTest),
    pub set_up: unsafe fn(*mut ParseCBORTestTrailingJunkTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestTrailingJunkTest),
    pub test_body: unsafe fn(*mut ParseCBORTestTrailingJunkTest),
    pub setup: unsafe fn(*mut ParseCBORTestTrailingJunkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_TRAILING_JUNK_TEST_VTABLE: rt::Const<(rt::VTable<ParseCBORTestTrailingJunkTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParseCBORTestTrailingJunkTestVtable {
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
pub struct ParseCBORTestEnvelopeContentsLengthMismatchTest {
    pub base: Test,
}

rt::derives!(ParseCBORTestEnvelopeContentsLengthMismatchTest, base: Test);

impl ParseCBORTestEnvelopeContentsLengthMismatchTest {
    pub unsafe fn test_body(&self) {
        let partial_payload_len: u8 = 5;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ partial_payload_len, 0xbf]))); // map start
        encode_string8(span_from(c"key".p()), bytes.p());
        // kPartialPayloadLen would need to indicate the length of the entire map,
        // all the way past the 0xff map stop character. Instead, it only covers
        // a portion of the map.
        expect_eq!(
            Ptr::to(&mut bytes.size().wrapping_sub(6)),
            partial_payload_len.p(),
            usize,
            u8,
            c"bytes.size() - 6",
            c"kPartialPayloadLen",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1267
        );
        encode_string8(span_from(c"value".p()), bytes.p());
        bytes.push_back_move(0xff); // map stop
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span::from_value_vector_ref(bytes.p()), json_writer.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<Status>,
                    t = status_is(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, bytes.size())
                );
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1277,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_3!(
            Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            out.p(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1278
        );
    }
}

pub static PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_parse_cbor_test_envelope_contents_length_mismatch_test_test_info() {
    *PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ParseCBORTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeContentsLengthMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1258)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1258), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrParseCBORTestEnvelopeContentsLengthMismatchTest>(TestFactoryImpl::<ParseCBORTestEnvelopeContentsLengthMismatchTest>::new_parse_cbor_test_envelope_contents_length_mismatch_test())).0).release().cast())
    };
}

impl ParseCBORTestEnvelopeContentsLengthMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseCBORTestEnvelopeContentsLengthMismatchTestVtable {
    pub destroy: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest),
    pub delete: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest),
    pub set_up: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest),
    pub tear_down: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest),
    pub test_body: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest),
    pub setup: unsafe fn(*mut ParseCBORTestEnvelopeContentsLengthMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_CBOR_TEST_ENVELOPE_CONTENTS_LENGTH_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseCBORTestEnvelopeContentsLengthMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseCBORTestEnvelopeContentsLengthMismatchTestVtable {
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
pub struct EnvelopeHeaderTestEnvelopeStartLegacyTest {
    pub base: Test,
}

rt::derives!(EnvelopeHeaderTestEnvelopeStartLegacyTest, base: Test);

impl EnvelopeHeaderTestEnvelopeStartLegacyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[/* Tag start */ 0xd8, /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0, /* Length */ 2, 0xbf, 0xff]))); // map start / map end
        let result = EnvelopeHeader::parse(span_from_vector(bytes.p()));
        assert_that!(result.status(), 1296);
        expect_that_2!(
            Ptr::to(&mut result.deref().header_size()),
            gtest_matchers::eq::<u32>(6),
            usize,
            c"(*result).header_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1297
        );
        expect_that_2!(
            Ptr::to(&mut result.deref().content_size()),
            gtest_matchers::eq::<u32>(2),
            usize,
            c"(*result).content_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1298
        );
        expect_that_5!(
            Ptr::to(&mut result.deref().outer_size()),
            gtest_matchers::eq::<u32>(8),
            usize,
            c"(*result).outer_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1299
        );
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_legacy_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EnvelopeHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeStartLegacy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1290)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1290), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1290), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEnvelopeHeaderTestEnvelopeStartLegacyTest>(TestFactoryImpl::<EnvelopeHeaderTestEnvelopeStartLegacyTest>::new_envelope_header_test_envelope_start_legacy_test())).0).release().cast())
    };
}

impl EnvelopeHeaderTestEnvelopeStartLegacyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartLegacyTestVtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest),
    pub delete: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest),
    pub set_up: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest),
    pub tear_down: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest),
    pub test_body: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest),
    pub setup: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartLegacyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_LEGACY_TEST_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTestEnvelopeStartLegacyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartLegacyTestVtable {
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
pub struct EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    pub base: Test,
}

rt::derives!(EnvelopeHeaderTestEnvelopeStartSpecCompliantTest, base: Test);

impl EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[/* Tag start */ 0xd8, /* Tag type (CBOR) */ 0x18, /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0, /* Length */ 2, 0xbf, 0xff]))); // map start / map end
        let result = EnvelopeHeader::parse(span_from_vector(bytes.p()));
        assert_that!(result.status(), 1309);
        expect_that_2!(
            Ptr::to(&mut result.deref().header_size()),
            gtest_matchers::eq::<u32>(7),
            usize,
            c"(*result).header_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1310
        );
        expect_that_2!(
            Ptr::to(&mut result.deref().content_size()),
            gtest_matchers::eq::<u32>(2),
            usize,
            c"(*result).content_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1311
        );
        expect_that_5!(
            Ptr::to(&mut result.deref().outer_size()),
            gtest_matchers::eq::<u32>(9),
            usize,
            c"(*result).outer_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1312
        );
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_spec_compliant_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EnvelopeHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeStartSpecCompliant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1302)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1302), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEnvelopeHeaderTestEnvelopeStartSpecCompliantTest>(TestFactoryImpl::<EnvelopeHeaderTestEnvelopeStartSpecCompliantTest>::new_envelope_header_test_envelope_start_spec_compliant_test())).0).release().cast())
    };
}

impl EnvelopeHeaderTestEnvelopeStartSpecCompliantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartSpecCompliantTestVtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest),
    pub delete: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest),
    pub set_up: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest),
    pub tear_down: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest),
    pub test_body: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest),
    pub setup: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartSpecCompliantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SPEC_COMPLIANT_TEST_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTestEnvelopeStartSpecCompliantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartSpecCompliantTestVtable {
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
pub struct EnvelopeHeaderTestEnvelopeStartShortLenTest {
    pub base: Test,
}

rt::derives!(EnvelopeHeaderTestEnvelopeStartShortLenTest, base: Test);

impl EnvelopeHeaderTestEnvelopeStartShortLenTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[/* Tag start */ 0xd8, /* Tag type (CBOR) */ 0x18, /* Byte string, 1 byte length */ 0x58, /* Length */ 2, 0xbf, 0xff]))); // map start / map end
        let result = EnvelopeHeader::parse(span_from_vector(bytes.p()));
        assert_that!(result.status(), 1322);
        expect_that_2!(
            Ptr::to(&mut result.deref().header_size()),
            gtest_matchers::eq::<u32>(4),
            usize,
            c"(*result).header_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1323
        );
        expect_that_2!(
            Ptr::to(&mut result.deref().content_size()),
            gtest_matchers::eq::<u32>(2),
            usize,
            c"(*result).content_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1324
        );
        expect_that_5!(
            Ptr::to(&mut result.deref().outer_size()),
            gtest_matchers::eq::<u32>(6),
            usize,
            c"(*result).outer_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1325
        );
    }
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_envelope_start_short_len_test_test_info() {
    *ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EnvelopeHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnvelopeStartShortLen".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1315)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1315), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEnvelopeHeaderTestEnvelopeStartShortLenTest>(TestFactoryImpl::<EnvelopeHeaderTestEnvelopeStartShortLenTest>::new_envelope_header_test_envelope_start_short_len_test())).0).release().cast())
    };
}

impl EnvelopeHeaderTestEnvelopeStartShortLenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestEnvelopeStartShortLenTestVtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest),
    pub delete: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest),
    pub set_up: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest),
    pub tear_down: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest),
    pub test_body: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest),
    pub setup: unsafe fn(*mut EnvelopeHeaderTestEnvelopeStartShortLenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENVELOPE_HEADER_TEST_ENVELOPE_START_SHORT_LEN_TEST_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTestEnvelopeStartShortLenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EnvelopeHeaderTestEnvelopeStartShortLenTestVtable {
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
pub struct EnvelopeHeaderTestParseFragmentTest {
    pub base: Test,
}

rt::derives!(EnvelopeHeaderTestParseFragmentTest, base: Test);

impl EnvelopeHeaderTestParseFragmentTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::<u8>::of(&[/* Tag start */ 0xd8, /* Tag type (CBOR) */ 0x18, /* Byte string, 4 bytes length */ 0x5a, 0, 0, 0, 20, 0xbf]))); // map start
        let mut result = EnvelopeHeader::parse_from_fragment(span_from_vector(bytes.p()));
        assert_that!(result.status(), 1334);
        expect_that_2!(
            Ptr::to(&mut result.deref().header_size()),
            gtest_matchers::eq::<u32>(7),
            usize,
            c"(*result).header_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1335
        );
        expect_that_2!(
            Ptr::to(&mut result.deref().content_size()),
            gtest_matchers::eq::<u32>(20),
            usize,
            c"(*result).content_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1336
        );
        expect_that_2!(
            Ptr::to(&mut result.deref().outer_size()),
            gtest_matchers::eq::<u32>(27),
            usize,
            c"(*result).outer_size()",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1337
        );
        result = EnvelopeHeader::parse(span_from_vector(bytes.p()));
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"result.status()".p(), result.status());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1341,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
            return;
        }
    }
}

pub static ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_envelope_header_test_parse_fragment_test_test_info() {
    *ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EnvelopeHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParseFragment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1328)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1328), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1328), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEnvelopeHeaderTestParseFragmentTest>(TestFactoryImpl::<EnvelopeHeaderTestParseFragmentTest>::new_envelope_header_test_parse_fragment_test())).0).release().cast())
    };
}

impl EnvelopeHeaderTestParseFragmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvelopeHeaderTestParseFragmentTestVtable {
    pub destroy: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest),
    pub delete: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest),
    pub set_up: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest),
    pub tear_down: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest),
    pub test_body: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest),
    pub setup: unsafe fn(*mut EnvelopeHeaderTestParseFragmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ENVELOPE_HEADER_TEST_PARSE_FRAGMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<EnvelopeHeaderTestParseFragmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EnvelopeHeaderTestParseFragmentTestVtable {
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
// cbor::AppendString8EntryToMap - for limited in-place editing of messages
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] AppendString8EntryToMapTest<T>, base: Test);

impl AppendString8EntryToMapTest<string> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_STRING_VTABLE));
    }
}

impl<T: Copy> AppendString8EntryToMapTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

impl AppendString8EntryToMapTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_U8_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestVtable<T> {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTest<T>),
    pub setup: unsafe fn(*mut AppendString8EntryToMapTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestVtable::<string> {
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

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestVtable::<vector<u8, allocator<u8>>> {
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
pub struct AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    pub base: Test,
}

rt::derives!(AppendString8EntryToMapTestAppendsEntrySuccessfullyTest, base: Test);

impl AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    pub unsafe fn test_body(&self) {
        let payload_len: u8 = 12;
        rt::scoped!(vector<u8, allocator<u8>>, bytes = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, /* envelope */ payload_len, 0xbf]))); // map start
        let pos_before_payload = bytes.size().wrapping_sub(1);
        encode_string8(span_from(c"key".p()), bytes.p());
        encode_string8(span_from(c"value".p()), bytes.p());
        bytes.push_back_move(0xff); // A perfectly fine cbor message.
        expect_eq!(
            payload_len.p(),
            Ptr::to(&mut bytes.size().wrapping_sub(pos_before_payload)),
            u8,
            usize,
            c"kPayloadLen",
            c"bytes.size() - pos_before_payload",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1362
        );
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::with_first_first_wrap_iter(bytes.begin_mut(), bytes.end_mut()));
        let mut status = append_string8_entry_to_cbor_map(span_from(c"foo".p()), span_from(c"bar".p()), msg.p());
        expect_that_3!(status.p(), c"status", c"../../third_party/inspector_protocol/crdtp/cbor_test.cc", 1368);
        rt::scoped!(string, out = string::new());
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span_from_vector(msg.p()), json_writer.get());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 28], string, ()>(c"\"{\\\"key\\\":\\\"value\\\",\\\"foo\\\":\\\"bar\\\"}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"key\":\"value\",\"foo\":\"bar\"}\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1373,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1374,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_appends_entry_successfully_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AppendString8EntryToMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AppendsEntrySuccessfully".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1354)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1354), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1354), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAppendString8EntryToMapTestAppendsEntrySuccessfullyTest>(TestFactoryImpl::<AppendString8EntryToMapTestAppendsEntrySuccessfullyTest>::new_append_string8_entry_to_map_test_appends_entry_successfully_test())).0).release().cast())
    };
}

impl AppendString8EntryToMapTestAppendsEntrySuccessfullyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestAppendsEntrySuccessfullyTestVtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest),
    pub setup:
        unsafe fn(*mut AppendString8EntryToMapTestAppendsEntrySuccessfullyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPENDS_ENTRY_SUCCESSFULLY_TEST_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestAppendsEntrySuccessfullyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestAppendsEntrySuccessfullyTestVtable {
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
pub struct AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_> {
    pub base: AppendString8EntryToMapTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>, base: AppendString8EntryToMapTest<gtest_TypeParam_>);

impl AppendString8EntryToMapTestAppendThreeEntriesTest<string> {
    #[inline]
    pub unsafe fn construct(&self) {
        AppendString8EntryToMapTest::<string>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_STRING_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), encoded.p())),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1382
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key1".p()),
                span_from(c"value1".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1385
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key2".p()),
                span_from(c"value2".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1388
        );
        rt::scoped!(
            string,
            msg = string::with_first(encoded.begin_mut(), encoded.end_mut(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span_from_string(msg.p()), json_writer.get());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 48], string, ()>(c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1395,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1396,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

impl<gtest_TypeParam_: Copy> AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { AppendString8EntryToMapTest::<gtest_TypeParam_>::destroy(self); }
}

impl AppendString8EntryToMapTestAppendThreeEntriesTest<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        AppendString8EntryToMapTest::<vector<u8, allocator<u8>>>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), encoded.p())),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key\"), SpanFrom(\"value\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1382
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key1".p()),
                span_from(c"value1".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1385
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key2".p()),
                span_from(c"value2".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1388
        );
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::with_first_first_wrap_iter(encoded.begin_mut(), encoded.end_mut()));
        rt::scoped!(string, out = string::new());
        let mut status = Status::new();
        rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = new_json_encoder_string(out.p(), status.p()));
        parse_cbor(span_from_vector(msg.p()), json_writer.get());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 48], string, ()>(c"\"{\\\"key\\\":\\\"value\\\",\\\"key1\\\":\\\"value1\\\",\\\"key2\\\":\\\"value2\\\"}\"".p(), c"out".p(), Ptr::new(rt::literal(b"{\"key\":\"value\",\"key1\":\"value1\",\"key2\":\"value2\"}\0")), out.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1395,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1396,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GTEST_APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_append_string8_entry_to_map_test_append_three_entries_registered() {
    *GTEST_APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 1377));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<vector<u8, allocator<u8>>, string>());
        TypeParameterizedTest::<TypesI8CharTraits>::register_u8(
            a,
            t_2.p(),
            c"AppendString8EntryToMapTest".p(),
            c"AppendThreeEntries".p(),
            0,
            t_3,
        )
    };
}

rt::forward!(AppendString8EntryToMapTestAppendThreeEntriesTest<string> as Construct_30: construct(&self) = Self::construct);
rt::forward!(AppendString8EntryToMapTestAppendThreeEntriesTest<vector<u8, allocator<u8>>> as Construct_30: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestAppendThreeEntriesTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut AppendString8EntryToMapTestAppendThreeEntriesTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_STRING_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestAppendThreeEntriesTestVtable<string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<string> {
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

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_APPEND_THREE_ENTRIES_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestAppendThreeEntriesTestVtable<vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestAppendThreeEntriesTestVtable::<vector<u8, allocator<u8>>> {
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
pub struct AppendString8EntryToMapTestMapStartExpectedErrorTest {
    pub base: Test,
}

rt::derives!(AppendString8EntryToMapTestMapStartExpectedErrorTest, base: Test);

impl AppendString8EntryToMapTestMapStartExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 1, encode_indefinite_length_array_start()])));
        let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_MAP_START_EXPECTED, 6));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1404,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_map_start_expected_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AppendString8EntryToMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MapStartExpected_Error".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1399)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1399), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1399), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAppendString8EntryToMapTestMapStartExpectedErrorTest>(TestFactoryImpl::<AppendString8EntryToMapTestMapStartExpectedErrorTest>::new_append_string8_entry_to_map_test_map_start_expected_error_test())).0).release().cast())
    };
}

impl AppendString8EntryToMapTestMapStartExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestMapStartExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest),
    pub setup:
        unsafe fn(*mut AppendString8EntryToMapTestMapStartExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_START_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestMapStartExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestMapStartExpectedErrorTestVtable {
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
pub struct AppendString8EntryToMapTestMapStopExpectedErrorTest {
    pub base: Test,
}

rt::derives!(AppendString8EntryToMapTestMapStopExpectedErrorTest, base: Test);

impl AppendString8EntryToMapTestMapStopExpectedErrorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42])));
        let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_MAP_STOP_EXPECTED, 7));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1412,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_map_stop_expected_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AppendString8EntryToMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MapStopExpected_Error".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1407)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1407), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1407), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAppendString8EntryToMapTestMapStopExpectedErrorTest>(TestFactoryImpl::<AppendString8EntryToMapTestMapStopExpectedErrorTest>::new_append_string8_entry_to_map_test_map_stop_expected_error_test())).0).release().cast())
    };
}

impl AppendString8EntryToMapTestMapStopExpectedErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestMapStopExpectedErrorTestVtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest),
    pub setup:
        unsafe fn(*mut AppendString8EntryToMapTestMapStopExpectedErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_MAP_STOP_EXPECTED_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestMapStopExpectedErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestMapStopExpectedErrorTestVtable {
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
pub struct AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    pub base: Test,
}

rt::derives!(AppendString8EntryToMapTestInvalidEnvelopeErrorTest, base: Test);

impl AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    pub unsafe fn test_body(&self) {
        {
            // Second byte is wrong.
            rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop(), 0])));
            let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_ENVELOPE, 0));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1421,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            // Second byte is wrong.
            rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x7a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
            let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_ENVELOPE, 1));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1428,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            // Invalid envelope size example.
            rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 3, encode_indefinite_length_map_start(), encode_stop()])));
            let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Status>, t = status_is(Error::CBOR_ENVELOPE_CONTENTS_LENGTH_MISMATCH, 8));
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
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1437,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Invalid envelope size example.
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 1, encode_indefinite_length_map_start(), encode_stop()])));
        let status = append_string8_entry_to_cbor_map(span_from(c"key".p()), span_from(c"value".p()), msg.p());
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::CBOR_INVALID_ENVELOPE, 0));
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
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1445,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_append_string8_entry_to_map_test_invalid_envelope_error_test_test_info() {
    *APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AppendString8EntryToMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidEnvelope_Error".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1415)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1415), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1415), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAppendString8EntryToMapTestInvalidEnvelopeErrorTest>(TestFactoryImpl::<AppendString8EntryToMapTestInvalidEnvelopeErrorTest>::new_append_string8_entry_to_map_test_invalid_envelope_error_test())).0).release().cast())
    };
}

impl AppendString8EntryToMapTestInvalidEnvelopeErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppendString8EntryToMapTestInvalidEnvelopeErrorTestVtable {
    pub destroy: unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest),
    pub delete: unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest),
    pub set_up: unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest),
    pub tear_down: unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest),
    pub test_body: unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest),
    pub setup:
        unsafe fn(*mut AppendString8EntryToMapTestInvalidEnvelopeErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static APPEND_STRING8_ENTRY_TO_MAP_TEST_INVALID_ENVELOPE_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<AppendString8EntryToMapTestInvalidEnvelopeErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AppendString8EntryToMapTestInvalidEnvelopeErrorTestVtable {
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
// cbor::get_string8_value_from_map
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesEmptyStringKeyTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestHandlesEmptyStringKeyTest, base: Test);

impl GetString8ValueFromMapTestHandlesEmptyStringKeyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(Ptr::new(rt::EMPTY.as_ptr())),
                span_from(c"value1".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"\"), SpanFrom(\"value1\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1458
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key2".p()),
                span_from(c"value2".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1461
        );
        let result1 =
            get_string8_value_from_map(span_from_vector(encoded.p()), span_from(Ptr::new(rt::EMPTY.as_ptr())));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"value1\"".p(), c"std::string(result1.begin(), result1.end())".p(), Ptr::new(rt::literal(b"value1\0")), Ptr::to(&mut rt::scoped(string::with_first(result1.begin(), result1.end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1465,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let result2 = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key2".p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"value2\"".p(), c"std::string(result2.begin(), result2.end())".p(), Ptr::new(rt::literal(b"value2\0")), Ptr::to(&mut rt::scoped(string::with_first(result2.begin(), result2.end(), rt::zeroed!(allocator<i8>))).0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1469,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_empty_string_key_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesEmptyStringKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1453)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1453), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1453), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestHandlesEmptyStringKeyTest>(TestFactoryImpl::<GetString8ValueFromMapTestHandlesEmptyStringKeyTest>::new_get_string8_value_from_map_test_handles_empty_string_key_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestHandlesEmptyStringKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_VTABLE));
        // =============================================================================
        // cbor::get_string8_value_from_map
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesEmptyStringKeyTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest),
    pub setup:
        unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyStringKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_STRING_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestHandlesEmptyStringKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestHandlesEmptyStringKeyTestVtable {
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
pub struct GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestExtractsValueSuccessfullyTest, base: Test);

impl GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key1".p()),
                span_from(c"value1".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1477
        );
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key2".p()),
                span_from(c"value2".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key2\"), SpanFrom(\"value2\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1480
        );
        let result1 = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key1".p()));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"value1\"".p(), c"std::string(result1.begin(), result1.end())".p(), Ptr::new(rt::literal(b"value1\0")), Ptr::to(&mut rt::scoped(string::with_first(result1.begin(), result1.end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                        1484,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let result2 = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key2".p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 7], string, ()>(c"\"value2\"".p(), c"std::string(result2.begin(), result2.end())".p(), Ptr::new(rt::literal(b"value2\0")), Ptr::to(&mut rt::scoped(string::with_first(result2.begin(), result2.end(), rt::zeroed!(allocator<i8>))).0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1488,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_extracts_value_successfully_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExtractsValueSuccessfully".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1472)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1472), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1472), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestExtractsValueSuccessfullyTest>(TestFactoryImpl::<GetString8ValueFromMapTestExtractsValueSuccessfullyTest>::new_get_string8_value_from_map_test_extracts_value_successfully_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestExtractsValueSuccessfullyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestExtractsValueSuccessfullyTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest),
    pub setup:
        unsafe fn(*mut GetString8ValueFromMapTestExtractsValueSuccessfullyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_EXTRACTS_VALUE_SUCCESSFULLY_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestExtractsValueSuccessfullyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestExtractsValueSuccessfullyTestVtable {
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
pub struct GetString8ValueFromMapTestHandlesMissingKeyTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestHandlesMissingKeyTest, base: Test);

impl GetString8ValueFromMapTestHandlesMissingKeyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), encode_stop()])));
        expect_that_3!(
            Ptr::to(&mut append_string8_entry_to_cbor_map(
                span_from(c"key1".p()),
                span_from(c"value1".p()),
                encoded.p()
            )),
            c"AppendString8EntryToCBORMap(SpanFrom(\"key1\"), SpanFrom(\"value1\"), &encoded)",
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            1496
        );
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"missing_key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1500
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_missing_key_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesMissingKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1491)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1491), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1491), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestHandlesMissingKeyTest>(TestFactoryImpl::<GetString8ValueFromMapTestHandlesMissingKeyTest>::new_get_string8_value_from_map_test_handles_missing_key_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestHandlesMissingKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesMissingKeyTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest),
    pub setup: unsafe fn(*mut GetString8ValueFromMapTestHandlesMissingKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestHandlesMissingKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestHandlesMissingKeyTestVtable {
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
pub struct GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest, base: Test);

impl GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"int_key".p()), encoded.p());
        encode_int32(42, encoded.p());
        encode_string8(span_from(c"string_key".p()), encoded.p());
        encode_string8(span_from(c"string_value".p()), encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result1 = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"int_key".p()));
        expect_true!(
            result1.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result1.empty()",
            1520
        );
        let result2 = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"string_key".p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"string_value\"".p(), c"std::string(result2.begin(), result2.end())".p(), Ptr::new(rt::literal(b"string_value\0")), Ptr::to(&mut rt::scoped(string::with_first(result2.begin(), result2.end(), rt::zeroed!(allocator<i8>))).0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                    1524,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_non_string_values_gracefully_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesNonStringValuesGracefully".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1503)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1503), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1503), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest>(TestFactoryImpl::<GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest>::new_get_string8_value_from_map_test_handles_non_string_values_gracefully_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest),
    pub setup: unsafe fn(
        *mut GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_NON_STRING_VALUES_GRACEFULLY_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestHandlesNonStringValuesGracefullyTestVtable {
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
pub struct GetString8ValueFromMapTestHandlesErrorValueTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestHandlesErrorValueTest, base: Test);

impl GetString8ValueFromMapTestHandlesErrorValueTest {
    pub unsafe fn test_body(&self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), /* major type 3 (string), additional info 1 (length 1) */ 0x61])));
        // Without the fix for the infinite loop, this call would never return.
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1541
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_error_value_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesErrorValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1527)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1527), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1527), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestHandlesErrorValueTest>(TestFactoryImpl::<GetString8ValueFromMapTestHandlesErrorValueTest>::new_get_string8_value_from_map_test_handles_error_value_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestHandlesErrorValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesErrorValueTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest),
    pub setup: unsafe fn(*mut GetString8ValueFromMapTestHandlesErrorValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestHandlesErrorValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestHandlesErrorValueTestVtable {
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
pub struct GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestRejectsDuplicateKeysTest, base: Test);

impl GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_string8(span_from(c"value1".p()), encoded.p());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_string8(span_from(c"value2".p()), encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1561
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_duplicate_keys_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsDuplicateKeys".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1544)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1544), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1544), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestRejectsDuplicateKeysTest>(TestFactoryImpl::<GetString8ValueFromMapTestRejectsDuplicateKeysTest>::new_get_string8_value_from_map_test_rejects_duplicate_keys_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestRejectsDuplicateKeysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsDuplicateKeysTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest),
    pub setup: unsafe fn(*mut GetString8ValueFromMapTestRejectsDuplicateKeysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_DUPLICATE_KEYS_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestRejectsDuplicateKeysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestRejectsDuplicateKeysTestVtable {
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
pub struct GetString8ValueFromMapTestRejectsNestedStructuresTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestRejectsNestedStructuresTest, base: Test);

impl GetString8ValueFromMapTestRejectsNestedStructuresTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"fake".p()), encoded.p());
        // Nested map: {"key": "spoofed"}
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_string8(span_from(c"spoofed".p()), encoded.p());
        encoded.push_back_move(encode_stop());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1582
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_nested_structures_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsNestedStructures".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1564)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1564), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1564), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestRejectsNestedStructuresTest>(TestFactoryImpl::<GetString8ValueFromMapTestRejectsNestedStructuresTest>::new_get_string8_value_from_map_test_rejects_nested_structures_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestRejectsNestedStructuresTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsNestedStructuresTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest),
    pub setup:
        unsafe fn(*mut GetString8ValueFromMapTestRejectsNestedStructuresTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_NESTED_STRUCTURES_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestRejectsNestedStructuresTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestRejectsNestedStructuresTestVtable {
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
pub struct GetString8ValueFromMapTestRejectsString16ValuesTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestRejectsString16ValuesTest, base: Test);

impl GetString8ValueFromMapTestRejectsString16ValuesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        // "value16" in UTF-16LE
        rt::scoped!(vector<u16, allocator<u16>>, value16 = vector::from_initializer_list(initializer_list::of(&[b'v' as u16, b'a' as u16, b'l' as u16, b'u' as u16, b'e' as u16, b'1' as u16, b'6' as u16])));
        encode_string16(span_from_vector(value16.p()), encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1601
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_string16_values_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsString16Values".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1585)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1585), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestRejectsString16ValuesTest>(TestFactoryImpl::<GetString8ValueFromMapTestRejectsString16ValuesTest>::new_get_string8_value_from_map_test_rejects_string16_values_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestRejectsString16ValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsString16ValuesTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest),
    pub setup:
        unsafe fn(*mut GetString8ValueFromMapTestRejectsString16ValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_STRING16_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestRejectsString16ValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestRejectsString16ValuesTestVtable {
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
pub struct GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest, base: Test);

impl GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_string8(span_from(Ptr::new(rt::EMPTY.as_ptr())), encoded.p());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_string8(span_from(c"value2".p()), encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1621
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_handles_empty_values_with_duplicates_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesEmptyValuesWithDuplicates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1604)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1604), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1604), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest>(TestFactoryImpl::<GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest>::new_get_string8_value_from_map_test_handles_empty_values_with_duplicates_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest),
    pub setup: unsafe fn(
        *mut GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_HANDLES_EMPTY_VALUES_WITH_DUPLICATES_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestHandlesEmptyValuesWithDuplicatesTestVtable {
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
pub struct GetString8ValueFromMapTestRejectsTruncatedMapTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestRejectsTruncatedMapTest, base: Test);

impl GetString8ValueFromMapTestRejectsTruncatedMapTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        // Missing value here.

        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        let result = get_string8_value_from_map(span_from_vector(encoded.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1638
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_rejects_truncated_map_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"RejectsTruncatedMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1624)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1624), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1624), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestRejectsTruncatedMapTest>(TestFactoryImpl::<GetString8ValueFromMapTestRejectsTruncatedMapTest>::new_get_string8_value_from_map_test_rejects_truncated_map_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestRejectsTruncatedMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestRejectsTruncatedMapTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest),
    pub setup: unsafe fn(*mut GetString8ValueFromMapTestRejectsTruncatedMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_REJECTS_TRUNCATED_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestRejectsTruncatedMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestRejectsTruncatedMapTestVtable {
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
pub struct GetString8ValueFromMapTestInvalidMessageTest {
    pub base: Test,
}

rt::derives!(GetString8ValueFromMapTestInvalidMessageTest, base: Test);

impl GetString8ValueFromMapTestInvalidMessageTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42])));
        let result = get_string8_value_from_map(span_from_vector(msg.p()), span_from(c"key".p()));
        expect_true_2!(
            result.empty(),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"result.empty()",
            1645
        );
    }
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_get_string8_value_from_map_test_invalid_message_test_test_info() {
    *GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GetString8ValueFromMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1641)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1641), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGetString8ValueFromMapTestInvalidMessageTest>(TestFactoryImpl::<GetString8ValueFromMapTestInvalidMessageTest>::new_get_string8_value_from_map_test_invalid_message_test())).0).release().cast())
    };
}

impl GetString8ValueFromMapTestInvalidMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetString8ValueFromMapTestInvalidMessageTestVtable {
    pub destroy: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest),
    pub delete: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest),
    pub set_up: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest),
    pub tear_down: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest),
    pub test_body: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest),
    pub setup: unsafe fn(*mut GetString8ValueFromMapTestInvalidMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GET_STRING8_VALUE_FROM_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<GetString8ValueFromMapTestInvalidMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GetString8ValueFromMapTestInvalidMessageTestVtable {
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
pub struct HasKeyInMapTestFindsKeySuccessfullyTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestFindsKeySuccessfullyTest, base: Test);

impl HasKeyInMapTestFindsKeySuccessfullyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".p()), encoded.p());
        encode_string8(span_from(c"value1".p()), encoded.p());
        encode_string8(span_from(c"key2".p()), encoded.p());
        encode_int32(42, encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key1".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))",
            1663
        );
        expect_true_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key2".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))",
            1664
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_finds_key_successfully_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindsKeySuccessfully".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1648)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1648), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1648), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestFindsKeySuccessfullyTest>(TestFactoryImpl::<HasKeyInMapTestFindsKeySuccessfullyTest>::new_has_key_in_map_test_finds_key_successfully_test())).0).release().cast())
    };
}

impl HasKeyInMapTestFindsKeySuccessfullyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestFindsKeySuccessfullyTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestFindsKeySuccessfullyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_FINDS_KEY_SUCCESSFULLY_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestFindsKeySuccessfullyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestFindsKeySuccessfullyTestVtable {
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
pub struct HasKeyInMapTestHandlesMissingKeyTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestHandlesMissingKeyTest, base: Test);

impl HasKeyInMapTestHandlesMissingKeyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".p()), encoded.p());
        encode_string8(span_from(c"value1".p()), encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        expect_false_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"missing_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"missing_key\"))",
            1679
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_missing_key_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesMissingKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1667)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1667), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1667), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestHandlesMissingKeyTest>(TestFactoryImpl::<HasKeyInMapTestHandlesMissingKeyTest>::new_has_key_in_map_test_handles_missing_key_test())).0).release().cast())
    };
}

impl HasKeyInMapTestHandlesMissingKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesMissingKeyTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestHandlesMissingKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_MISSING_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestHandlesMissingKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestHandlesMissingKeyTestVtable {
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
pub struct HasKeyInMapTestWorksWithVariousValueTypesTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestWorksWithVariousValueTypesTest, base: Test);

impl HasKeyInMapTestWorksWithVariousValueTypesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"string_key".p()), encoded.p());
        encode_string8(span_from(c"value".p()), encoded.p());
        encode_string8(span_from(c"int_key".p()), encoded.p());
        encode_int32(42, encoded.p());
        encode_string8(span_from(c"double_key".p()), encoded.p());
        encode_double(3.14, encoded.p());
        encode_string8(span_from(c"bool_true_key".p()), encoded.p());
        encoded.push_back_move(encode_true());
        encode_string8(span_from(c"bool_false_key".p()), encoded.p());
        encoded.push_back_move(encode_false());
        encode_string8(span_from(c"null_key".p()), encoded.p());
        encoded.push_back_move(encode_null());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"string_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"string_key\"))",
            1709
        );
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"int_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"int_key\"))",
            1710
        );
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"double_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"double_key\"))",
            1711
        );
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"bool_true_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_true_key\"))",
            1712
        );
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"bool_false_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"bool_false_key\"))",
            1713
        );
        expect_true_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"null_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"null_key\"))",
            1714
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_works_with_various_value_types_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WorksWithVariousValueTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1682)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1682), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1682), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestWorksWithVariousValueTypesTest>(TestFactoryImpl::<HasKeyInMapTestWorksWithVariousValueTypesTest>::new_has_key_in_map_test_works_with_various_value_types_test())).0).release().cast())
    };
}

impl HasKeyInMapTestWorksWithVariousValueTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestWorksWithVariousValueTypesTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestWorksWithVariousValueTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_WORKS_WITH_VARIOUS_VALUE_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestWorksWithVariousValueTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestWorksWithVariousValueTypesTestVtable {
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
pub struct HasKeyInMapTestHandlesErrorValueTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestHandlesErrorValueTest, base: Test);

impl HasKeyInMapTestHandlesErrorValueTest {
    pub unsafe fn test_body(&self) {
        // Envelope with 2 bytes of content:
        // [Map Start (0xbf), String Start length 1 (0x61)].
        // The string key is truncated (missing its data byte), which triggers
        // CBORTokenTag::ERROR_VALUE.
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), /* major type 3 (string), additional info 1 (length 1) */ 0x61])));
        expect_false_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))",
            1727
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_error_value_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesErrorValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1717)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1717), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1717), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestHandlesErrorValueTest>(TestFactoryImpl::<HasKeyInMapTestHandlesErrorValueTest>::new_has_key_in_map_test_handles_error_value_test())).0).release().cast())
    };
}

impl HasKeyInMapTestHandlesErrorValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesErrorValueTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestHandlesErrorValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_ERROR_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestHandlesErrorValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestHandlesErrorValueTestVtable {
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
pub struct HasKeyInMapTestAllowsDuplicateKeysTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestAllowsDuplicateKeysTest, base: Test);

impl HasKeyInMapTestAllowsDuplicateKeysTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_int32(42, encoded.p());
        encode_string8(span_from(c"key".p()), encoded.p());
        encode_int32(24, encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        expect_true_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key\"))",
            1745
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_allows_duplicate_keys_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllowsDuplicateKeys".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1730)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1730), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1730), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestAllowsDuplicateKeysTest>(TestFactoryImpl::<HasKeyInMapTestAllowsDuplicateKeysTest>::new_has_key_in_map_test_allows_duplicate_keys_test())).0).release().cast())
    };
}

impl HasKeyInMapTestAllowsDuplicateKeysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestAllowsDuplicateKeysTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestAllowsDuplicateKeysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_DUPLICATE_KEYS_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestAllowsDuplicateKeysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestAllowsDuplicateKeysTestVtable {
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
pub struct HasKeyInMapTestAllowsNestedStructuresTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestAllowsNestedStructuresTest, base: Test);

impl HasKeyInMapTestAllowsNestedStructuresTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".p()), encoded.p());
        // Start a nested map as value.
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"inner_key".p()), encoded.p());
        encode_int32(42, encoded.p());
        encoded.push_back_move(encode_stop());
        encode_string8(span_from(c"key2".p()), encoded.p());
        encode_int32(24, encoded.p());
        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        // We should find top-level keys even with nested structures.
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key1".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))",
            1768
        );
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key2".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))",
            1769
        );
        // We should NOT find keys that are inside nested structures (they are not
        // top-level).
        expect_false_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"inner_key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"inner_key\"))",
            1773
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_allows_nested_structures_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllowsNestedStructures".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1748)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1748), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1748), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestAllowsNestedStructuresTest>(TestFactoryImpl::<HasKeyInMapTestAllowsNestedStructuresTest>::new_has_key_in_map_test_allows_nested_structures_test())).0).release().cast())
    };
}

impl HasKeyInMapTestAllowsNestedStructuresTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestAllowsNestedStructuresTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestAllowsNestedStructuresTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_ALLOWS_NESTED_STRUCTURES_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestAllowsNestedStructuresTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestAllowsNestedStructuresTestVtable {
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
pub struct HasKeyInMapTestHandlesTruncationTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestHandlesTruncationTest, base: Test);

impl HasKeyInMapTestHandlesTruncationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, encoded = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(encoded.p());
        encoded.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"key1".p()), encoded.p());
        // Missing value here.
        // Truncated before we can write key2.

        encoded.push_back_move(encode_stop());
        envelope.encode_stop(encoded.p());
        // "key1" is found because we return early on seeing the key.
        expect_true!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key1".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key1\"))",
            1790
        );
        // "key2" is not found because it is not in the map (and map is truncated).
        expect_false_2!(
            has_key_in_map(span_from_vector(encoded.p()), span_from(c"key2".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(encoded), SpanFrom(\"key2\"))",
            1793
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_handles_truncation_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlesTruncation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 1776)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1776), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), 1776), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestHandlesTruncationTest>(TestFactoryImpl::<HasKeyInMapTestHandlesTruncationTest>::new_has_key_in_map_test_handles_truncation_test())).0).release().cast())
    };
}

impl HasKeyInMapTestHandlesTruncationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestHandlesTruncationTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestHandlesTruncationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_HANDLES_TRUNCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestHandlesTruncationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestHandlesTruncationTestVtable {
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
pub struct HasKeyInMapTestInvalidMessageTest {
    pub base: Test,
}

rt::derives!(HasKeyInMapTestInvalidMessageTest, base: Test);

impl HasKeyInMapTestInvalidMessageTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, msg = vector::from_initializer_list(initializer_list::of(&[0xd8, 0x5a, 0, 0, 0, 2, encode_indefinite_length_map_start(), 42])));
        expect_false_2!(
            has_key_in_map(span_from_vector(msg.p()), span_from(c"key".p())),
            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc",
            c"HasKeyInMap(SpanFrom(msg), SpanFrom(\"key\"))",
            1799
        );
    }
}

pub static HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_has_key_in_map_test_invalid_message_test_test_info() {
    *HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HasKeyInMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InvalidMessage".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1796,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                1796,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(),
                1796,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHasKeyInMapTestInvalidMessageTest>(
                    TestFactoryImpl::<HasKeyInMapTestInvalidMessageTest>::new_has_key_in_map_test_invalid_message_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HasKeyInMapTestInvalidMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasKeyInMapTestInvalidMessageTestVtable {
    pub destroy: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest),
    pub delete: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest),
    pub set_up: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest),
    pub tear_down: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest),
    pub test_body: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest),
    pub setup: unsafe fn(*mut HasKeyInMapTestInvalidMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAS_KEY_IN_MAP_TEST_INVALID_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<HasKeyInMapTestInvalidMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HasKeyInMapTestInvalidMessageTestVtable {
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
